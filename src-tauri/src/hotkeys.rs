//! Configurable shortcuts: keyboard keys (RegisterHotKey, via the global-shortcut
//! plugin) and mouse buttons (low-level mouse hook). The crafting shortcuts are only
//! active while the game (or the overlay) is in front, and keep their key from other apps
//! then: one press makes one action in the game (the item copy), never two.
//! "Open the LazyPoe2 window" acts nowhere in the game, so its key is only watched, never
//! reserved: it still reaches the game and other apps (Exiled Exchange's F5, a browser…).

use std::sync::Mutex;
use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};
use std::time::Duration;

use tauri::{AppHandle, Manager};
use tauri_plugin_global_shortcut::{GlobalShortcutExt, Shortcut};

use crate::settings::{self, Binding};
use crate::win::{is_game_focused, is_key_down};
use crate::{debug, overlay, vk};
#[cfg(windows)]
use windows::Win32::Foundation::{LPARAM, LRESULT, WPARAM};

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Action {
    ModCheck,
    /// Mod check whose overlay stays open when the mouse moves away.
    ModCheckSticky,
    CloseOverlay,
    ShowWindow,
    /// Mod check that shows the price check in the overlay.
    TradeSearch,
    /// Mod check that opens the item's search on the trade site, in the browser.
    TradeSite,
    /// Chat command /hideout (opt-in, against GGG's one-action rule: see chat_command.rs).
    Hideout,
    /// Reads the modifiers on screen (OCR); sends nothing to the game.
    ScreenRead,
    /// Mod check that opens the comparison with the user's saved gear.
    Compare,
}

/// Keyboard shortcuts currently registered, with their action.
#[derive(Default)]
pub struct Registered(Mutex<Vec<(Shortcut, Action)>>);

fn to_shortcut(binding: &Binding) -> Option<Shortcut> {
    if binding.is_mouse() || !binding.is_set() {
        return None;
    }
    let mut text = String::new();
    for modifier in ["Ctrl", "Alt", "Shift"] {
        if binding.has(modifier) {
            text.push_str(&modifier.to_uppercase());
            text.push('+');
        }
    }
    text.push_str(&binding.code.to_uppercase());
    text.parse().ok()
}

/// Bindings that should be active right now, with their action.
fn active_bindings(app: &AppHandle) -> Vec<(Binding, Action)> {
    let current = settings::current(app);
    let in_game = is_game_focused() || overlay::is_focused(app);
    let mut active = Vec::new();
    // The main keys, then the alternate ones: both do the same.
    for shortcuts in [current.shortcuts, current.alt_shortcuts] {
        if in_game {
            active.push((shortcuts.mod_check, Action::ModCheck));
            active.push((shortcuts.mod_check_sticky, Action::ModCheckSticky));
            active.push((shortcuts.trade_search, Action::TradeSearch));
            active.push((shortcuts.trade_site, Action::TradeSite));
            active.push((shortcuts.compare, Action::Compare));
            if current.screen_read {
                active.push((shortcuts.screen_read, Action::ScreenRead));
            }
        }
        // Chat commands: only when turned on, and only to the game itself (the chat is there).
        if current.chat_commands && is_game_focused() {
            active.push((shortcuts.hideout, Action::Hideout));
        }
        if in_game && overlay::is_visible(app) {
            active.push((shortcuts.close_overlay, Action::CloseOverlay));
        }
        // Works anywhere, not only in the game. A key is watched by `watch_show_window_key`
        // (never reserved); a mouse button goes through the mouse hook.
        if shortcuts.show_window.is_set() && shortcuts.show_window.is_mouse() {
            active.push((shortcuts.show_window, Action::ShowWindow));
        }
    }
    active.retain(|(binding, _)| binding.is_set());
    active
}

