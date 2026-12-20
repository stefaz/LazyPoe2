//! Linux counterpart of win.rs, over X11: the game (Proton/Wine) runs as an X11 window, through
//! XWayland on a Wayland desktop, and LazyPoe2's own windows are made X11 windows too (see
//! `lib.rs`, GDK_BACKEND), so both can be found, placed and compared.
//!
//! The same GGG rules as on Windows: only window and input state is read, the clipboard is
//! read once per key press, and the only keys sent are the item copy (XTEST, as SendInput).
//! On a Wayland desktop, XWayland only sees the keyboard and the mouse while an X11 window
//! (the game, an overlay) is in front: exactly when the shortcuts are meant to work.

use std::collections::HashMap;
use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::{Mutex, OnceLock};
use std::time::{Duration, Instant};

use raw_window_handle::{HasWindowHandle, RawWindowHandle};
use tauri::WebviewWindow;
use x11rb::connection::Connection;
use x11rb::protocol::Event;
use x11rb::protocol::randr::ConnectionExt as _;
use x11rb::protocol::xfixes::{ConnectionExt as _, SelectionEventMask};
use x11rb::protocol::xinput::{self, ConnectionExt as _, XIEventMask};
use x11rb::protocol::xproto::{
    Atom, AtomEnum, ButtonIndex, ClientMessageEvent, ConnectionExt as _, CreateWindowAux, EventMask, GrabMode, ImageFormat,
    KeyButMask, ModMask, Window, WindowClass,
};
use x11rb::protocol::xtest::ConnectionExt as _;
use x11rb::rust_connection::RustConnection;

use crate::vk;

/// A window, as an integer (comparable, and Send).
pub type Handle = isize;

/// A screen rectangle in physical pixels.
#[derive(Clone, Copy)]
pub struct Rect {
    pub left: i32,
    pub top: i32,
    pub width: i32,
    pub height: i32,
}

/// A window's or a screen's edges, in physical pixels (right and bottom excluded).
#[derive(Clone, Copy, Default)]
pub struct Bounds {
    pub left: i32,
    pub top: i32,
    pub right: i32,
    pub bottom: i32,
}

/// The game window's title, as on Windows (Wine gives its windows their Windows title).
const GAME_TITLE: &str = "Path of Exile 2";
/// The game's window class under Steam (Proton names it after the Steam app id).
const GAME_CLASS: &str = "steam_app_2694490";

struct Atoms {
    clipboard: Atom,
    net_active_window: Atom,
    net_client_list: Atom,
    net_wm_name: Atom,
    utf8_string: Atom,
}

struct X {
    conn: RustConnection,
    root: Window,
    atoms: Atoms,
}

fn intern(conn: &RustConnection, name: &str) -> Result<Atom, Box<dyn std::error::Error>> {
    Ok(conn.intern_atom(false, name.as_bytes())?.reply()?.atom)
}

fn connect() -> Result<X, Box<dyn std::error::Error>> {
    let (conn, screen) = RustConnection::connect(None)?;
    let root = conn.setup().roots[screen].root;
    let atoms = Atoms {
        clipboard: intern(&conn, "CLIPBOARD")?,
        net_active_window: intern(&conn, "_NET_ACTIVE_WINDOW")?,
        net_client_list: intern(&conn, "_NET_CLIENT_LIST")?,
        net_wm_name: intern(&conn, "_NET_WM_NAME")?,
        utf8_string: intern(&conn, "UTF8_STRING")?,
    };
    Ok(X { conn, root, atoms })
}

/// The X server connection, made once. None without an X server (a Wayland desktop without
/// XWayland): then no game window is ever found, and the shortcuts do nothing.
fn x() -> Option<&'static X> {
    static X: OnceLock<Option<X>> = OnceLock::new();
    X.get_or_init(|| match connect() {
        Ok(x) => Some(x),
        Err(e) => {
            crate::log::line(format!("No X11 display ({e}): LazyPoe2 can't see the game window. Is XWayland running?"));
            None
        }
    })
    .as_ref()
}

/// GDK_BACKEND as the desktop set it (None: not set), before `prefer_x11`.
static ORIGINAL_GDK_BACKEND: OnceLock<Option<std::ffi::OsString>> = OnceLock::new();

/// Keeps the desktop's GDK_BACKEND through LazyPoe2's own restarts (after an update it starts
/// again with its own environment, x11 included). Empty: the desktop set none.
pub const DESKTOP_GDK_BACKEND: &str = "LAZYPOE2_DESKTOP_GDK_BACKEND";

/// LazyPoe2's windows are made X11 windows (XWayland on a Wayland desktop), like the game under
/// Proton: Wayland lets no app place its windows or see the others, which the overlay needs
/// (over the game, beside the cursor). Without XWayland, GTK falls back to Wayland: the app
/// runs, without the overlay over the game. LAZYPOE2_WAYLAND=1 keeps the desktop's choice.
pub fn prefer_x11() {
    let original = match std::env::var_os(DESKTOP_GDK_BACKEND) {
        Some(saved) => Some(saved).filter(|v| !v.is_empty()),
        None => std::env::var_os("GDK_BACKEND"),
    };
    // SAFETY: at start-up, before any other thread exists.
    unsafe { std::env::set_var(DESKTOP_GDK_BACKEND, original.clone().unwrap_or_default()) };
    ORIGINAL_GDK_BACKEND.get_or_init(|| original);
    if std::env::var_os("LAZYPOE2_WAYLAND").is_none() {
        // SAFETY: as above.
        unsafe { std::env::set_var("GDK_BACKEND", "x11,wayland") };
    }
    prefer_shm_rendering_on_nvidia();
}

/// Set (to 1) when WEBKIT_DMABUF_RENDERER_FORCE_SHM is LazyPoe2's own choice, not the user's:
/// then the apps it opens don't get it. Kept through LazyPoe2's own restarts.
pub const OWN_WEBKIT_SHM: &str = "LAZYPOE2_WEBKIT_SHM";

