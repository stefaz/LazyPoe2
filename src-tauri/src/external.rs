//! Opens a web page or a file with the user's default app (browser, text editor).
//!
//! Windows: Tauri's opener plugin. Linux: `xdg-open` (then `gio open`, `kde-open`) run with the
//! desktop's own environment. Run as it is, the launcher would inherit LazyPoe2's: in the
//! AppImage, paths to its bundled libraries (LD_LIBRARY_PATH, PYTHONHOME, QT_PLUGIN_PATH…), with
//! which the system's own tools (KDE's kde-open, a browser) fail to start; and everywhere,
//! GDK_BACKEND, which LazyPoe2 sets to X11 for its own windows only (see x11.rs).

use tauri::AppHandle;

/// Opens a web page from the interface (the trade site, poe.ninja, GitHub…): only http(s).
#[tauri::command]
pub fn open_url(app: AppHandle, url: String) -> Result<(), String> {
    if !(url.starts_with("https://") || url.starts_with("http://")) {
        return Err("Only web pages can be opened.".into());
    }
    open(&app, &url)
}

/// Opens a web page or a file with the default app.
#[cfg(windows)]
pub fn open(app: &AppHandle, target: &str) -> Result<(), String> {
    use tauri_plugin_opener::OpenerExt;
    let opened = if target.starts_with("https://") || target.starts_with("http://") {
        app.opener().open_url(target, None::<&str>)
    } else {
        app.opener().open_path(target, None::<&str>)
    };
    opened.map_err(|e| e.to_string())
}

/// Opens a web page or a file with the default app. The launcher is waited for on another
/// thread: it may only return once the app closes, and a failure is logged, then the next
/// launcher is tried.
#[cfg(target_os = "linux")]
pub fn open(_app: &AppHandle, target: &str) -> Result<(), String> {
    const LAUNCHERS: &[&[&str]] = &[&["xdg-open"], &["gio", "open"], &["kde-open"]];
    let target = target.to_string();
    std::thread::spawn(move || {
        for launcher in LAUNCHERS {
            let mut command = host_command(launcher[0]);
            command.args(&launcher[1..]).arg(&target);
            match command.status() {
                Ok(status) if status.success() => return,
                Ok(status) => crate::log::line(format!("Opening a link or file: {} failed ({status}).", launcher.join(" "))),
                // Not installed: the next one.
                Err(e) if e.kind() == std::io::ErrorKind::NotFound => {}
                Err(e) => crate::log::line(format!("Opening a link or file: {} failed ({e}).", launcher.join(" "))),
            }
        }
        crate::log::line("Opening a link or file: no launcher worked (is xdg-utils installed?).");
    });
    Ok(())
}

/// A command run with the desktop's environment rather than LazyPoe2's (a launcher, Tesseract):
/// the system's programs fail with the AppImage's libraries.
#[cfg(target_os = "linux")]
pub(crate) fn host_command(program: &str) -> std::process::Command {
    use std::process::{Command, Stdio};
    let mut command = Command::new(program);
    command.stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::null());
    match crate::win::original_gdk_backend() {
        Some(value) => command.env("GDK_BACKEND", value),
        None => command.env_remove("GDK_BACKEND"),
    };
    command.env_remove(crate::win::DESKTOP_GDK_BACKEND);
    // LazyPoe2's own WebKit setting (NVIDIA), not the user's: not passed on.
    if std::env::var_os(crate::win::OWN_WEBKIT_SHM).is_some() {
        command.env_remove("WEBKIT_DMABUF_RENDERER_FORCE_SHM").env_remove(crate::win::OWN_WEBKIT_SHM);
    }
    if let Some(appdir) = std::env::var_os("APPDIR").filter(|_| std::env::var_os("APPIMAGE").is_some()) {
        let appdir = appdir.to_string_lossy().into_owned();
        for (key, value) in std::env::vars_os() {
            let value = value.to_string_lossy();
            if !value.contains(&appdir) {
                continue;
            }
            // A list of paths: only the AppImage's go. A single one: the variable goes.
            let kept: Vec<&str> = value.split(':').filter(|p| !p.is_empty() && !p.contains(&appdir)).collect();
            if kept.is_empty() {
                command.env_remove(&key);
            } else {
                command.env(&key, kept.join(":"));
            }
        }
        // Set by the AppImage for LazyPoe2 alone (its GTK theme, its Python).
        for key in ["GTK_THEME", "PYTHONDONTWRITEBYTECODE", "APPDIR", "APPIMAGE", "ARGV0", "OWD"] {
            command.env_remove(key);
        }
    }
    command
}

#[cfg(all(test, target_os = "linux"))]
mod tests {
    use std::collections::HashMap;
    use std::ffi::OsStr;

    /// As the AppImage starts LazyPoe2: its paths first, the desktop's after them.
    #[test]
    fn launchers_get_the_desktop_environment() {
        // SAFETY: this test alone changes these variables, none of which another test reads.
        unsafe {
            std::env::set_var("APPDIR", "/tmp/.mount_LazyPoX");
            std::env::set_var("APPIMAGE", "/home/me/LazyPoe2.AppImage");
            std::env::set_var("LD_LIBRARY_PATH", "/tmp/.mount_LazyPoX/usr/lib/:/tmp/.mount_LazyPoX/lib64/:/opt/host/lib");
            std::env::set_var("PYTHONHOME", "/tmp/.mount_LazyPoX/usr/");
            std::env::set_var("GTK_THEME", "Adwaita:dark");
            std::env::set_var("GDK_BACKEND", "x11");
        }
        let command = super::host_command("xdg-open");
        let envs: HashMap<&OsStr, Option<&OsStr>> = command.get_envs().collect();
        let value = |key: &str| envs.get(OsStr::new(key)).copied();
        assert_eq!(value("LD_LIBRARY_PATH"), Some(Some(OsStr::new("/opt/host/lib"))));
        for removed in ["PYTHONHOME", "GTK_THEME", "APPDIR", "APPIMAGE"] {
            assert_eq!(value(removed), Some(None), "{removed}");
        }
        // LazyPoe2's own x11 isn't passed on (the desktop set none here).
        assert_eq!(value("GDK_BACKEND"), Some(None));
        // PATH keeps the desktop's own folders.
        let path = value("PATH").flatten().map(|p| p.to_string_lossy().into_owned());
        assert!(path.is_none_or(|p| !p.contains(".mount_LazyPoX")));
    }
}