pub fn run_action(app: &AppHandle, action: Action) {
    match action {
        Action::ModCheck => crate::on_mod_check(app, false, crate::Trade::No),
        Action::ModCheckSticky => crate::on_mod_check(app, true, crate::Trade::No),
        Action::TradeSearch => crate::on_mod_check(app, true, crate::Trade::Panel),
        Action::TradeSite => crate::on_mod_check(app, false, crate::Trade::Site),
        Action::Compare => crate::on_mod_check(app, true, crate::Trade::Compare),
        Action::ScreenRead => crate::on_screen_read(app),
        Action::Hideout => {
            debug::line("[chat] /hideout pressed");
            std::thread::spawn(|| {
                if let Err(e) = crate::chat_command::send("/hideout") {
                    debug::line(format!("[chat] /hideout failed: {e}"));
                }
            });
        }
        Action::CloseOverlay => overlay::hide(app),
        Action::ShowWindow => crate::tray::show_main_window(app),
    }
}

/// Called by the global-shortcut plugin when a registered key is pressed.
pub fn on_shortcut(app: &AppHandle, shortcut: &Shortcut) {
    let action = app.state::<Registered>().0.lock().unwrap().iter().find(|(s, _)| s == shortcut).map(|(_, a)| *a);
    debug::line(format!("[keys] shortcut received: {shortcut} -> {action:?}"));
    if let Some(action) = action {
        run_action(app, action);
    }
}

/// A shortcut another app holds is tried again this long after it failed (not at every loop).
const RETRY_FAILED: Duration = Duration::from_secs(2);

/// Keeps the registered keyboard shortcuts in sync with focus and settings.
pub fn sync_keyboard_shortcuts(app: AppHandle) {
    let mut last_front = String::new();
    let mut failed: Vec<(Shortcut, std::time::Instant)> = Vec::new();
    // Failures already in the log: written once, not at every retry.
    let mut reported: Vec<Shortcut> = Vec::new();
    loop {
        if debug::on() {
            let front = front_window(&app);
            if front != last_front {
                debug::line(format!("[focus] in front: {front}"));
                last_front = front;
            }
        } else {
            last_front.clear();
        }
        let active = active_bindings(&app);
        #[cfg(target_os = "linux")]
        sync_mouse_grabs(&active);
        let mut desired: Vec<(Shortcut, Action)> = Vec::new();
        for (binding, action) in active {
            if let Some(s) = to_shortcut(&binding)
                && !desired.iter().any(|(d, _)| *d == s)
            {
                desired.push((s, action));
            }
        }
        // A copy of the list: the lock isn't held while shortcuts are (un)registered. The plugin
        // waits for the main thread there (and on Linux for its X11 thread), which may be
        // handing a key press to `on_shortcut`, which needs the lock: the app would freeze.
        let registered = app.state::<Registered>().0.lock().unwrap_or_else(|e| e.into_inner()).clone();
        failed.retain(|(s, at)| at.elapsed() < RETRY_FAILED && desired.iter().any(|(d, _)| d == s));
        reported.retain(|s| desired.iter().any(|(d, _)| d == s));
        if registered != desired {
            let shortcuts = app.global_shortcut();
            for (shortcut, action) in &registered {
                if !desired.iter().any(|(s, _)| s == shortcut) {
                    let _ = shortcuts.unregister(*shortcut);
                    debug::line(format!("[keys] freed {shortcut} ({action:?}): other apps get this key again"));
                }
            }
            let mut now: Vec<(Shortcut, Action)> = Vec::new();
            for &(shortcut, action) in &desired {
                if registered.iter().any(|(s, _)| *s == shortcut) {
                    now.push((shortcut, action)); // Already held: only its action may change.
                } else if failed.iter().any(|(s, _)| *s == shortcut) {
                    // Failed a moment ago: tried again later.
                } else {
                    match shortcuts.register(shortcut) {
                        Ok(()) => {
                            debug::line(format!(
                                "[keys] reserved {shortcut} ({action:?}): other apps don't get this key while it is reserved ({})",
                                reserve_reason(&app, action)
                            ));
                            now.push((shortcut, action));
                        }
                        Err(e) => {
                            if !reported.contains(&shortcut) {
                                reported.push(shortcut);
                                crate::log::line(format!("[hotkeys] cannot register {action:?}: {e}"));
                            }
                            debug::line(format!("[keys] CANNOT reserve {shortcut} ({action:?}): {e} (another app may hold this key)"));
                            failed.push((shortcut, std::time::Instant::now()));
                        }
                    }
                }
            }
            *app.state::<Registered>().0.lock().unwrap_or_else(|e| e.into_inner()) = now;
        }
        std::thread::sleep(Duration::from_millis(100));
    }
}

