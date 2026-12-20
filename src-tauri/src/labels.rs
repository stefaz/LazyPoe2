//! Price labels drawn over the game, beside the lines a screen read found (the Runeshape
//! tome's runes…): a transparent window the mouse goes through, kept until those lines leave
//! the screen. Nothing is sent to the game.

use serde::{Deserialize, Serialize};
use std::sync::Mutex;
use std::sync::atomic::{AtomicU64, Ordering};
use tauri::{AppHandle, Emitter, Manager, PhysicalPosition, PhysicalSize};

/// One screen read's labels: a newer read, or their closing, ends it (late results are dropped).
static SESSION: AtomicU64 = AtomicU64::new(0);
pub fn begin_session() -> u64 { SESSION.fetch_add(1, Ordering::SeqCst) + 1 }
pub fn session_current(session: u64) -> bool { SESSION.load(Ordering::SeqCst) == session }

use crate::{ocr, stash, win};

pub const LABELS: &str = "labels";

/// One label: its text at the right of a line read, in screen pixels.
#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct Label {
    pub x: i32,
    pub y: i32,
    pub height: i32,
    pub text: String,
    /// Greyed: a reward without a price ("no price").
    #[serde(default)]
    pub muted: bool,
    /// The note of a list read again by itself: a green "OCR ON" dot shows it's running.
    #[serde(default)]
    pub live: bool,
    /// The most expensive line of the list: drawn in the chosen colour.
    #[serde(default)]
    pub best: bool,
    /// On a stash cell (x, y its top left, `width` × `height` its size): at its bottom.
    #[serde(default)]
    pub cell: bool,
    #[serde(default)]
    pub width: i32,
}

/// The screen area to read again, in screen pixels.
#[derive(Clone, Copy, Debug, Deserialize, Serialize)]
pub struct Area {
    pub x: i32,
    pub y: i32,
    pub width: i32,
    pub height: i32,
}

#[derive(Clone, Serialize)]
struct LabelsEvent {
    /// Positions relative to the labels window (the game's client area).
    labels: Vec<Label>,
    /// The lines' area, for the window to check they're still there; screen pixels.
    watch: Option<Area>,
    /// The names read, to find them again.
    names: Vec<String>,
}

/// Shows the labels over the game window, the mouse going through them.
#[tauri::command]
pub fn show_labels(app: AppHandle, labels: Vec<Label>, watch: Area, names: Vec<String>, session: u64) -> Result<(), String> {
    if !session_current(session) || !win::is_game_focused() { return Err("expired screen read".into()); }
    let window = app.get_webview_window(LABELS).ok_or("labels window missing")?;
    let game = win::game_client_rect().ok_or("no game window")?;
    window.set_size(PhysicalSize::new(game.width, game.height)).map_err(|e| e.to_string())?;
    window.set_position(PhysicalPosition::new(game.left, game.top)).map_err(|e| e.to_string())?;
    let relative = labels.into_iter().map(|l| Label { x: l.x - game.left, y: l.y - game.top, ..l }).collect();
    let _ = app.emit_to(LABELS, "labels", LabelsEvent { labels: relative, watch: Some(watch), names });
    // Click-through (transparent to the mouse) and never activated: the game keeps the focus
    // and every click.
    win::show_click_through(&window)?;
    let watcher = app.clone();
    // A stash tab's prices: kept while that tab is open, its look checked cell by cell (a
    // tooltip over the tab doesn't close them).
    if let Some(reference) = take_stash(session) {
        std::thread::spawn(move || {
            let mut missed = 0;
            while session_current(session) {
                std::thread::sleep(std::time::Duration::from_millis(250));
                if !session_current(session) { return; }
                let look = if !win::is_game_focused() {
                    stash::Look::Changed
                } else {
                    win::game_client_rect().map_or(stash::Look::Gone, |game| {
                        // The stash panel's side of the window only.
                        let width = ((game.height as f64 * 1000.0 / 1440.0) as i32).min(game.width);
                        ocr::capture(win::Rect { width, ..game }).map_or(stash::Look::Changed, |image| stash::look(&reference, &image))
                    })
                };
                // Closed: at once. Changed: twice in a row, not for a passing tooltip.
                missed = if look == stash::Look::Same { 0 } else { missed + 1 };
                if (look == stash::Look::Gone || missed >= 2) && session_current(session) { hide_labels(watcher); return; }
            }
        });
        crate::debug::line("[labels] shown (stash tab)");
        return Ok(());
    }
    let area = win::Rect { left: watch.x, top: watch.y, width: watch.width, height: watch.height };
    // Linux: the read's own picture of the area, the screen the labels belong to (our captures
    // never contain our windows), so a page changed before the labels came closes them too.
    // Otherwise the first look with the labels drawn: a label beside a short line lies inside
    // the area, and a look taken before them would count them as a change.
    let mut reference = if cfg!(target_os = "linux") { read_reference(session, area) } else { None };
    std::thread::spawn(move || {
        let mut changed = 0;
        while session_current(session) {
            std::thread::sleep(std::time::Duration::from_millis(250));
            if !session_current(session) { return; }
            let now = if win::is_game_focused() { ocr::capture(area).ok().map(|image| signature(&image)) } else { None };
            let unchanged = looks_the_same(&mut reference, now);
            changed = if unchanged { 0 } else { changed + 1 };
            if changed >= 2 && session_current(session) { hide_labels(watcher); return; }
        }
    });
    crate::debug::line("[labels] shown");
    Ok(())
}

