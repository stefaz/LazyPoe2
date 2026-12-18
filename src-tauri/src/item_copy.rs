//! Copies the hovered item's text from Path of Exile 2.
//!
//! GGG compliance: one user key press triggers exactly one in-game action,
//! the game's own item copy (Ctrl+C, advanced text included), and the clipboard is read once:
//! "Reading from the screen or clipboard may only be performed once per manual key press."
//! We never read game memory or network traffic; the only data source is the clipboard.
//!
//! The copy is detected with the clipboard's sequence number (Windows'; on Linux, counted from
//! X11's clipboard owner changes), which goes up whenever anything is copied: checking it
//! doesn't read the clipboard. Only once it changed is the
//! text read, a single time. Nothing is saved, cleared or put back: after a check the item's
//! text stays on the clipboard, as after the game's own Ctrl + C.

use std::thread::sleep;
use std::time::{Duration, Instant};

use crate::vk;
use crate::win::{clipboard_sequence, is_key_down, send_keys};

const COPY_TIMEOUT: Duration = Duration::from_millis(1000);
/// How often the sequence number (not the clipboard) is checked.
const SEQUENCE_POLL: Duration = Duration::from_millis(10);
/// Once the number moved, how long it must hold still (the game done writing) before the one read.
const SETTLE: Duration = Duration::from_millis(60);

/// Sends Ctrl+C to the game and returns the copied item text (one clipboard read).
/// For the problem recording: the keys held now (as the system sees them) and the clipboard.
fn key_state(shortcut_keys: &[u16]) -> String {
    let mut held: Vec<String> = [(vk::CONTROL, "Ctrl"), (vk::MENU, "Alt"), (vk::SHIFT, "Shift")]
        .iter()
        .filter(|(key, _)| is_key_down(*key))
        .map(|(_, name)| name.to_string())
        .collect();
    held.extend(shortcut_keys.iter().filter(|&&key| is_key_down(key)).map(|key| format!("vk 0x{key:02x}")));
    let held = if held.is_empty() { "none".to_string() } else { held.join(", ") };
    #[cfg(target_os = "linux")]
    let owner = format!(", clipboard owner 0x{:x}", crate::win::clipboard_owner());
    #[cfg(not(target_os = "linux"))]
    let owner = String::new();
    format!("keys held: {held}; clipboard change {}{owner}", clipboard_sequence())
}

pub fn copy_hovered_item(shortcut_keys: &[u16]) -> Result<String, String> {
    let before = clipboard_sequence();
    if crate::debug::on() {
        crate::debug::line(format!("[copy] before the copy: {}", key_state(shortcut_keys)));
    }

    crate::hotkeys::forget_released_keys();
    release_held(shortcut_keys);
    #[cfg(target_os = "linux")]
    wait_for_keyboard_release(shortcut_keys);
    send_copy();

    let started = Instant::now();
    let mut seen = clipboard_sequence();
    while seen == before {
        if started.elapsed() > COPY_TIMEOUT {
            if crate::debug::on() {
                crate::debug::line(format!("[copy] no clipboard change in {} ms; now {}", COPY_TIMEOUT.as_millis(), key_state(shortcut_keys)));
            }
            crate::log::line(format!("Mod check: the game copied nothing in {} ms.", COPY_TIMEOUT.as_millis()));
            return Err("No item text on the clipboard (is the cursor over an item?)".to_string());
        }
        sleep(SEQUENCE_POLL);
        seen = clipboard_sequence();
    }
    crate::debug::line(format!("[copy] clipboard changed after {} ms", started.elapsed().as_millis()));
    // The game may write in several steps (a long unique): wait until the number holds still.
    let mut still = Instant::now();
    while still.elapsed() < SETTLE && started.elapsed() < COPY_TIMEOUT * 2 {
        sleep(SEQUENCE_POLL);
        let now = clipboard_sequence();
        if now != seen {
            seen = now;
            still = Instant::now();
        }
    }

    // The one read of this key press.
    let text = arboard::Clipboard::new().and_then(|mut c| c.get_text()).map_err(|e| format!("The clipboard couldn't be read ({e})"))?;
    if text.starts_with("Item Class:") || text.starts_with("Classe d") {
        crate::log::line(format!("Mod check: copied in {} ms ({} lines).", started.elapsed().as_millis(), text.lines().count()));
        Ok(text)
    } else {
        // Only its size in the log: it may be anything the user had copied.
        Err(format!("The game copied something that isn't an item's text ({} characters)", text.chars().count()))
    }
}

/// Linux: how long the copy waits for the shortcut's key to be let go on the keyboard.
#[cfg(target_os = "linux")]
const RELEASE_WAIT: Duration = Duration::from_millis(300);

/// Linux: the shortcut's own key (the V of Alt + V), let go on the keyboard while the copy's C is
/// down, makes the game ignore the copy (Proton under XWayland: seen in every failed copy of a
/// recording). The copy waits for that release, a moment at most; Alt, Ctrl and Shift may stay
/// held (Alt is the keep-open key). Seen from the raw key events (x11.rs), when they're watched.
#[cfg(target_os = "linux")]
fn wait_for_keyboard_release(keys: &[u16]) {
    let held = || keys.iter().any(|&key| crate::hotkeys::held_through_copy(key));
    if !held() {
        return;
    }
    let started = Instant::now();
    while held() && started.elapsed() < RELEASE_WAIT {
        sleep(Duration::from_millis(5));
    }
    crate::debug::line(if held() {
        format!("[copy] the shortcut's key is still held after {} ms: copying anyway", RELEASE_WAIT.as_millis())
    } else {
        format!("[copy] waited {} ms for the shortcut's key to be let go", started.elapsed().as_millis())
    });
}

/// Time between the injected key events. Sent all at once, the game (which reads the keyboard
/// once per frame) can miss the Alt release: it then believes Alt is still held and leaves the
/// item's detailed tooltip open and stuck. Same keys, same single copy, just spaced out.
pub(crate) const KEY_GAP: Duration = Duration::from_millis(25);

/// Releases the shortcut's own key if the user still holds it (key-up only, nothing pressed):
/// otherwise its key repeats reach the game once Alt joins the held keys (D moves the character).
fn release_held(keys: &[u16]) {
    for &key in keys {
        if is_key_down(key) {
            crate::hotkeys::released_by_copy(key);
            crate::hotkeys::swallow_repeats(key);
            send_keys(&[(key, true)]);
        }
    }
}

/// Presses Ctrl+C once, as Exiled Exchange 2 does: the game now puts the advanced text (modifier
/// headers, tiers, ranges) in its plain copy, and it answers Ctrl+C on items where it ignores
/// Ctrl+Alt+C (a Vaal unique such as Zerphi's Genesis). Alt and Shift still held from the user's
/// shortcut (Alt + V) are released first, else the game would get Ctrl+Alt+C again; a held Ctrl is
/// reused and left down.
fn send_copy() {
    let ctrl_held = is_key_down(vk::CONTROL);

    let mut keys = Vec::new();
    for modifier in [vk::SHIFT, vk::MENU] {
        if is_key_down(modifier) {
            crate::hotkeys::released_by_copy(modifier);
            keys.push((modifier, true));
        }
    }
    if !ctrl_held {
        keys.push((vk::CONTROL, false));
    }
    keys.push((vk::C, false));
    keys.push((vk::C, true));
    if !ctrl_held {
        keys.push((vk::CONTROL, true));
    }

    for (i, key) in keys.iter().enumerate() {
        if i > 0 {
            sleep(KEY_GAP);
        }
        send_keys(std::slice::from_ref(key));
    }
}
