//! Opens a web page or a file with the user's default app (browser, text editor).
//!
//! Windows: Tauri's opener plugin. Linux: `xdg-open` (then `gio open`, `kde-open`) run with the
//! desktop's own environment. Run as it is, the launcher would inherit LazyPoe2's: in the
//! AppImage, paths to its bundled libraries (LD_LIBRARY_PATH, PYTHONHOME, QT_PLUGIN_PATH…), with
//! which the system's own tools (KDE's kde-open, a browser) fail to start; and everywhere,
//! GDK_BACKEND, which LazyPoe2 sets to X11 for its own windows only (see x11.rs).

use tauri::AppHandle;

/// The pages each window may open (as the opener plugin's lists in capabilities/ would): the
/// trade site, poe.ninja and the donation page from the overlay; GitHub and Discord too from the
/// main window. Each is a whole site (ending with "/"), or one exact page.
const OVERLAY_PAGES: &[&str] = &["https://paypal.me/", "https://www.pathofexile.com/", "https://poe.ninja/"];
const MAIN_PAGES: &[&str] = &[
    "https://github.com/andyanthoine/LazyPoe2",
    "https://github.com/andyanthoine/LazyPoe2/",
    "https://discord.gg/",
    "https://paypal.me/",
    "https://www.pathofexile.com/",
    "https://poe.ninja/",
];

/// The pages a window may open: none from the labels.
fn pages_for(window: &str) -> &'static [&'static str] {
    match window {
        "main" => MAIN_PAGES,
        w if w == "overlay" || w.starts_with("overlay-") => OVERLAY_PAGES,
        _ => &[],
    }
}

/// Whether this page is one of these: a site's pages, or the exact page. Nothing that could be
/// read as another address or as an option of the launcher (spaces, backslashes, controls).
fn allowed(url: &str, pages: &[&str]) -> bool {
    if url.chars().any(|c| c.is_whitespace() || c.is_control() || c == '\\') {
        return false;
    }
    pages.iter().any(|page| if page.ends_with('/') { url.starts_with(page) } else { url == *page })
}

/// Opens a web page from the interface (the trade site, poe.ninja, GitHub…): only the pages its
/// window may open (see `pages_for`).
#[tauri::command]
pub fn open_url(app: AppHandle, window: tauri::Window, url: String) -> Result<(), String> {
    if !allowed(&url, pages_for(window.label())) {
        crate::log::line(format!("A page the {} window may not open was refused.", window.label()));
        return Err("This page can't be opened from here.".into());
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

#[cfg(test)]
mod page_tests {
    use super::*;

    #[test]
    fn only_the_listed_pages_open() {
        let main = pages_for("main");
        let overlay = pages_for("overlay-2");
        assert!(allowed("https://www.pathofexile.com/trade2/search/poe2/Standard?q=%7B%7D", overlay));
        assert!(allowed("https://poe.ninja/poe2/economy", overlay));
        assert!(allowed("https://github.com/andyanthoine/LazyPoe2", main));
        assert!(allowed("https://github.com/andyanthoine/LazyPoe2/issues/new?template=bug_report.yml", main));
        assert!(!allowed("https://github.com/andyanthoine/LazyPoe2", overlay));
        assert!(!allowed("https://github.com/andyanthoine/LazyPoe2-fake/releases", main));
        assert!(!allowed("https://poe.ninja.example.com/", overlay));
        assert!(!allowed("http://poe.ninja/poe2", overlay));
        assert!(!allowed("file:///etc/passwd", main));
        assert!(!allowed("https://poe.ninja/ --help", overlay));
        assert!(!allowed("https://poe.ninja/a\\b", overlay));
        assert!(pages_for("labels").is_empty());
    }
}
