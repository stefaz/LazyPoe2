//! Screen reading: one capture of the game window, read with an OCR engine: the one built into
//! Windows (Windows.Media.Ocr: offline, nothing to install), Tesseract on Linux. Only on the
//! user's key press; nothing is sent to the game.

use serde::Serialize;

#[cfg(windows)]
#[path = "ocr_windows.rs"]
mod engine;
#[cfg(target_os = "linux")]
#[path = "ocr_linux.rs"]
mod engine;

pub use engine::{capture, read};

/// One line of text read, its box in screen pixels.
#[derive(Clone, Debug, Serialize)]
pub struct Line {
    pub text: String,
    pub x: i32,
    pub y: i32,
    pub width: i32,
    pub height: i32,
}

/// An image: BGRA pixels, top row first.
pub struct Image {
    pub width: i32,
    pub height: i32,
    pub pixels: Vec<u8>,
}

/// Reads the image enlarged, then as it is, and keeps both reads' lines: Windows OCR sometimes
/// leaves out a whole line at one scale that it reads at the other (a rune of the Runeshape
/// tome). A line of the second read that overlaps one of the first is left out.
pub fn read_both(image: &Image, language: &str, scale: u32, origin: (i32, i32)) -> Result<Vec<Line>, String> {
    let mut lines = read(image, language, scale, origin)?;
    if scale > 1 {
        let more = read(image, language, 1, origin).unwrap_or_default();
        let extra: Vec<Line> = more.into_iter().filter(|m| !lines.iter().any(|l| overlap(l, m))).collect();
        lines.extend(extra);
        lines.sort_by_key(|l| (l.y, l.x));
    }
    Ok(lines)
}

/// The two lines share a good part of their height and some of their width.
fn overlap(a: &Line, b: &Line) -> bool {
    let shared_h = (a.y + a.height).min(b.y + b.height) - a.y.max(b.y);
    let shared_w = (a.x + a.width).min(b.x + b.width) - a.x.max(b.x);
    shared_h * 2 > a.height.min(b.height) && shared_w > 0
}

/// Each pixel becomes a `scale` × `scale` square.
pub(crate) fn enlarge(image: &Image, scale: i32) -> Image {
    let (w, h) = (image.width * scale, image.height * scale);
    let mut pixels = vec![0u8; (w * h * 4) as usize];
    for y in 0..h {
        let src_row = ((y / scale) * image.width * 4) as usize;
        let dst_row = (y * w * 4) as usize;
        for x in 0..w {
            let s = src_row + ((x / scale) * 4) as usize;
            let d = dst_row + (x * 4) as usize;
            pixels[d..d + 4].copy_from_slice(&image.pixels[s..s + 4]);
        }
    }
    Image { width: w, height: h, pixels }
}