// ---- Mouse buttons -------------------------------------------------------

/// Button-up message to swallow after a swallowed button-down (0 = none).
static SWALLOW_UP: AtomicU32 = AtomicU32::new(0);

/// True while a mouse button bound to a shortcut is held. Windows doesn't see a swallowed
/// button as down, so the hook keeps track of it.
pub fn action_button_held() -> bool {
    SWALLOW_UP.load(Ordering::SeqCst) != 0
}

fn modifiers_match(binding: &Binding) -> bool {
    binding.has("Ctrl") == is_key_down(vk::CONTROL)
        && binding.has("Alt") == is_key_down(vk::MENU)
        && binding.has("Shift") == is_key_down(vk::SHIFT)
}

#[cfg(windows)]
unsafe extern "system" fn mouse_proc(code: i32, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
    use windows::Win32::UI::WindowsAndMessaging::{
        CallNextHookEx, LLMHF_INJECTED, MSLLHOOKSTRUCT, WM_LBUTTONDOWN, WM_LBUTTONUP, WM_MBUTTONDOWN, WM_MBUTTONUP,
        WM_RBUTTONDOWN, WM_RBUTTONUP, WM_XBUTTONDOWN, WM_XBUTTONUP,
    };
    if code >= 0
        && let Some(app) = HOOK_APP.get()
    {
        // SAFETY: for WH_MOUSE_LL, lparam points to an MSLLHOOKSTRUCT.
        let info = unsafe { &*(lparam.0 as *const MSLLHOOKSTRUCT) };
        let msg = wparam.0 as u32;
        let x_button = || if (info.mouseData >> 16) & 0xFFFF == 1 { "MouseBack" } else { "MouseForward" };
        let (button, up_msg) = match msg {
            WM_LBUTTONDOWN => (Some("MouseLeft"), WM_LBUTTONUP),
            WM_RBUTTONDOWN => (Some("MouseRight"), WM_RBUTTONUP),
            WM_MBUTTONDOWN => (Some("MouseMiddle"), WM_MBUTTONUP),
            WM_XBUTTONDOWN => (Some(x_button()), WM_XBUTTONUP),
            _ => (None, 0),
        };
        let injected = info.flags & LLMHF_INJECTED != 0;
        if !injected {
            if let Some(button) = button {
                let action = active_bindings(app)
                    .into_iter()
                    .find(|(b, _)| b.code == button && modifiers_match(b))
                    .map(|(_, a)| a);
                if let Some(action) = action {
                    debug::line(format!("[keys] mouse button {button} -> {action:?} (the click is kept from other apps)"));
                    SWALLOW_UP.store(up_msg, Ordering::SeqCst);
                    let app = app.clone();
                    std::thread::spawn(move || run_action(&app, action));
                    return LRESULT(1);
                }
            } else if msg != 0 && SWALLOW_UP.load(Ordering::SeqCst) == msg {
                SWALLOW_UP.store(0, Ordering::SeqCst);
                return LRESULT(1);
            }
        }
    }
    // SAFETY: forwarding the hook call unchanged.
    unsafe { CallNextHookEx(None, code, wparam, lparam) }
}