/// NVIDIA's driver: WebKitGTK's GPU-buffer (DMA-BUF) rendering shows a blank window there.
/// Shared-memory buffers draw the whole overlay; the usual WEBKIT_DISABLE_DMABUF_RENDERER loses
/// parts of it on hover (Linux port by phillipo6). Only when the user chose no renderer.
fn prefer_shm_rendering_on_nvidia() {
    let chosen = ["WEBKIT_DISABLE_DMABUF_RENDERER", "WEBKIT_DMABUF_RENDERER_FORCE_SHM"]
        .iter()
        .any(|name| std::env::var_os(name).is_some());
    if !chosen && std::path::Path::new("/sys/module/nvidia").exists() {
        // SAFETY: at start-up, before any other thread exists.
        unsafe {
            std::env::set_var("WEBKIT_DMABUF_RENDERER_FORCE_SHM", "1");
            std::env::set_var(OWN_WEBKIT_SHM, "1");
        }
    }
}

/// GDK_BACKEND as the desktop set it, for the apps LazyPoe2 opens (a browser): not its own x11.
pub fn original_gdk_backend() -> Option<std::ffi::OsString> {
    ORIGINAL_GDK_BACKEND.get().cloned().flatten()
}

/// What decides the size of things on screen, for the diagnostic info: the desktop's scale
/// for X11 apps (Xft.dpi) and the variables GTK reads.
pub fn display_info() -> String {
    let dpi = x()
        .and_then(|x| {
            let reply = x
                .conn
                .get_property(false, x.root, AtomEnum::RESOURCE_MANAGER, AtomEnum::STRING, 0, 65536)
                .ok()?
                .reply()
                .ok()?;
            let resources = String::from_utf8_lossy(&reply.value).into_owned();
            resources.lines().find_map(|l| l.strip_prefix("Xft.dpi:").map(|v| v.trim().to_string()))
        })
        .unwrap_or_else(|| "not set".into());
    let var = |name: &str| std::env::var(name).unwrap_or_else(|_| "-".into());
    format!(
        "X11 {}, Xft.dpi {dpi}, GDK_SCALE {}, GDK_DPI_SCALE {}, desktop GDK_BACKEND {}, WebKit shared-memory rendering {}, {}",
        if x().is_some() { "connected" } else { "NOT connected" },
        var("GDK_SCALE"),
        var("GDK_DPI_SCALE"),
        original_gdk_backend().map_or("-".into(), |v| v.to_string_lossy().into_owned()),
        match (std::env::var_os("WEBKIT_DMABUF_RENDERER_FORCE_SHM").is_some(), std::env::var_os(OWN_WEBKIT_SHM).is_some()) {
            (true, true) => "on (NVIDIA)",
            (true, false) => "on (set by the user)",
            _ => "off",
        },
        if std::env::var_os("APPIMAGE").is_some() { "AppImage" } else { "not an AppImage" }
    )
}

/// Who owns the clipboard now (an X11 window; Wine makes a new one at each copy in the game).
pub fn clipboard_owner() -> u32 {
    x().and_then(|x| x.conn.get_selection_owner(x.atoms.clipboard).ok()?.reply().ok()).map_or(0, |r| r.owner)
}

/// Starts watching the clipboard (for the item copy) and the keyboard's releases (for keys the
/// copy released while still held). Called once at start-up.
pub fn init() {
    std::thread::spawn(|| {
        if let Err(e) = watch_clipboard() {
            crate::log::line(format!("[clipboard] can't watch the clipboard ({e}): the item copy won't work."));
        }
    });
    std::thread::spawn(|| {
        if let Err(e) = watch_key_releases() {
            crate::log::line(format!("[hotkeys] can't watch the keyboard ({e}): a key held through the item copy counts as released."));
        }
    });
}

// ---- Game window and focus ------------------------------------------------

fn property32(x: &X, window: Window, property: Atom, kind: impl Into<Atom>) -> Vec<u32> {
    x.conn
        .get_property(false, window, property, kind, 0, 4096)
        .ok()
        .and_then(|c| c.reply().ok())
        .and_then(|r| r.value32().map(|v| v.collect()))
        .unwrap_or_default()
}

fn property_text(x: &X, window: Window, property: Atom, kind: impl Into<Atom>) -> Option<String> {
    let reply = x.conn.get_property(false, window, property, kind, 0, 1024).ok()?.reply().ok()?;
    (reply.format == 8 && !reply.value.is_empty()).then(|| String::from_utf8_lossy(&reply.value).into_owned())
}

fn has_game_title(x: &X, window: Window) -> bool {
    let title = property_text(x, window, x.atoms.net_wm_name, x.atoms.utf8_string)
        .or_else(|| property_text(x, window, AtomEnum::WM_NAME.into(), AtomEnum::STRING));
    title.as_deref() == Some(GAME_TITLE)
}

/// One of the game's windows under Steam: its main window, but also any other it opens.
fn has_game_class(x: &X, window: Window) -> bool {
    // WM_CLASS: instance and class, each ended by a zero byte.
    property_text(x, window, AtomEnum::WM_CLASS.into(), AtomEnum::STRING)
        .is_some_and(|class| class.split('\0').any(|part| part.eq_ignore_ascii_case(GAME_CLASS)))
}

/// The windows the window manager manages; without one, the top-level windows and their children.
fn client_windows(x: &X) -> Vec<Window> {
    let list = property32(x, x.root, x.atoms.net_client_list, AtomEnum::WINDOW);
    if !list.is_empty() {
        return list;
    }
    let children = |w: Window| x.conn.query_tree(w).ok().and_then(|c| c.reply().ok()).map(|r| r.children).unwrap_or_default();
    children(x.root).into_iter().flat_map(|w| std::iter::once(w).chain(children(w))).collect()
}

/// The last game window found, whether by its title, and when the windows were last searched.
struct Game {
    window: Option<Window>,
    by_title: bool,
    searched: Option<Instant>,
}

static GAME: Mutex<Game> = Mutex::new(Game { window: None, by_title: false, searched: None });

/// How often the windows are searched again while the game isn't found by its title.
const SEARCH_AGAIN: Duration = Duration::from_millis(500);

