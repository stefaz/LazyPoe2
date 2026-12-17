//! Small Win32 helpers: game window lookup, cursor, keys, window rectangles, the item copy's
//! keys and clipboard number, and showing the overlays without taking the focus.
//! Read-only queries about windows and input state; nothing touches the game process.
//!
//! The Linux backend (x11.rs) has the same functions: the rest of the app only uses these.

use tauri::WebviewWindow;
use windows::Win32::Foundation::{HWND, POINT, RECT};
use windows::Win32::Graphics::Gdi::{
    ClientToScreen, GetMonitorInfoW, MONITOR_DEFAULTTONEAREST, MONITORINFO, MonitorFromPoint,
};
use windows::Win32::System::DataExchange::GetClipboardSequenceNumber;
use windows::Win32::UI::Input::KeyboardAndMouse::{
    GetAsyncKeyState, INPUT, INPUT_0, INPUT_KEYBOARD, KEYBD_EVENT_FLAGS, KEYBDINPUT, KEYEVENTF_KEYUP, SendInput, VIRTUAL_KEY,
};
use windows::Win32::UI::WindowsAndMessaging::{
    FindWindowW, GWL_EXSTYLE, GetClientRect, GetCursorPos, GetForegroundWindow, GetWindowLongPtrW, GetWindowRect,
    HWND_TOPMOST, IsWindowVisible, SW_HIDE, SW_SHOWNOACTIVATE, SWP_NOACTIVATE, SWP_NOMOVE, SWP_NOSIZE, SetForegroundWindow,
    SetWindowLongPtrW, SetWindowPos, ShowWindow, WS_EX_LAYERED, WS_EX_NOACTIVATE, WS_EX_TRANSPARENT,
};
use windows::core::w;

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

impl From<RECT> for Bounds {
    fn from(r: RECT) -> Self {
        Self { left: r.left, top: r.top, right: r.right, bottom: r.bottom }
    }
}

/// Nothing to start on Windows (the Linux backend watches the clipboard from here).
pub fn init() {}

/// The game's main window, found by its title.
pub fn find_game_window() -> Option<Handle> {
    // SAFETY: plain Win32 call with a static wide string.
    unsafe { FindWindowW(None, w!("Path of Exile 2")) }.ok().map(|h| h.0 as isize)
}

/// Handle of the window in front.
pub fn foreground() -> Handle {
    // SAFETY: plain Win32 call.
    unsafe { GetForegroundWindow() }.0 as isize
}

/// True when the game window is in front.
pub fn is_game_focused() -> bool {
    find_game_window().is_some_and(|game| game == foreground())
}

/// Puts this window in front (the game, back from the overlay).
pub fn activate(window: Handle) {
    // SAFETY: a window handle; an invalid one just fails.
    let _ = unsafe { SetForegroundWindow(HWND(window as _)) };
}

/// The game window's client area, on screen.
pub fn game_client_rect() -> Option<Rect> {
    let hwnd = HWND(find_game_window()? as _);
    let mut rect = RECT::default();
    let mut origin = POINT::default();
    // SAFETY: valid window handle and out-pointers.
    unsafe {
        GetClientRect(hwnd, &mut rect).ok()?;
        ClientToScreen(hwnd, &mut origin).ok().ok()?;
    }
    Some(Rect { left: origin.x, top: origin.y, width: rect.right - rect.left, height: rect.bottom - rect.top })
}

/// Outer rectangle of a window, on screen.
pub fn window_rect(hwnd: Handle) -> Bounds {
    let mut rect = RECT::default();
    // SAFETY: window handle and out-pointer; an invalid handle just leaves the rect empty.
    let _ = unsafe { GetWindowRect(HWND(hwnd as _), &mut rect) };
    rect.into()
}

/// The handle of one of this app's windows.
pub fn window_handle(window: &WebviewWindow) -> Option<Handle> {
    window.hwnd().ok().map(|h| h.0 as isize)
}

pub fn cursor_pos() -> (i32, i32) {
    let mut p = POINT::default();
    // SAFETY: valid out-pointer.
    let _ = unsafe { GetCursorPos(&mut p) };
    (p.x, p.y)
}

/// Bounds of the screen the point is on.
pub fn monitor_rect(x: i32, y: i32) -> Bounds {
    let mut info = MONITORINFO { cbSize: size_of::<MONITORINFO>() as u32, ..Default::default() };
    // SAFETY: plain Win32 calls; the struct size is set as required.
    unsafe {
        let monitor = MonitorFromPoint(POINT { x, y }, MONITOR_DEFAULTTONEAREST);
        let _ = GetMonitorInfoW(monitor, &mut info);
    }
    info.rcMonitor.into()
}

/// True while a key or mouse button (a virtual-key code, see vk.rs) is held down.
pub fn is_key_down(vk: u16) -> bool {
    // SAFETY: plain Win32 call.
    (unsafe { GetAsyncKeyState(vk as i32) } as u16 & 0x8000) != 0
}

/// A number that goes up whenever anything is copied: checking it doesn't read the clipboard.
pub fn clipboard_sequence() -> u32 {
    // SAFETY: plain Windows call, no arguments.
    unsafe { GetClipboardSequenceNumber() }
}

