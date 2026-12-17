//! Windows' screen capture (GDI) and text recognition (Windows.Media.Ocr).

use windows::core::{Interface, HSTRING};
use windows::Globalization::Language;
use windows::Graphics::Imaging::{BitmapAlphaMode, BitmapDecoder, BitmapPixelFormat, SoftwareBitmap};
use windows::Media::Ocr::OcrEngine;
use windows::Storage::Streams::{DataWriter, InMemoryRandomAccessStream};
use windows::Win32::Graphics::Gdi::{
    BitBlt, CreateCompatibleBitmap, CreateCompatibleDC, DeleteDC, DeleteObject, GetDC, GetDIBits, ReleaseDC, SelectObject,
    BITMAPINFO, BITMAPINFOHEADER, BI_RGB, CAPTUREBLT, DIB_RGB_COLORS, SRCCOPY,
};
use windows_future::IAsyncOperation;

use super::{Image, Line, enlarge};
use crate::win::Rect;

/// Copies this part of the screen (what the user sees: the game, under any overlay).
pub fn capture(area: Rect) -> Result<Image, String> {
    let (w, h) = (area.width, area.height);
    if w <= 0 || h <= 0 {
        return Err("Nothing to capture.".into());
    }
    let mut pixels = vec![0u8; (w * h * 4) as usize];
    // SAFETY: plain GDI calls; every handle made here is released before returning, and the
    // pixel buffer is exactly w × h × 4 bytes, as the 32-bit top-down DIB asks.
    unsafe {
        let screen = GetDC(None);
        let memory = CreateCompatibleDC(Some(screen));
        let bitmap = CreateCompatibleBitmap(screen, w, h);
        let old = SelectObject(memory, bitmap.into());
        let copied = BitBlt(memory, 0, 0, w, h, Some(screen), area.left, area.top, SRCCOPY | CAPTUREBLT);
        let mut info = BITMAPINFO {
            bmiHeader: BITMAPINFOHEADER {
                biSize: size_of::<BITMAPINFOHEADER>() as u32,
                biWidth: w,
                biHeight: -h,
                biPlanes: 1,
                biBitCount: 32,
                biCompression: BI_RGB.0,
                ..Default::default()
            },
            ..Default::default()
        };
        SelectObject(memory, old);
        let rows = GetDIBits(memory, bitmap, 0, h as u32, Some(pixels.as_mut_ptr().cast()), &mut info, DIB_RGB_COLORS);
        let _ = DeleteObject(bitmap.into());
        let _ = DeleteDC(memory);
        ReleaseDC(None, screen);
        copied.map_err(|e| format!("Screen capture failed: {e}"))?;
        if rows != h {
            return Err("Screen capture failed.".into());
        }
    }
    for alpha in pixels.iter_mut().skip(3).step_by(4) {
        *alpha = 255;
    }
    Ok(Image { width: w, height: h, pixels })
}

/// The OCR engine for the game's language ("en", "fr"), else for the user's languages.
fn engine(language: &str) -> Result<OcrEngine, String> {
    let tags: &[&str] = if language == "fr" { &["fr-FR", "fr"] } else { &["en-US", "en-GB", "en"] };
    for tag in tags {
        if let Ok(lang) = Language::CreateLanguage(&HSTRING::from(*tag))
            && OcrEngine::IsLanguageSupported(&lang).unwrap_or(false)
            && let Ok(engine) = OcrEngine::TryCreateFromLanguage(&lang)
        {
            return Ok(engine);
        }
    }
    OcrEngine::TryCreateFromUserProfileLanguages()
        .map_err(|_| "Windows has no text recognition for your language: add English in Windows' language settings.".to_string())
}