#[tauri::command]
pub fn hide_labels(app: AppHandle) {
    begin_session();
    let _ = app.emit("ocr-cancelled", ());
    clear(&app);
}

/// A new screen read: the previous one's labels go now. Left on screen, the capture would hide
/// them and show them again, with nothing left to watch them (their session over): for good.
pub fn begin_read(app: &AppHandle) -> u64 {
    let session = begin_session();
    clear(app);
    session
}

/// The labels window hidden and emptied, and the last read's picture let go.
fn clear(app: &AppHandle) {
    *READ.lock().unwrap_or_else(|e| e.into_inner()) = None;
    *STASH.lock().unwrap_or_else(|e| e.into_inner()) = None;
    if let Some(window) = app.get_webview_window(LABELS) {
        win::hide_window(&window);
        let _ = app.emit_to(LABELS, "labels", LabelsEvent { labels: Vec::new(), watch: None, names: Vec::new() });
        crate::debug::line("[labels] hidden");
    }
}

/// The stash tab a screen read found, until its labels are shown.
static STASH: Mutex<Option<(u64, stash::Reference)>> = Mutex::new(None);

/// Kept for the labels of that read: they stay while the tab does.
pub fn remember_stash(session: u64, reference: stash::Reference) {
    if session_current(session) {
        *STASH.lock().unwrap_or_else(|e| e.into_inner()) = Some((session, reference));
    }
}

fn take_stash(session: u64) -> Option<stash::Reference> {
    let kept = STASH.lock().unwrap_or_else(|e| e.into_inner()).take()?;
    (kept.0 == session).then_some(kept.1)
}

/// The last screen read's picture: its session, the picture and its top left on screen.
static READ: Mutex<Option<(u64, ocr::Image, i32, i32)>> = Mutex::new(None);

/// Kept until its labels are shown (or another read starts): their reference look.
pub fn remember_read(session: u64, image: ocr::Image, left: i32, top: i32) {
    if session_current(session) {
        *READ.lock().unwrap_or_else(|e| e.into_inner()) = Some((session, image, left, top));
    }
}

/// The area's look in that session's read, when it was kept.
fn read_reference(session: u64, area: win::Rect) -> Option<Vec<u8>> {
    let read = READ.lock().unwrap_or_else(|e| e.into_inner()).take()?;
    let (kept, image, left, top) = read;
    (kept == session).then(|| signature(&crop(&image, left, top, area)))
}

/// This area of a picture whose top left is at (left, top) on screen; black outside it, as a
/// capture past the game window's edge.
fn crop(image: &ocr::Image, left: i32, top: i32, area: win::Rect) -> ocr::Image {
    let (width, height) = (area.width.max(0), area.height.max(0));
    let mut pixels = vec![0u8; (width * height * 4) as usize];
    for y in 0..height {
        let from_y = area.top - top + y;
        if from_y < 0 || from_y >= image.height {
            continue;
        }
        for x in 0..width {
            let from_x = area.left - left + x;
            if from_x < 0 || from_x >= image.width {
                continue;
            }
            let from = ((from_y * image.width + from_x) * 4) as usize;
            let to = ((y * width + x) * 4) as usize;
            pixels[to..to + 4].copy_from_slice(&image.pixels[from..from + 4]);
        }
    }
    ocr::Image { width, height, pixels }
}