/// The game's main window: the one with its title; else, the largest window of its Steam
/// class (not a launcher or a dialog of the game), searched again until the title shows.
pub fn find_game_window() -> Option<Handle> {
    let x = x()?;
    let mut game = GAME.lock().unwrap_or_else(|e| e.into_inner());
    let recent = game.searched.is_some_and(|at| at.elapsed() < SEARCH_AGAIN);
    match game.window {
        Some(window) if game.by_title && has_game_title(x, window) => return Some(window as Handle),
        Some(window) if !game.by_title && recent && has_game_class(x, window) => return Some(window as Handle),
        None if recent => return None,
        _ => {}
    }
    let windows = client_windows(x);
    let (window, by_title) = match windows.iter().copied().find(|&w| has_game_title(x, w)) {
        Some(window) => (Some(window), true),
        None => {
            let area = |w: Window| client_rect(x, w).map_or(0, |r| r.width as i64 * r.height as i64);
            (windows.iter().copied().filter(|&w| has_game_class(x, w)).max_by_key(|&w| area(w)), false)
        }
    };
    *game = Game { window, by_title, searched: Some(Instant::now()) };
    window.map(|w| w as Handle)
}

/// The window in front (0 when none, or when a Wayland window is in front).
pub fn foreground() -> Handle {
    let Some(x) = x() else { return 0 };
    match property32(x, x.root, x.atoms.net_active_window, AtomEnum::WINDOW).first() {
        Some(&window) => window as Handle,
        // No window manager telling which is active: the window with the keyboard.
        None => x.conn.get_input_focus().ok().and_then(|c| c.reply().ok()).map_or(0, |r| r.focus as Handle),
    }
}

/// True when the game window is in front.
pub fn is_game_focused() -> bool {
    find_game_window().is_some_and(|game| game == foreground())
}

/// Asks the window manager to put this window in front (the game, back from the overlay).
pub fn activate(window: Handle) {
    let Some(x) = x() else { return };
    // Source 2: a "pager", which window managers obey (an application's request may be refused).
    let event = ClientMessageEvent::new(32, window as Window, x.atoms.net_active_window, [2, x11rb::CURRENT_TIME, 0, 0, 0]);
    let mask = EventMask::SUBSTRUCTURE_REDIRECT | EventMask::SUBSTRUCTURE_NOTIFY;
    let _ = x.conn.send_event(false, x.root, mask, event);
    let _ = x.conn.flush();
}

/// A window's inside (no frame), on screen.
fn client_rect(x: &X, window: Window) -> Option<Rect> {
    let geometry = x.conn.get_geometry(window).ok()?.reply().ok()?;
    let origin = x.conn.translate_coordinates(window, x.root, 0, 0).ok()?.reply().ok()?;
    Some(Rect {
        left: origin.dst_x as i32,
        top: origin.dst_y as i32,
        width: geometry.width as i32,
        height: geometry.height as i32,
    })
}

/// The game window's client area, on screen.
pub fn game_client_rect() -> Option<Rect> {
    client_rect(x()?, find_game_window()? as Window)
}

/// Rectangle of a window, on screen (this app's windows have no frame).
pub fn window_rect(window: Handle) -> Bounds {
    x().and_then(|x| client_rect(x, window as Window))
        .map(|r| Bounds { left: r.left, top: r.top, right: r.left + r.width, bottom: r.top + r.height })
        .unwrap_or_default()
}

/// The X11 window of one of this app's windows. Asked once per window: it never changes.
pub fn window_handle(window: &WebviewWindow) -> Option<Handle> {
    static HANDLES: Mutex<Option<HashMap<String, Handle>>> = Mutex::new(None);
    let known = HANDLES.lock().unwrap_or_else(|e| e.into_inner()).as_ref().and_then(|h| h.get(window.label()).copied());
    if known.is_some() {
        return known;
    }
    // Asked with the lock released: the main thread answers this, and it may itself be
    // waiting for the lock (a command looking up a window handle).
    let handle = match window.window_handle().ok()?.as_raw() {
        RawWindowHandle::Xlib(h) => h.window as Handle,
        RawWindowHandle::Xcb(h) => h.window.get() as Handle,
        // A Wayland window (no XWayland, or LAZYPOE2_WAYLAND): placing over the game won't work.
        _ => return None,
    };
    HANDLES.lock().unwrap_or_else(|e| e.into_inner()).get_or_insert_with(HashMap::new).insert(window.label().to_string(), handle);
    Some(handle)
}

pub fn cursor_pos() -> (i32, i32) {
    x().and_then(|x| x.conn.query_pointer(x.root).ok()?.reply().ok())
        .map_or((0, 0), |p| (p.root_x as i32, p.root_y as i32))
}

/// Bounds of the screen the point is on.
pub fn monitor_rect(px: i32, py: i32) -> Bounds {
    let Some(x) = x() else { return Bounds::default() };
    let monitors = x.conn.randr_get_monitors(x.root, true).ok().and_then(|c| c.reply().ok()).map(|r| r.monitors);
    let bounds = |l: i16, t: i16, w: u16, h: u16| Bounds {
        left: l as i32,
        top: t as i32,
        right: l as i32 + w as i32,
        bottom: t as i32 + h as i32,
    };
    let screens: Vec<Bounds> = monitors.unwrap_or_default().iter().map(|m| bounds(m.x, m.y, m.width, m.height)).collect();
    if let Some(screen) = screens.iter().find(|s| px >= s.left && px < s.right && py >= s.top && py < s.bottom) {
        return *screen;
    }
    // Outside every screen, or no RandR: the whole X screen.
    let size = x.conn.get_geometry(x.root).ok().and_then(|c| c.reply().ok());
    size.map_or(Bounds::default(), |g| bounds(0, 0, g.width, g.height))
}

// ---- Keys -------------------------------------------------------------------