/// Reads the text in the image. `scale`: the image is enlarged this many times first (small
/// game text reads better bigger); the boxes are in the original image's pixels, plus `origin`.
pub fn read(image: &Image, language: &str, scale: u32, origin: (i32, i32)) -> Result<Vec<Line>, String> {
    let max = OcrEngine::MaxImageDimension().unwrap_or(4096) as i32;
    let scale = (scale.max(1) as i32).min((max / image.width.max(image.height)).max(1));
    let big = if scale > 1 { enlarge(image, scale) } else { Image { width: image.width, height: image.height, pixels: image.pixels.clone() } };
    let bitmap = to_bitmap(&big).map_err(|e| format!("Text recognition failed: {e}"))?;
    let result = engine(language)?
        .RecognizeAsync(&bitmap)
        .and_then(|op| op.join())
        .map_err(|e| format!("Text recognition failed: {e}"))?;
    let mut lines = Vec::new();
    for line in result.Lines().map_err(|e| e.to_string())? {
        let text = line.Text().map(|t| t.to_string_lossy()).unwrap_or_default();
        let (mut x0, mut y0, mut x1, mut y1) = (f32::MAX, f32::MAX, f32::MIN, f32::MIN);
        for word in line.Words().map_err(|e| e.to_string())? {
            if let Ok(r) = word.BoundingRect() {
                x0 = x0.min(r.X);
                y0 = y0.min(r.Y);
                x1 = x1.max(r.X + r.Width);
                y1 = y1.max(r.Y + r.Height);
            }
        }
        if text.trim().is_empty() || x0 > x1 {
            continue;
        }
        let s = scale as f32;
        lines.push(Line {
            text,
            x: origin.0 + (x0 / s) as i32,
            y: origin.1 + (y0 / s) as i32,
            width: ((x1 - x0) / s) as i32,
            height: ((y1 - y0) / s) as i32,
        });
    }
    Ok(lines)
}

fn to_bitmap(image: &Image) -> windows::core::Result<SoftwareBitmap> {
    let writer = DataWriter::new()?;
    writer.WriteBytes(&image.pixels)?;
    let buffer = writer.DetachBuffer()?;
    SoftwareBitmap::CreateCopyFromBuffer(&buffer, BitmapPixelFormat::Bgra8, image.width, image.height)
}

/// An image file (PNG, JPEG, WebP…) as BGRA pixels: for tests on saved screenshots.
#[allow(dead_code)]
pub fn load(bytes: &[u8]) -> windows::core::Result<Image> {
    let stream = InMemoryRandomAccessStream::new()?;
    let writer = DataWriter::CreateDataWriter(&stream)?;
    writer.WriteBytes(bytes)?;
    writer.StoreAsync()?.cast::<IAsyncOperation<u32>>()?.join()?;
    writer.DetachStream()?;
    stream.Seek(0)?;
    let decoder = BitmapDecoder::CreateAsync(&stream)?.join()?;
    let bitmap = decoder.GetSoftwareBitmapConvertedAsync(BitmapPixelFormat::Bgra8, BitmapAlphaMode::Ignore)?.join()?;
    let (width, height) = (bitmap.PixelWidth()?, bitmap.PixelHeight()?);
    let mut pixels = vec![0u8; (width * height * 4) as usize];
    let buffer = windows::Storage::Streams::Buffer::Create(pixels.len() as u32)?;
    bitmap.CopyToBuffer(&buffer)?;
    let reader = windows::Storage::Streams::DataReader::FromBuffer(&buffer)?;
    reader.ReadBytes(&mut pixels)?;
    Ok(Image { width, height, pixels })
}

#[cfg(test)]
mod tests {
    /// Reads a saved screenshot: `OCR_IMAGE=path cargo test ocr -- --ignored --nocapture`.
    #[test]
    #[ignore]
    fn reads_a_screenshot() {
        let path = std::env::var("OCR_IMAGE").expect("OCR_IMAGE");
        let scale: u32 = std::env::var("OCR_SCALE").ok().and_then(|s| s.parse().ok()).unwrap_or(2);
        let image = super::load(&std::fs::read(path).unwrap()).unwrap();
        let start = std::time::Instant::now();
        let lines = crate::ocr::read_both(&image, "en", scale, (0, 0)).unwrap();
        println!("{}x{}, scale {scale}, {} ms", image.width, image.height, start.elapsed().as_millis());
        for l in lines {
            println!("{:>5},{:<5} {}", l.x, l.y, l.text);
        }
    }
}
