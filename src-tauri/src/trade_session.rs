//! The user's trade-site login (POESESSID), for "Travel to Hideout" from the overlay's price
//! check, as the trade site's own button does. Opt-in: the user pastes it in Options → Price check.
//!
//! - Stored in its own file, never in settings.json, never sent to the frontend (only "set or
//!   not"), never written to the logs or the diagnostic info. On Windows it is encrypted with
//!   DPAPI (this Windows user only); on Linux the file can only be read by this Linux user.
//! - Sent only to www.pathofexile.com.

use std::path::PathBuf;
use std::sync::Mutex;

use tauri::{AppHandle, Manager};
#[cfg(windows)]
use windows::Win32::Foundation::{HLOCAL, LocalFree};
#[cfg(windows)]
use windows::Win32::Security::Cryptography::{CRYPT_INTEGER_BLOB, CRYPTPROTECT_UI_FORBIDDEN, CryptProtectData, CryptUnprotectData};

/// Loaded once, kept in memory while the app runs.
static SESSION: Mutex<Option<Option<String>>> = Mutex::new(None);

fn path(app: &AppHandle) -> Option<PathBuf> {
    app.path().app_config_dir().ok().map(|dir| dir.join("trade-login.bin"))
}

#[cfg(windows)]
fn protect(data: &[u8], encrypt: bool) -> Option<Vec<u8>> {
    let input = CRYPT_INTEGER_BLOB { cbData: data.len() as u32, pbData: data.as_ptr() as *mut u8 };
    let mut output = CRYPT_INTEGER_BLOB::default();
    // SAFETY: valid input blob; the output is allocated by Windows and freed below.
    unsafe {
        let ok = if encrypt {
            CryptProtectData(&input, None, None, None, None, CRYPTPROTECT_UI_FORBIDDEN, &mut output)
        } else {
            CryptUnprotectData(&input, None, None, None, None, CRYPTPROTECT_UI_FORBIDDEN, &mut output)
        };
        ok.ok()?;
        let bytes = std::slice::from_raw_parts(output.pbData, output.cbData as usize).to_vec();
        let _ = LocalFree(Some(HLOCAL(output.pbData as _)));
        Some(bytes)
    }
}

/// Linux: no DPAPI. The file is kept as is, readable by this user only (see `write_private`).
/// The desktop's keyring (Secret Service) would be the next step, when one is running.
#[cfg(target_os = "linux")]
fn protect(data: &[u8], _encrypt: bool) -> Option<Vec<u8>> {
    Some(data.to_vec())
}

#[cfg(windows)]
pub(crate) fn write_private(file: &std::path::Path, data: &[u8]) -> std::io::Result<()> {
    std::fs::write(file, data)
}

/// Written with permissions 600: only this Linux user (and root) can read it.
#[cfg(target_os = "linux")]
pub(crate) fn write_private(file: &std::path::Path, data: &[u8]) -> std::io::Result<()> {
    use std::io::Write;
    use std::os::unix::fs::{OpenOptionsExt, PermissionsExt};
    let mut out = std::fs::OpenOptions::new().write(true).create(true).truncate(true).mode(0o600).open(file)?;
    // An older file keeps its permissions when opened: set them again.
    out.set_permissions(std::fs::Permissions::from_mode(0o600))?;
    out.write_all(data)
}

/// The POESESSID, if the user gave one.
pub fn get(app: &AppHandle) -> Option<String> {
    let mut session = SESSION.lock().unwrap_or_else(|e| e.into_inner());
    session
        .get_or_insert_with(|| {
            let bytes = std::fs::read(path(app)?).ok()?;
            String::from_utf8(protect(&bytes, false)?).ok()
        })
        .clone()
}

pub(crate) fn store(app: &AppHandle, value: Option<String>) -> Result<(), String> {
    let file = path(app).ok_or("no settings folder")?;
    match &value {
        Some(id) => {
            let encrypted = protect(id.as_bytes(), true).ok_or("Windows could not encrypt it")?;
            if let Some(dir) = file.parent() {
                std::fs::create_dir_all(dir).map_err(|e| e.to_string())?;
            }
            write_private(&file, &encrypted).map_err(|e| e.to_string())?;
        }
        None => match std::fs::remove_file(&file) {
            Ok(()) => {}
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => {}
            // Still there: it would come back at the next start. Said, not hidden.
            Err(e) => return Err(format!("The login couldn't be removed from this PC ({e}).")),
        },
    }
    *SESSION.lock().unwrap_or_else(|e| e.into_inner()) = Some(value);
    Ok(())
}

/// Whether a login is saved (the value itself never leaves the backend).
#[tauri::command]
pub fn trade_login_status(app: AppHandle) -> bool {
    get(&app).is_some()
}

/// Saves the POESESSID the user pasted; returns their account name when the site gives it.
#[tauri::command]
pub async fn trade_login_set(app: AppHandle, id: String) -> Result<Option<String>, String> {
    let id = id.trim().trim_start_matches("POESESSID=").to_string();
    if id.len() < 16 || !id.chars().all(|c| c.is_ascii_hexdigit()) {
        return Err("This doesn't look like a POESESSID (32 letters and digits).".into());
    }
    store(&app, Some(id))?;
    crate::debug::line("[trade] login saved (value not logged)");
    Ok(crate::trade::account_name(&app).await)
}

#[tauri::command]
pub fn trade_login_clear(app: AppHandle) -> Result<(), String> {
    crate::debug::line("[trade] login removed");
    store(&app, None)
}

#[cfg(all(test, windows))]
mod tests {
    use super::protect;

    #[test]
    fn encrypts_for_this_windows_user_only() {
        let secret = b"0123456789abcdef0123456789abcdef";
        let encrypted = protect(secret, true).expect("encrypt");
        assert!(!encrypted.windows(secret.len()).any(|w| w == secret));
        assert_eq!(protect(&encrypted, false).expect("decrypt"), secret);
    }
}