/// "Open the LazyPoe2 window" on a keyboard key: the key state is read every few milliseconds,
/// like any app checking whether a key is held, so the key keeps working everywhere else.
/// One press opens the window once (holding the key doesn't repeat it).
pub fn watch_show_window_key(app: AppHandle) {
    let mut bindings: Vec<Binding> = Vec::new();
    let mut refreshed = std::time::Instant::now() - Duration::from_secs(1);
    let mut was_down = false;
    loop {
        std::thread::sleep(Duration::from_millis(20));
        // The settings are read twice a second, not at each poll.
        if refreshed.elapsed() >= Duration::from_millis(500) {
            let current = settings::current(&app);
            bindings = [current.shortcuts.show_window, current.alt_shortcuts.show_window]
                .into_iter()
                .filter(|b| b.is_set() && !b.is_mouse())
                .collect();
            refreshed = std::time::Instant::now();
        }
        // Down: one of the keys (main or alternate) with its modifiers.
        let pressed = bindings.iter().find(|b| is_key_down(b.vk as u16) && modifiers_match(b));
        let down = pressed.is_some();
        if let Some(b) = pressed.filter(|_| !was_down) {
            debug::line(format!("[keys] {} seen: opening the LazyPoe2 window (the key still reaches other apps)", b.label));
            let app = app.clone();
            std::thread::spawn(move || run_action(&app, Action::ShowWindow));
        }
        was_down = down;
    }
}

/// Why a shortcut is reserved now (for the problem recording).
fn reserve_reason(app: &AppHandle, action: Action) -> &'static str {
    match action {
        Action::ShowWindow => "a mouse button, always",
        Action::CloseOverlay => "the overlay is shown and the game is in front",
        Action::Hideout => "chat commands are turned on and the game is in front",
        _ if overlay::is_focused(app) => "the overlay is in front",
        _ => "the game is in front",
    }
}

/// Which kind of window is in front: never its title (it could be anything personal).
fn front_window(app: &AppHandle) -> String {
    let fg = crate::win::foreground();
    if crate::win::find_game_window().is_some_and(|g| g == fg) {
        let size = crate::win::game_client_rect().map(|r| format!(", client area {}x{}", r.width, r.height)).unwrap_or_default();
        return format!("the game{size}");
    }
    if overlay::is_focused(app) {
        return "the LazyPoe2 overlay".into();
    }
    if let Some(main) = app.get_webview_window("main")
        && crate::win::window_handle(&main).is_some_and(|h| h == fg)
    {
        return "the LazyPoe2 window".into();
    }
    let game = if crate::win::find_game_window().is_some() { "running" } else { "not found" };
    format!("another window (game window {game})")
}

/// Writes the shortcuts reserved right now, and the mouse bindings, to the problem recording.
pub fn log_registered(app: &AppHandle) {
    let registered = app.state::<Registered>().0.lock().unwrap().clone();
    let list = registered.iter().map(|(s, a)| format!("{s} ({a:?})")).collect::<Vec<_>>().join(", ");
    debug::line(format!("[keys] reserved now: {}", if list.is_empty() { "none".into() } else { list }));
}

/// Keys LazyPoe2 released for the item copy (Alt, the shortcut's key) while the user still held
/// them: the system then thinks them up, so they count as held until the keyboard really
/// releases them. Only kept while that release can be seen: the keyboard hook on Windows, X11's
/// raw key events on Linux (see `keyboard_watched`).
static RELEASED_BY_COPY: [AtomicBool; 256] = [const { AtomicBool::new(false) }; 256];
static KEYBOARD_HOOK: AtomicBool = AtomicBool::new(false);
/// Shortcut keys still held after their action: their key repeats are kept from the game until
/// they're released (Ctrl let go first, the repeats of D would move the character).
/// Windows only for now (the keyboard hook keeps them); on Linux nothing reads it yet.
static SWALLOW_REPEATS: [AtomicBool; 256] = [const { AtomicBool::new(false) }; 256];

/// Linux: the physical keyboard's releases are seen from now on (x11.rs, raw key events).
#[cfg(target_os = "linux")]
pub fn keyboard_watched() {
    KEYBOARD_HOOK.store(true, Ordering::SeqCst);
}