/// The X keysyms of a virtual-key code (both sides of Ctrl, Alt, Shift).
fn keysyms(vk: u16) -> Vec<u32> {
    let one = |sym: u32| vec![sym];
    match vk {
        0x08 => one(0xff08),                    // BackSpace
        0x09 => one(0xff09),                    // Tab
        0x0D => vec![0xff0d, 0xff8d],           // Return, KP_Enter
        0x10 => vec![0xffe1, 0xffe2],           // Shift
        0x11 => vec![0xffe3, 0xffe4],           // Control
        0x12 => vec![0xffe9, 0xffea, 0xfe03],   // Alt (and AltGr)
        0x13 => one(0xff13),                    // Pause
        0x14 => one(0xffe5),                    // Caps_Lock
        0x1B => one(0xff1b),                    // Escape
        0x20 => one(0x20),                      // space
        0x21 => one(0xff55),                    // Prior
        0x22 => one(0xff56),                    // Next
        0x23 => one(0xff57),                    // End
        0x24 => one(0xff50),                    // Home
        0x25 => one(0xff51),                    // Left
        0x26 => one(0xff52),                    // Up
        0x27 => one(0xff53),                    // Right
        0x28 => one(0xff54),                    // Down
        0x2C => one(0xff61),                    // Print
        0x2D => one(0xff63),                    // Insert
        0x2E => one(0xffff),                    // Delete
        0x30..=0x39 => one(vk as u32),          // 0-9
        0x41..=0x5A => one(vk as u32 + 0x20),   // a-z
        0x5B => one(0xffeb),                    // Super_L
        0x5C => one(0xffec),                    // Super_R
        0x60..=0x69 => one(0xffb0 + (vk as u32 - 0x60)), // KP_0-9
        0x6A => one(0xffaa),                    // KP_Multiply
        0x6B => one(0xffab),                    // KP_Add
        0x6D => one(0xffad),                    // KP_Subtract
        0x6E => one(0xffae),                    // KP_Decimal
        0x6F => one(0xffaf),                    // KP_Divide
        0x70..=0x87 => one(0xffbe + (vk as u32 - 0x70)), // F1-F24
        0x90 => one(0xff7f),                    // Num_Lock
        0x91 => one(0xff14),                    // Scroll_Lock
        0xA0 => one(0xffe1),
        0xA1 => one(0xffe2),
        0xA2 => one(0xffe3),
        0xA3 => one(0xffe4),
        0xA4 => one(0xffe9),
        0xA5 => vec![0xffea, 0xfe03],
        0xBA => one(0x3b),                      // ;
        0xBB => one(0x3d),                      // =
        0xBC => one(0x2c),                      // ,
        0xBD => one(0x2d),                      // -
        0xBE => one(0x2e),                      // .
        0xBF => one(0x2f),                      // /
        0xC0 => one(0x60),                      // `
        0xDB => one(0x5b),                      // [
        0xDC => one(0x5c),                      // backslash
        0xDD => one(0x5d),                      // ]
        0xDE => one(0x27),                      // '
        _ => Vec::new(),
    }
}

/// The keyboard layout (keysyms of each keycode), read again every few seconds.
struct Keymap {
    min_keycode: u8,
    per_keycode: usize,
    keysyms: Vec<u32>,
    read: Instant,
}

static KEYMAP: Mutex<Option<Keymap>> = Mutex::new(None);

/// The keycodes that type this virtual key; the ones typing it unshifted first.
fn keycodes(vk: u16) -> Vec<u8> {
    let Some(x) = x() else { return Vec::new() };
    let mut keymap = KEYMAP.lock().unwrap_or_else(|e| e.into_inner());
    if keymap.as_ref().is_none_or(|k| k.read.elapsed() > Duration::from_secs(5)) {
        let setup = x.conn.setup();
        let (min, max) = (setup.min_keycode, setup.max_keycode);
        if let Some(reply) = x.conn.get_keyboard_mapping(min, max - min + 1).ok().and_then(|c| c.reply().ok()) {
            *keymap = Some(Keymap {
                min_keycode: min,
                per_keycode: (reply.keysyms_per_keycode as usize).max(1),
                keysyms: reply.keysyms,
                read: Instant::now(),
            });
        }
    }
    let Some(keymap) = keymap.as_ref() else { return Vec::new() };
    let wanted = keysyms(vk);
    let mut found = Vec::new();
    let first_layout = keymap.per_keycode.min(2);
    // The first layout: unshifted (column 0), then shifted (1: the digits of a French keyboard).
    keymap.find(&wanted, 0..first_layout, &mut found);
    // Not there (a Russian or Greek first layout has no Latin C): the other layouts' columns.
    if found.is_empty() {
        keymap.find(&wanted, first_layout..keymap.per_keycode, &mut found);
    }
    found
}

impl Keymap {
    /// Adds the keycodes with one of these keysyms in these columns, column by column.
    fn find(&self, wanted: &[u32], columns: std::ops::Range<usize>, found: &mut Vec<u8>) {
        for column in columns {
            for (i, syms) in self.keysyms.chunks(self.per_keycode).enumerate() {
                let code = self.min_keycode as usize + i;
                if code <= 255 && wanted.contains(&syms[column]) && !found.contains(&(code as u8)) {
                    found.push(code as u8);
                }
            }
        }
    }
}

/// Which of these keycodes are down now.
fn down(x: &X, codes: &[u8]) -> Vec<u8> {
    let Some(state) = x.conn.query_keymap().ok().and_then(|c| c.reply().ok()) else { return Vec::new() };
    codes.iter().copied().filter(|&code| state.keys[code as usize / 8] & (1 << (code % 8)) != 0).collect()
}

/// True while a key or mouse button (a virtual-key code, see vk.rs) is held down.
pub fn is_key_down(vk_code: u16) -> bool {
    let Some(x) = x() else { return false };
    let button = match vk_code {
        vk::LBUTTON => Some(KeyButMask::BUTTON1),
        vk::RBUTTON => Some(KeyButMask::BUTTON3),
        0x04 => Some(KeyButMask::BUTTON2),
        // Mouse back and forward (buttons 8 and 9) aren't in X11's button state.
        0x05 | 0x06 => return false,
        _ => None,
    };
    if let Some(button) = button {
        return x.conn.query_pointer(x.root).ok().and_then(|c| c.reply().ok()).is_some_and(|p| p.mask.contains(button));
    }
    !down(x, &keycodes(vk_code)).is_empty()
}

/// Sends these key events (virtual-key code, key up) in one go, in this order (XTEST, the X11
/// SendInput). Returns how many were sent.
pub fn send_keys(keys: &[(u16, bool)]) -> usize {
    const KEY_PRESS: u8 = 2;
    const KEY_RELEASE: u8 = 3;
    let Some(x) = x() else { return 0 };
    let mut sent = 0;
    for &(vk_code, up) in keys {
        let direction = if up { "up" } else { "down" };
        let codes = keycodes(vk_code);
        let Some(&first) = codes.first() else {
            crate::debug::line(format!("[keys] can't send vk 0x{vk_code:02x} {direction}: no key types it in this keyboard layout"));
            continue;
        };
        // A release lets go of each key of it that is down: the right Alt (or AltGr) as well as
        // the left one. A press uses the first.
        let held = if up { down(x, &codes) } else { Vec::new() };
        let targets = if held.is_empty() { vec![first] } else { held };
        let kind = if up { KEY_RELEASE } else { KEY_PRESS };
        let failed = targets
            .iter()
            .filter_map(|&code| x.conn.xtest_fake_input(kind, code, x11rb::CURRENT_TIME, x.root, 0, 0, 0).err())
            .last();
        match failed {
            None => {
                sent += 1;
                crate::debug::line(format!("[keys] sent vk 0x{vk_code:02x} {direction} (keycode {targets:?})"));
            }
            Some(e) => crate::debug::line(format!("[keys] sending vk 0x{vk_code:02x} {direction} failed: {e}")),
        }
    }
    let _ = x.conn.flush();
    sent
}