/// Sends these key events (virtual-key code, key up) in one go, in this order, with no other
/// input in between. Returns how many were sent.
pub fn send_keys(keys: &[(u16, bool)]) -> usize {
    let inputs: Vec<INPUT> = keys.iter().map(|&(vk, up)| key(VIRTUAL_KEY(vk), up)).collect();
    // SAFETY: fully initialised keyboard events.
    unsafe { SendInput(&inputs, std::mem::size_of::<INPUT>() as i32) as usize }
}

fn key(vk: VIRTUAL_KEY, up: bool) -> INPUT {
    INPUT {
        r#type: INPUT_KEYBOARD,
        Anonymous: INPUT_0 {
            ki: KEYBDINPUT {
                wVk: vk,
                wScan: 0,
                dwFlags: if up { KEYEVENTF_KEYUP } else { KEYBD_EVENT_FLAGS(0) },
                time: 0,
                dwExtraInfo: 0,
            },
        },
    }
}

fn hwnd(window: &WebviewWindow) -> Result<HWND, String> {
    window_handle(window).map(|h| HWND(h as _)).ok_or_else(|| "no window handle".to_string())
}

/// Shows an overlay window over the game without activating it. WS_EX_NOACTIVATE also keeps
/// clicks on it from activating it: the game stays in front, so its "mute in background"
/// option doesn't cut the sound.
pub fn show_no_activate(window: &WebviewWindow) -> Result<(), String> {
    let hwnd = hwnd(window)?;
    // SAFETY: valid window handle; show and raise without activating (the game keeps focus).
    unsafe {
        let style = GetWindowLongPtrW(hwnd, GWL_EXSTYLE);
        if style & WS_EX_NOACTIVATE.0 as isize == 0 {
            SetWindowLongPtrW(hwnd, GWL_EXSTYLE, style | WS_EX_NOACTIVATE.0 as isize);
        }
        let _ = ShowWindow(hwnd, SW_SHOWNOACTIVATE);
        let _ = SetWindowPos(hwnd, Some(HWND_TOPMOST), 0, 0, 0, 0, SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE);
    }
    Ok(())
}

/// Like `show_no_activate`, and the mouse goes through it: the game keeps every click.
pub fn show_click_through(window: &WebviewWindow) -> Result<(), String> {
    let hwnd = hwnd(window)?;
    // SAFETY: a live window handle of this app. Click-through (transparent to the mouse) and
    // never activated: the game keeps the focus and every click.
    unsafe {
        let style = GetWindowLongPtrW(hwnd, GWL_EXSTYLE);
        let wanted = (WS_EX_NOACTIVATE.0 | WS_EX_TRANSPARENT.0 | WS_EX_LAYERED.0) as isize;
        if style & wanted != wanted {
            SetWindowLongPtrW(hwnd, GWL_EXSTYLE, style | wanted);
        }
        let _ = ShowWindow(hwnd, SW_SHOWNOACTIVATE);
        let _ = SetWindowPos(hwnd, Some(HWND_TOPMOST), 0, 0, 0, 0, SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE);
    }
    Ok(())
}

/// Shows again a window hidden by `hide_window`, without taking the focus.
pub fn show_again(window: &WebviewWindow) {
    if let Ok(hwnd) = hwnd(window) {
        // SAFETY: a live window handle of this app.
        let _ = unsafe { ShowWindow(hwnd, SW_SHOWNOACTIVATE) };
    }
}

/// Hides a window shown by `show_no_activate`. Shown with ShowWindow (to avoid stealing focus),
/// so Tauri doesn't know it is visible and its hide() would be a no-op: hidden the same way.
pub fn hide_window(window: &WebviewWindow) {
    if let Ok(hwnd) = hwnd(window) {
        // SAFETY: a live window handle of this app.
        let _ = unsafe { ShowWindow(hwnd, SW_HIDE) };
    }
}

pub fn is_window_visible(window: &WebviewWindow) -> bool {
    // SAFETY: a live window handle of this app.
    hwnd(window).is_ok_and(|hwnd| unsafe { IsWindowVisible(hwnd) }.as_bool())
}

/// A box to type in got the focus in the overlay (on: true): the overlay takes the keyboard.
/// Off: the game gets the keyboard back and the overlay goes back to never taking it.
pub fn set_keyboard(window: &WebviewWindow, on: bool) -> Result<(), String> {
    let hwnd = hwnd(window)?;
    // SAFETY: a live window handle of this app, and the game's (or none).
    unsafe {
        let style = GetWindowLongPtrW(hwnd, GWL_EXSTYLE);
        if on {
            SetWindowLongPtrW(hwnd, GWL_EXSTYLE, style & !(WS_EX_NOACTIVATE.0 as isize));
            // The user just clicked the overlay: Windows lets it come to the front.
            let _ = SetForegroundWindow(hwnd);
        } else {
            SetWindowLongPtrW(hwnd, GWL_EXSTYLE, style | WS_EX_NOACTIVATE.0 as isize);
            if let Some(game) = find_game_window() {
                let _ = SetForegroundWindow(HWND(game as _));
            }
        }
    }
    Ok(())
}