/// Linux: the keyboard really released a key (not one LazyPoe2 sent). `is_key` says whether a
/// virtual-key code is that key: the ones released by the copy stop counting as held.
#[cfg(target_os = "linux")]
pub fn physical_release(is_key: impl Fn(u16) -> bool) {
    for (vk, released) in RELEASED_BY_COPY.iter().enumerate() {
        if released.load(Ordering::SeqCst) && is_key(vk as u16) {
            released.store(false, Ordering::SeqCst);
            debug::line(format!("[keys] vk 0x{vk:02x} released on the keyboard (it no longer counts as held)"));
        }
    }
}

/// Ctrl, Alt, Shift: the keyboard says which side (0xA0–0xA5), the bindings say neither.
#[cfg(windows)]
fn either_side(vk: u32) -> u32 {
    match vk {
        0xA0 | 0xA1 => 0x10,
        0xA2 | 0xA3 => 0x11,
        0xA4 | 0xA5 => 0x12,
        _ => vk,
    }
}

#[cfg(windows)]
unsafe extern "system" fn keyboard_proc(code: i32, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
    use windows::Win32::UI::WindowsAndMessaging::{CallNextHookEx, KBDLLHOOKSTRUCT, LLKHF_INJECTED, WM_KEYDOWN, WM_KEYUP, WM_SYSKEYDOWN, WM_SYSKEYUP};
    if code >= 0 && matches!(wparam.0 as u32, WM_KEYDOWN | WM_SYSKEYDOWN) {
        // SAFETY: for WH_KEYBOARD_LL, lparam points to a KBDLLHOOKSTRUCT.
        let info = unsafe { &*(lparam.0 as *const KBDLLHOOKSTRUCT) };
        if info.flags.0 & LLKHF_INJECTED.0 == 0 && SWALLOW_REPEATS[(info.vkCode & 0xFF) as usize].load(Ordering::SeqCst) {
            // A repeat of a shortcut key still held: kept from the game (nothing is sent).
            return LRESULT(1);
        }
    }
    if code >= 0 && matches!(wparam.0 as u32, WM_KEYUP | WM_SYSKEYUP) {
        // SAFETY: for WH_KEYBOARD_LL, lparam points to a KBDLLHOOKSTRUCT.
        let info = unsafe { &*(lparam.0 as *const KBDLLHOOKSTRUCT) };
        if info.flags.0 & LLKHF_INJECTED.0 == 0 {
            RELEASED_BY_COPY[(either_side(info.vkCode) & 0xFF) as usize].store(false, Ordering::SeqCst);
            SWALLOW_REPEATS[(info.vkCode & 0xFF) as usize].store(false, Ordering::SeqCst);
        }
    }
    // SAFETY: passes the event on unchanged (only watched, never kept from other apps).
    unsafe { CallNextHookEx(None, code, wparam, lparam) }
}

/// A new copy: forget the keys released by the last one.
pub fn forget_released_keys() {
    RELEASED_BY_COPY.iter().for_each(|k| k.store(false, Ordering::SeqCst));
}

/// The user still holds this shortcut key: its repeats go nowhere until they release it.
pub fn swallow_repeats(vk: u16) {
    if KEYBOARD_HOOK.load(Ordering::SeqCst) {
        SWALLOW_REPEATS[(vk & 0xFF) as usize].store(true, Ordering::SeqCst);
    }
}

/// The item copy released this key while the user held it.
pub fn released_by_copy(vk: u16) {
    if KEYBOARD_HOOK.load(Ordering::SeqCst) {
        RELEASED_BY_COPY[(vk & 0xFF) as usize].store(true, Ordering::SeqCst);
        debug::line(format!("[keys] vk 0x{vk:02x} released for the copy while held: counts as held until the keyboard releases it"));
    }
}

/// The item copy released this key while the user held it, and the keyboard hasn't let it go yet.
#[cfg(target_os = "linux")]
pub fn held_through_copy(vk: u16) -> bool {
    RELEASED_BY_COPY[(vk & 0xFF) as usize].load(Ordering::SeqCst)
}