// ---- Clipboard --------------------------------------------------------------

/// Goes up whenever something takes the clipboard (XFixes tells): the X11 equivalent of
/// Windows' clipboard sequence number. Wine takes it again at each copy in the game.
static CLIPBOARD_SEQUENCE: AtomicU32 = AtomicU32::new(0);

/// A number that goes up whenever anything is copied: checking it doesn't read the clipboard.
pub fn clipboard_sequence() -> u32 {
    CLIPBOARD_SEQUENCE.load(Ordering::SeqCst)
}

/// The program a window belongs to, from its class ("firefox"), for the problem recording:
/// never its title, which could be anything personal (a mail's subject…).
fn describe(window: Window) -> String {
    let Some(x) = x().filter(|_| window != 0) else { return String::new() };
    match property_text(x, window, AtomEnum::WM_CLASS.into(), AtomEnum::STRING) {
        Some(class) => format!(" [{}]", class.trim_end_matches('\0').replace('\0', "/")),
        // Wine's clipboard windows have none.
        None => " (no class)".into(),
    }
}

/// Waits for clipboard owner changes, on its own connection (it blocks).
fn watch_clipboard() -> Result<(), Box<dyn std::error::Error>> {
    let (conn, screen) = RustConnection::connect(None)?;
    let root = conn.setup().roots[screen].root;
    conn.xfixes_query_version(5, 0)?.reply()?;
    let clipboard = intern(&conn, "CLIPBOARD")?;
    // XFixes reports to a window: a hidden one of our own.
    let window = conn.generate_id()?;
    conn.create_window(0, window, root, 0, 0, 1, 1, 0, WindowClass::INPUT_ONLY, 0, &CreateWindowAux::new())?;
    conn.xfixes_select_selection_input(window, clipboard, SelectionEventMask::SET_SELECTION_OWNER)?;
    conn.flush()?;
    crate::log::line("Linux: watching the clipboard (X11).");
    loop {
        if let Event::XfixesSelectionNotify(event) = conn.wait_for_event()? {
            let number = CLIPBOARD_SEQUENCE.fetch_add(1, Ordering::SeqCst) + 1;
            if crate::debug::on() {
                crate::debug::line(format!("[clipboard] new owner 0x{:x}{} (change {number})", event.owner, describe(event.owner)));
            }
        }
    }
}

// ---- Physical key releases ----------------------------------------------------

/// The item copy sends Alt's release while the user may still hold it: X11 then thinks it up.
/// XInput2's raw key events tell each release's device, so the keyboard's own releases (not the
/// XTEST device's, which carries the keys LazyPoe2 sends) say when the user really let go: the
/// Linux counterpart of the Windows keyboard hook. Only watched, never kept from other apps.
fn watch_key_releases() -> Result<(), Box<dyn std::error::Error>> {
    // XInput2's special device ids: every device, and the master (core) devices.
    const ALL_DEVICES: u16 = 0;
    const ALL_MASTER_DEVICES: u16 = 1;
    let (conn, screen) = RustConnection::connect(None)?;
    let root = conn.setup().roots[screen].root;
    conn.xinput_xi_query_version(2, 2)?.reply()?;
    let devices = conn.xinput_xi_query_device(ALL_DEVICES)?.reply()?.infos;
    let xtest: Vec<u16> = devices
        .iter()
        .filter(|d| String::from_utf8_lossy(&d.name).contains("XTEST"))
        .map(|d| d.deviceid)
        .collect();
    let mask = xinput::EventMask { deviceid: ALL_MASTER_DEVICES, mask: vec![XIEventMask::RAW_KEY_RELEASE] };
    conn.xinput_xi_select_events(root, &[mask])?;
    conn.flush()?;
    crate::hotkeys::keyboard_watched();
    crate::log::line(format!("Linux: watching the keyboard's releases (LazyPoe2's own keys come from device {xtest:?})."));
    loop {
        if let Event::XinputRawKeyRelease(release) = conn.wait_for_event()?
            && !xtest.contains(&release.sourceid)
            && let Ok(code) = u8::try_from(release.detail)
        {
            crate::hotkeys::physical_release(|vk_code| keycodes(vk_code).contains(&code));
        }
    }
}

// ---- Mouse buttons ------------------------------------------------------------

/// A mouse button bound to a shortcut: its X11 number and modifiers (Shift 1, Ctrl 4, Alt 8).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ButtonGrab {
    pub button: u8,
    pub modifiers: u16,
}

/// The X11 number of a binding's mouse button ("MouseBack"…).
pub fn mouse_button_number(code: &str) -> Option<u8> {
    Some(match code {
        "MouseLeft" => 1,
        "MouseMiddle" => 2,
        "MouseRight" => 3,
        "MouseBack" => 8,
        "MouseForward" => 9,
        _ => return None,
    })
}

fn mouse_button_code(number: u8) -> Option<&'static str> {
    ["MouseLeft", "MouseMiddle", "MouseRight", "MouseBack", "MouseForward"]
        .into_iter()
        .find(|code| mouse_button_number(code) == Some(number))
}

/// The modifiers a binding's button is grabbed with; Caps Lock and Num Lock don't count.
const MODIFIERS: u16 = 1 | 4 | 8;
/// Each grab is also made with Caps Lock (2), Num Lock (16) and both on: X11 grabs a button
/// with exactly the modifiers given.
const LOCKS: [u16; 4] = [0, 2, 16, 2 | 16];

/// How long before a mouse button another app held is asked for again.
const RETRY_REFUSED: Duration = Duration::from_secs(5);

/// The buttons to keep from other apps now (`hotkeys`: only while the game or the overlay is in front).
static WANTED_GRABS: Mutex<Vec<ButtonGrab>> = Mutex::new(Vec::new());

