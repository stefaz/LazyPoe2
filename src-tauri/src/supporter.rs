//! Donor codes: a code is the HMAC-SHA256 of the donor's name or e-mail, made with a secret key
//! (supporter.key, never published). The author's private tool computes the same code.
//! A valid code hides the donate button.

use base64::Engine;
use hmac::{Hmac, KeyInit, Mac};
use sha2::Sha256;
use tauri::AppHandle;

use crate::settings::{self, Settings, SupporterCode};

const KEY: &str = env!("LAZYPOE2_SUPPORTER_KEY");
/// Base32 Crockford (no I, L, O, U).
const ALPHABET: &[u8] = b"0123456789ABCDEFGHJKMNPQRSTVWXYZ";

/// Lower case, extra spaces removed.
fn normalize(name: &str) -> String {
    name.split_whitespace().collect::<Vec<_>>().join(" ").to_lowercase()
}

/// 16 characters (80 bits of the HMAC), without dashes.
fn make_code(name: &str) -> Option<String> {
    let key = base64::engine::general_purpose::STANDARD.decode(KEY).ok()?;
    let mut mac = Hmac::<Sha256>::new_from_slice(&key).ok()?;
    mac.update(format!("LazyPoe2-supporter-v1:{}", normalize(name)).as_bytes());
    let bytes = mac.finalize().into_bytes();
    let (mut buffer, mut bits, mut code) = (0u32, 0, String::new());
    for &b in &bytes[..10] {
        buffer = (buffer << 8) | b as u32;
        bits += 8;
        while bits >= 5 {
            code.push(ALPHABET[((buffer >> (bits - 5)) & 31) as usize] as char);
            bits -= 5;
        }
    }
    Some(code)
}

/// Typed code: upper case, no dashes or spaces, O->0, I/L->1.
fn clean(code: &str) -> String {
    code.chars()
        .filter(char::is_ascii_alphanumeric)
        .map(|c| match c.to_ascii_uppercase() {
            'O' => '0',
            'I' | 'L' => '1',
            c => c,
        })
        .collect()
}

fn is_valid(name: &str, code: &str) -> bool {
    if name.trim().is_empty() || code.trim().is_empty() {
        return false;
    }
    let (Some(expected), given) = (make_code(name), clean(code)) else { return false };
    // Constant-time comparison.
    expected.len() == given.len() && expected.bytes().zip(given.bytes()).fold(0, |acc, (a, b)| acc | (a ^ b)) == 0
}

/// Checked again on each call, so editing the settings file by hand doesn't unlock anything.
pub fn is_supporter(settings: &Settings) -> bool {
    settings.supporter.as_ref().is_some_and(|s| is_valid(&s.name, &s.code))
}

#[tauri::command]
pub fn supporter_status(app: AppHandle) -> bool {
    is_supporter(&settings::current(&app))
}

/// Saves the code when it matches the name; returns whether it did.
#[tauri::command]
pub fn unlock_supporter(app: AppHandle, name: String, code: String) -> Result<bool, String> {
    if !is_valid(&name, &code) {
        crate::log::line("Donor code refused.");
        return Ok(false);
    }
    settings::update(&app, |s| {
        s.supporter = Some(SupporterCode { name: normalize(&name), code: clean(&code) });
        Ok(())
    })?;
    crate::log::line("Donor code accepted: donate button removed.");
    Ok(true)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn codes_ignore_case_spaces_and_dashes() {
        let code = make_code("Some Donor").unwrap();
        assert_eq!(code.len(), 16);
        let typed = format!("{}-{}-{}-{}", &code[..4], &code[4..8], &code[8..12], &code[12..]).to_lowercase();
        assert!(is_valid("  some   DONOR ", &typed));
        assert!(!is_valid("someone else", &typed));
    }
}