/// Whether the user holds this key down (Ctrl, Alt, Shift: either side), released by the copy or not.
pub fn key_held(vk: u16) -> bool {
    is_key_down(vk) || RELEASED_BY_COPY[(vk & 0xFF) as usize].load(Ordering::SeqCst)
}

/// The app, for the Windows hook procedures (plain functions, with no state of their own).
#[cfg(windows)]
static HOOK_APP: std::sync::OnceLock<AppHandle> = std::sync::OnceLock::new();

/// Installs the low-level mouse and keyboard hooks on their own thread (they need a message loop).
#[cfg(windows)]
pub fn start_mouse_hook(app: AppHandle) {
    use windows::Win32::UI::WindowsAndMessaging::{GetMessageW, MSG, SetWindowsHookExW, WH_KEYBOARD_LL, WH_MOUSE_LL};
    let _ = HOOK_APP.set(app);
    std::thread::spawn(|| {
        // SAFETY: installs global low-level hooks; the message loop below keeps them alive.
        unsafe {
            match SetWindowsHookExW(WH_KEYBOARD_LL, Some(keyboard_proc), None, 0) {
                Ok(_) => KEYBOARD_HOOK.store(true, Ordering::SeqCst),
                Err(e) => crate::log::line(format!("[hotkeys] keyboard hook failed: {e}")),
            }
            if let Err(e) = SetWindowsHookExW(WH_MOUSE_LL, Some(mouse_proc), None, 0) {
                crate::log::line(format!("[hotkeys] mouse hook failed: {e}"));
                return;
            }
            let mut msg = MSG::default();
            while GetMessageW(&mut msg, None, 0, 0).as_bool() {}
        }
    });
}

/// Linux: shortcuts on mouse buttons, through X11 button grabs (x11.rs). A grabbed click goes
/// to LazyPoe2 only, as with the Windows hook: the game never gets it.
#[cfg(target_os = "linux")]
pub fn start_mouse_hook(app: AppHandle) {
    crate::win::start_mouse_grabs(
        move |code, modifiers| {
            let action = active_bindings(&app)
                .into_iter()
                .find(|(b, _)| b.code == code && grab_modifiers(b) == modifiers)
                .map(|(_, a)| a);
            if let Some(action) = action {
                debug::line(format!("[keys] mouse button {code} -> {action:?} (the click is kept from other apps)"));
                SWALLOW_UP.store(1, Ordering::SeqCst);
                let app = app.clone();
                std::thread::spawn(move || run_action(&app, action));
            }
        },
        || SWALLOW_UP.store(0, Ordering::SeqCst),
    );
}

/// A binding's modifiers as X11 counts them (Shift 1, Ctrl 4, Alt 8).
#[cfg(target_os = "linux")]
fn grab_modifiers(binding: &Binding) -> u16 {
    [("Shift", 1), ("Ctrl", 4), ("Alt", 8)].iter().filter(|(m, _)| binding.has(m)).map(|(_, bit)| bit).sum()
}

/// Linux: the mouse buttons bound to the shortcuts active now are grabbed, the others let go.
#[cfg(target_os = "linux")]
fn sync_mouse_grabs(active: &[(Binding, Action)]) {
    let mut grabs: Vec<crate::win::ButtonGrab> = Vec::new();
    for (binding, _) in active.iter().filter(|(b, _)| b.is_mouse()) {
        let Some(button) = crate::win::mouse_button_number(&binding.code) else { continue };
        let grab = crate::win::ButtonGrab { button, modifiers: grab_modifiers(binding) };
        // Never a plain left or right click (the options refuse them too): the game would lose them.
        if (button == 1 || button == 3) && grab.modifiers == 0 {
            continue;
        }
        if !grabs.contains(&grab) {
            grabs.push(grab);
        }
    }
    crate::win::set_mouse_grabs(grabs);
}