pub fn set_mouse_grabs(grabs: Vec<ButtonGrab>) {
    *WANTED_GRABS.lock().unwrap_or_else(|e| e.into_inner()) = grabs;
}

/// Grabs the wanted buttons and reports their presses (button code, modifiers) and releases.
/// A grabbed click goes to LazyPoe2 only: the game never gets it (one press, one action), as
/// with the Windows mouse hook. On a Wayland desktop, only while the pointer is over an X11
/// window (the game).
pub fn start_mouse_grabs(on_press: impl Fn(&'static str, u16) + Send + 'static, on_release: impl Fn() + Send + 'static) {
    std::thread::spawn(move || {
        if let Err(e) = watch_mouse_buttons(on_press, on_release) {
            crate::log::line(format!("[hotkeys] mouse button shortcuts stopped ({e})."));
        }
    });
}

fn watch_mouse_buttons(
    on_press: impl Fn(&'static str, u16),
    on_release: impl Fn(),
) -> Result<(), Box<dyn std::error::Error>> {
    let (conn, screen) = RustConnection::connect(None)?;
    let root = conn.setup().roots[screen].root;
    // Grabs one button (with each lock): false when another app holds it.
    let grab_one = |grab: &ButtonGrab| -> Result<bool, Box<dyn std::error::Error>> {
        let mut taken = false;
        for lock in LOCKS {
            let mask = EventMask::BUTTON_PRESS | EventMask::BUTTON_RELEASE;
            let cookie = conn.grab_button(
                false,
                root,
                mask,
                GrabMode::ASYNC,
                GrabMode::ASYNC,
                x11rb::NONE,
                x11rb::NONE,
                ButtonIndex::from(grab.button),
                ModMask::from(grab.modifiers | lock),
            )?;
            taken |= cookie.check().is_err();
        }
        Ok(!taken)
    };
    let mut grabbed: Vec<ButtonGrab> = Vec::new();
    // Buttons another app held: asked for again now and then, as the keyboard shortcuts are.
    let mut refused: Vec<ButtonGrab> = Vec::new();
    let mut retried = Instant::now();
    loop {
        let wanted = WANTED_GRABS.lock().unwrap_or_else(|e| e.into_inner()).clone();
        if wanted != grabbed {
            for grab in &grabbed {
                for lock in LOCKS {
                    conn.ungrab_button(ButtonIndex::from(grab.button), root, ModMask::from(grab.modifiers | lock))?;
                }
            }
            refused.clear();
            for grab in &wanted {
                if grab_one(grab)? {
                    crate::debug::line(format!("[keys] reserved mouse button {} (modifiers {})", grab.button, grab.modifiers));
                } else {
                    crate::debug::line(format!("[keys] CANNOT reserve mouse button {} (another app holds it): tried again every {} s", grab.button, RETRY_REFUSED.as_secs()));
                    refused.push(*grab);
                }
            }
            conn.flush()?;
            grabbed = wanted;
            retried = Instant::now();
        } else if !refused.is_empty() && retried.elapsed() >= RETRY_REFUSED {
            retried = Instant::now();
            let mut still = Vec::new();
            for grab in refused.drain(..) {
                if grab_one(&grab)? {
                    crate::debug::line(format!("[keys] reserved mouse button {} (modifiers {}), no longer held by another app", grab.button, grab.modifiers));
                } else {
                    still.push(grab);
                }
            }
            refused = still;
            conn.flush()?;
        }
        while let Some(event) = conn.poll_for_event()? {
            match event {
                Event::ButtonPress(press) => {
                    if let Some(code) = mouse_button_code(press.detail) {
                        on_press(code, u16::from(press.state) & MODIFIERS);
                    }
                }
                Event::ButtonRelease(_) => on_release(),
                _ => {}
            }
        }
        std::thread::sleep(Duration::from_millis(10));
    }
}

// ---- Screen capture (screen read) -------------------------------------------

/// The pixels of this part of the screen, BGRA, top row first. Only what lies inside the game
/// window is read, from the game window itself (XWayland's root window has no picture of the
/// windows, and a capture past a window's edge fails); the rest of the area is black, so the
/// image keeps the area's size and coordinates.
pub fn capture(area: Rect) -> Result<(i32, i32, Vec<u8>), String> {
    let x = x().ok_or("No X11 display.")?;
    let game = find_game_window().ok_or("No game window.")? as Window;
    let rect = client_rect(x, game).ok_or("No game window.")?;
    let (width, height) = (area.width.max(0), area.height.max(0));
    let mut pixels = vec![0u8; (width * height * 4) as usize];
    let left = area.left.max(rect.left);
    let top = area.top.max(rect.top);
    let right = (area.left + width).min(rect.left + rect.width);
    let bottom = (area.top + height).min(rect.top + rect.height);
    if right > left && bottom > top {
        let (inner_width, inner_height) = (right - left, bottom - top);
        let reply = x
            .conn
            .get_image(
                ImageFormat::Z_PIXMAP,
                game,
                (left - rect.left) as i16,
                (top - rect.top) as i16,
                inner_width as u16,
                inner_height as u16,
                !0,
            )
            .map_err(|e| format!("Screen capture failed: {e}"))?
            .reply()
            .map_err(|e| format!("Screen capture failed: {e}"))?;
        let row = (inner_width * 4) as usize;
        if reply.depth < 24 || reply.data.len() < row * inner_height as usize {
            return Err(format!("Screen capture failed (an X11 screen of depth {} isn't supported).", reply.depth));
        }
        // Little-endian 24/32-bit pixels are B, G, R, unused: as Windows gives them.
        for y in 0..inner_height {
            let from = y as usize * row;
            let to = (((top - area.top + y) * width + (left - area.left)) * 4) as usize;
            pixels[to..to + row].copy_from_slice(&reply.data[from..from + row]);
        }
    }
    for alpha in pixels.iter_mut().skip(3).step_by(4) {
        *alpha = 255;
    }
    Ok((width, height, pixels))
}

// ---- This app's windows -----------------------------------------------------
// They are made unable to take the focus from the start (tauri.linux.conf.json, "focusable":
// false): GTK then never gives them the keyboard, even when clicked, and the game stays in front.

/// Shows an overlay window over the game without taking the focus.
pub fn show_no_activate(window: &WebviewWindow) -> Result<(), String> {
    let _ = window.set_focusable(false);
    let _ = window.set_always_on_top(true);
    window.show().map_err(|e| e.to_string())
}

/// Like `show_no_activate`, and the mouse goes through it: the game keeps every click.
pub fn show_click_through(window: &WebviewWindow) -> Result<(), String> {
    show_no_activate(window)?;
    // Once shown: a window created hidden has no GDK window yet, and tao stops the whole app
    // on a click-through request for it (an unwrap). Requests run in order: shown first.
    let _ = window.set_ignore_cursor_events(true);
    Ok(())
}

/// Shows again a window hidden by `hide_window`, without taking the focus.
pub fn show_again(window: &WebviewWindow) {
    let _ = window.show();
}

pub fn hide_window(window: &WebviewWindow) {
    let _ = window.hide();
}

pub fn is_window_visible(window: &WebviewWindow) -> bool {
    window.is_visible().unwrap_or(false)
}

/// A box to type in got the focus in the overlay (on: true): the overlay takes the keyboard.
/// Off: the game gets the keyboard back and the overlay goes back to never taking it.
pub fn set_keyboard(window: &WebviewWindow, on: bool) -> Result<(), String> {
    window.set_focusable(on).map_err(|e| e.to_string())?;
    if on {
        window.set_focus().map_err(|e| e.to_string())?;
    } else if let Some(game) = find_game_window()
        && gives_back_front(window)
    {
        activate(game);
    }
    Ok(())
}

/// Whether the overlay, done with the keyboard, should put the game back in front: only when it
/// still has the keyboard (typing ended by a click elsewhere in it), or when it just closed and
/// no window has the keyboard. After an Alt-Tab to another app, that app keeps the front (as on
/// Windows, where only the app in front may hand it over).
fn gives_back_front(window: &WebviewWindow) -> bool {
    let Some(x) = x() else { return false };
    let Some(focus) = x.conn.get_input_focus().ok().and_then(|c| c.reply().ok()).map(|r| r.focus) else { return false };
    // None (0), PointerRoot (1), or the root: no window has the keyboard (or a Wayland one has it).
    let nowhere = focus == x11rb::NONE || focus == 1 || focus == x.root;
    let in_overlay = !nowhere && window_handle(window).is_some_and(|own| is_within(x, focus, own as Window));
    gives_back(in_overlay, nowhere, is_window_visible(window))
}

/// See `gives_back_front`: the overlay has the keyboard, or it is closed and nothing has it.
fn gives_back(keyboard_in_overlay: bool, keyboard_nowhere: bool, overlay_shown: bool) -> bool {
    keyboard_in_overlay || (keyboard_nowhere && !overlay_shown)
}

/// `window` is `ancestor` or inside it.
fn is_within(x: &X, mut window: Window, ancestor: Window) -> bool {
    for _ in 0..32 {
        if window == ancestor {
            return true;
        }
        match x.conn.query_tree(window).ok().and_then(|c| c.reply().ok()) {
            Some(tree) if tree.parent != x11rb::NONE && window != tree.root => window = tree.parent,
            _ => return false,
        }
    }
    false
}

#[cfg(test)]
mod tests {
    use super::*;
    use x11rb::protocol::xproto::{InputFocus, PropMode};
    use x11rb::wrapper::ConnectionExt as _;

    /// Typing ended: the game gets the front back from the overlay, never from another app.
    #[test]
    fn the_front_goes_back_to_the_game_only_from_the_overlay() {
        assert!(gives_back(true, false, true)); // a click elsewhere in the overlay
        assert!(gives_back(false, true, false)); // the overlay closed (Escape) and nothing has the keyboard
        assert!(!gives_back(false, true, true)); // Alt-Tab to a Wayland app: it keeps the front
        assert!(!gives_back(false, false, true)); // Alt-Tab to an X11 app, or a click in the game
        assert!(!gives_back(false, false, false));
    }

    /// A Russian first layout: C types Cyrillic "с" there, Latin "c" only in the second layout.
    #[test]
    fn finds_letters_in_a_second_layout() {
        let keymap = Keymap {
            min_keycode: 54,
            per_keycode: 4,
            // keycode 54: с С c C; keycode 55: м М v V.
            keysyms: vec![0x6d3, 0x6f3, 0x63, 0x43, 0x6cd, 0x6ed, 0x76, 0x56],
            read: Instant::now(),
        };
        let mut found = Vec::new();
        keymap.find(&keysyms(vk::C), 0..2, &mut found);
        assert!(found.is_empty(), "no Latin c in the first layout");
        keymap.find(&keysyms(vk::C), 2..4, &mut found);
        assert_eq!(found, [54]);
    }

    /// A shortcut LazyPoe2 gives up goes back to the other apps right away. The global-shortcut
    /// library used to leave its ungrab unsent until its next grab: after the overlay closed,
    /// Escape stayed LazyPoe2's and never reached the game.
    /// `xvfb-run -a cargo test a_freed_shortcut -- --ignored`.
    #[test]
    #[ignore]
    fn a_freed_shortcut_goes_back_to_the_other_apps() {
        use global_hotkey::GlobalHotKeyManager;
        use global_hotkey::hotkey::{Code, HotKey};
        init();
        let manager = GlobalHotKeyManager::new().expect("an X server (run under xvfb-run)");
        let (other, screen) = RustConnection::connect(None).unwrap();
        let root = other.setup().roots[screen].root;
        let escape = keycodes(0x1B)[0];
        let other_grabs = || {
            let taken = other.grab_key(false, root, ModMask::from(0u16), escape, GrabMode::ASYNC, GrabMode::ASYNC).unwrap().check();
            if taken.is_ok() {
                other.ungrab_key(escape, root, ModMask::from(0u16)).unwrap().check().unwrap();
            }
            taken.is_ok()
        };
        let shortcut = HotKey::new(None, Code::Escape);
        manager.register(shortcut).unwrap();
        assert!(!other_grabs(), "Escape is LazyPoe2's while registered");
        manager.unregister(shortcut).unwrap();
        // The library's thread looks at its messages every 50 ms.
        std::thread::sleep(Duration::from_millis(300));
        assert!(other_grabs(), "Escape still LazyPoe2's after it was freed");
    }

    /// Against a real X server, with a stand-in game window:
    /// `xvfb-run -a cargo test finds_and_drives -- --ignored`.
    #[test]
    #[ignore]
    fn finds_and_drives_a_game_window() {
        init();
        let (game, screen) = RustConnection::connect(None).expect("an X server (run under xvfb-run)");
        let root = game.setup().roots[screen].root;
        let window = game.generate_id().unwrap();
        let red = CreateWindowAux::new().background_pixel(0x00ff_0000);
        game.create_window(0, window, root, 100, 50, 800, 600, 0, WindowClass::INPUT_OUTPUT, 0, &red).unwrap();
        let name = intern(&game, "_NET_WM_NAME").unwrap();
        let utf8 = intern(&game, "UTF8_STRING").unwrap();
        game.change_property8(PropMode::REPLACE, window, name, utf8, GAME_TITLE.as_bytes()).unwrap();
        game.map_window(window).unwrap();
        game.get_input_focus().unwrap().reply().unwrap();
        game.set_input_focus(InputFocus::PARENT, window, x11rb::CURRENT_TIME).unwrap();
        game.get_input_focus().unwrap().reply().unwrap();

        assert_eq!(find_game_window(), Some(window as Handle));
        assert!(is_game_focused());
        let rect = game_client_rect().unwrap();
        assert_eq!((rect.left, rect.top, rect.width, rect.height), (100, 50, 800, 600));
        let screen = monitor_rect(10, 10);
        assert!(screen.right > 0 && screen.bottom > 0);

        // Keys: pressed and released with XTEST, seen held in between.
        assert_eq!(send_keys(&[(vk::CONTROL, false), (vk::C, false)]), 2);
        std::thread::sleep(Duration::from_millis(50));
        assert!(is_key_down(vk::C) && is_key_down(vk::CONTROL));
        assert_eq!(send_keys(&[(vk::C, true), (vk::CONTROL, true)]), 2);
        std::thread::sleep(Duration::from_millis(50));
        assert!(!is_key_down(vk::C) && !is_key_down(vk::CONTROL));

        // Alt released by the copy while held: still held after LazyPoe2's own (XTEST) Alt
        // events, released by the keyboard's. Xvfb has no keyboard: its release is handed over
        // as the raw event thread would.
        let started = Instant::now();
        loop {
            crate::hotkeys::forget_released_keys();
            crate::hotkeys::released_by_copy(vk::MENU);
            if crate::hotkeys::key_held(vk::MENU) || started.elapsed() > Duration::from_secs(2) {
                break;
            }
            std::thread::sleep(Duration::from_millis(10));
        }
        assert!(crate::hotkeys::key_held(vk::MENU), "the raw key events aren't watched");
        send_keys(&[(vk::MENU, false), (vk::MENU, true)]);
        std::thread::sleep(Duration::from_millis(100));
        assert!(crate::hotkeys::key_held(vk::MENU), "LazyPoe2's own Alt release counted as the keyboard's");
        let alt = keycodes(vk::MENU)[0];
        crate::hotkeys::physical_release(|vk_code| keycodes(vk_code).contains(&alt));
        assert!(!crate::hotkeys::key_held(vk::MENU));

        // Clipboard: taking it moves the number on.
        std::thread::sleep(Duration::from_millis(100));
        let before = clipboard_sequence();
        let clipboard = intern(&game, "CLIPBOARD").unwrap();
        game.set_selection_owner(window, clipboard, x11rb::CURRENT_TIME).unwrap();
        game.flush().unwrap();
        let started = Instant::now();
        while clipboard_sequence() == before && started.elapsed() < Duration::from_secs(2) {
            std::thread::sleep(Duration::from_millis(10));
        }
        assert!(clipboard_sequence() > before, "no clipboard change seen");

        // Capture: the window's red, as BGRA.
        let (w, h, pixels) = capture(Rect { left: 110, top: 60, width: 4, height: 2 }).unwrap();
        assert_eq!((w, h, pixels.len()), (4, 2, 32));
        assert_eq!(&pixels[..4], &[0, 0, 255, 255]);
        // Reaching 2 pixels past the window's left edge: black there, the window's red after.
        let (_, _, pixels) = capture(Rect { left: 98, top: 60, width: 4, height: 1 }).unwrap();
        assert_eq!(pixels, [0, 0, 0, 255, 0, 0, 0, 255, 0, 0, 255, 255, 0, 0, 255, 255]);

        // Mouse buttons: a grabbed button (Back, 8) goes to LazyPoe2 only; another (middle) to the game.
        use x11rb::protocol::xproto::ChangeWindowAttributesAux;
        let clicks = EventMask::BUTTON_PRESS | EventMask::BUTTON_RELEASE;
        game.change_window_attributes(window, &ChangeWindowAttributesAux::new().event_mask(clicks)).unwrap();
        game.flush().unwrap();
        let (pressed, presses) = std::sync::mpsc::channel();
        start_mouse_grabs(move |code, modifiers| pressed.send((code, modifiers)).unwrap(), || {});
        set_mouse_grabs(vec![ButtonGrab { button: 8, modifiers: 0 }]);
        std::thread::sleep(Duration::from_millis(100));
        let x = x().unwrap();
        let click = |button: u8| {
            x.conn.xtest_fake_input(4, button, x11rb::CURRENT_TIME, x.root, 300, 300, 0).unwrap();
            x.conn.xtest_fake_input(5, button, x11rb::CURRENT_TIME, x.root, 300, 300, 0).unwrap();
            x.conn.flush().unwrap();
            std::thread::sleep(Duration::from_millis(100));
        };
        x.conn.warp_pointer(x11rb::NONE, x.root, 0, 0, 0, 0, 300, 300).unwrap();
        click(8);
        assert_eq!(presses.recv_timeout(Duration::from_secs(1)).unwrap(), ("MouseBack", 0));
        click(2);
        assert!(presses.try_recv().is_err(), "an ungrabbed button reached LazyPoe2");
        let mut seen = Vec::new();
        while let Some(event) = game.poll_for_event().unwrap() {
            if let Event::ButtonPress(press) = event {
                seen.push(press.detail);
            }
        }
        assert_eq!(seen, [2], "the game got the grabbed button, or not the other one");
        set_mouse_grabs(Vec::new());

        game.destroy_window(window).unwrap();
        game.flush().unwrap();
    }
}
