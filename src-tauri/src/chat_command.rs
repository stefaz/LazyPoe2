//! Chat commands (Options → Chat commands): one key types a chat command (/hideout) in the game
//! and sends it, like Exiled Exchange does.
//!
//! NOT compliant with GGG's rule "one key press = one action in the game": it presses Enter,
//! pastes the command and presses Enter again. Off by default; the user turns it on, after a
//! warning, at their own risk. The rest of LazyPoe2 keeps to the rule.

use std::thread::sleep;
use std::time::Duration;

use crate::vk;
use crate::win::{is_key_down, send_keys};

/// Time for the game to read the pasted text before the clipboard gets the user's text back.
const PASTE_DELAY: Duration = Duration::from_millis(150);

/// Types `command` in the game's chat and sends it. The user's clipboard text is restored afterwards.
pub fn send(command: &str) -> Result<(), String> {
    // Not during an item copy, nor twice at once: the second would keep the command as the
    // "previous" text and give it back instead of the user's.
    let _turn = crate::clipboard_turn().ok_or("the clipboard is in use (an item copy or a chat command)")?;
    let mut clipboard = arboard::Clipboard::new().map_err(|e| e.to_string())?;
    let previous = clipboard.get_text().ok();
    clipboard.set_text(command.to_string()).map_err(|e| e.to_string())?;

    let mut keys = Vec::new();
    // Modifiers still held from the user's shortcut would change the keys (Alt + Enter: full screen).
    for modifier in [vk::CONTROL, vk::MENU, vk::SHIFT] {
        if is_key_down(modifier) {
            keys.push((modifier, true));
        }
    }
    keys.extend([
        (vk::RETURN, false),
        (vk::RETURN, true),
        (vk::CONTROL, false),
        (vk::V, false),
        (vk::V, true),
        (vk::CONTROL, true),
        (vk::RETURN, false),
        (vk::RETURN, true),
    ]);
    // All at once, like Exiled Exchange: the game reads them in the same frame or so, and the
    // chat opens and closes before it is drawn. One SendInput call keeps them in order, with no
    // other input in between.
    let sent = send_keys(&keys);

    // Given back even when not every key went: the game may have pasted it all the same.
    sleep(PASTE_DELAY);
    // Unless the user copied something else meanwhile.
    if let Some(previous) = previous
        && clipboard.get_text().ok().as_deref() == Some(command)
    {
        let _ = clipboard.set_text(previous);
    }
    // Linux (X11): the clipboard's text is served by whoever set it, as long as it lives.
    // Dropped here, the user's text given back would be gone without a clipboard manager.
    #[cfg(target_os = "linux")]
    {
        static KEEP: std::sync::Mutex<Option<arboard::Clipboard>> = std::sync::Mutex::new(None);
        *KEEP.lock().unwrap_or_else(|e| e.into_inner()) = Some(clipboard);
    }
    if sent != keys.len() {
        return Err(format!("{sent} of {} key events sent", keys.len()));
    }
    Ok(())
}