#[derive(Serialize)]
pub struct RegionRead {
    /// The game is in front: when it isn't, nothing is read.
    focused: bool,
    lines: Vec<ocr::Line>,
}

/// Legacy tracking commands cannot capture the screen without a manual key press.
#[tauri::command]
pub async fn region_signature(area: Area) -> Result<Vec<u8>, String> {
    let _ = area;
    Ok(Vec::new())
}

#[tauri::command]
pub async fn read_region(area: Area) -> Result<RegionRead, String> {
    let _ = area;
    Ok(RegionRead { focused: false, lines: Vec::new() })
}

fn signature(image: &ocr::Image) -> Vec<u8> {
    let mut sums = vec![0u64; 24 * 24];
    let mut counts = vec![0u64; 24 * 24];
    let (w, h) = (image.width.max(1), image.height.max(1));
    for y in (0..h).step_by(2) {
        for x in (0..w).step_by(2) {
            let cell = (y * 24 / h * 24 + x * 24 / w) as usize;
            let i = ((y * w + x) * 4) as usize;
            sums[cell] += (image.pixels[i] as u64 * 29 + image.pixels[i+1] as u64 * 150 + image.pixels[i+2] as u64 * 77) >> 8;
            counts[cell] += 1;
        }
    }
    sums.iter().zip(counts).map(|(sum, count)| sum.checked_div(count).unwrap_or(0) as u8).collect()
}
/// The area still looks as when the labels were drawn: the first look (labels shown) is the
/// reference. No look (the game not in front, a failed capture) counts as a change.
fn looks_the_same(reference: &mut Option<Vec<u8>>, now: Option<Vec<u8>>) -> bool {
    match (reference.as_ref(), now) {
        (None, Some(now)) => { *reference = Some(now); true }
        (Some(reference), Some(now)) => signature_difference(reference, &now) < 8.0,
        (_, None) => false,
    }
}
fn signature_difference(a: &[u8], b: &[u8]) -> f64 {
    if a.is_empty() || a.len() != b.len() { return f64::INFINITY; }
    a.iter().zip(b).map(|(a,b)| (*a as f64 - *b as f64).abs()).sum::<f64>() / a.len() as f64
}
#[cfg(test)]
mod lifecycle_tests {
    use super::*;
    #[test]
    fn visual_change_and_invalid_samples_are_conservative() {
        assert_eq!(signature_difference(&[10,20], &[10,20]), 0.0);
        assert!(signature_difference(&[10,20], &[30,40]) >= 8.0);
        assert!(signature_difference(&[], &[]).is_infinite());
    }
    #[test]
    fn the_reference_is_the_look_with_the_labels_drawn() {
        let mut reference = None;
        // The first look (labels drawn over part of the list) is the reference, not a change.
        assert!(looks_the_same(&mut reference, Some(vec![90, 90])));
        assert!(looks_the_same(&mut reference, Some(vec![92, 88])));
        assert!(!looks_the_same(&mut reference, Some(vec![10, 10])));
        assert!(!looks_the_same(&mut reference, None));
        assert_eq!(reference, Some(vec![90, 90]));
    }
    #[test]
    fn crops_an_area_of_the_read_by_screen_position() {
        // A 3 × 2 picture whose top left is at (100, 50); each pixel's blue is its index.
        let pixels = (0..6u8).flat_map(|i| [i, 0, 0, 255]).collect();
        let image = ocr::Image { width: 3, height: 2, pixels };
        let area = win::Rect { left: 101, top: 50, width: 3, height: 2 };
        let blue: Vec<u8> = crop(&image, 100, 50, area).pixels.chunks(4).map(|p| p[0]).collect();
        // Columns 1 and 2, then black past the picture's right edge.
        assert_eq!(blue, vec![1, 2, 0, 4, 5, 0]);
    }
    #[test]
    fn a_closed_session_cannot_publish_late_results() {
        let old = begin_session();
        begin_session();
        assert!(!session_current(old));
    }
}
