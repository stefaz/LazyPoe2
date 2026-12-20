//! Stack-count digits cut out of a cell: the white, dark-outlined glyphs at its top left, each
//! resampled to DIGIT_W x DIGIT_H for matching. The method follows poe2-stash-tracker by Payton
//! (MIT), as ported to TypeScript in greesyB's Exiled Exchange 2 fork (MIT).

use super::{Gray, resize_area};
use crate::ocr::Image;

pub const DIGIT_W: usize = 14;
pub const DIGIT_H: usize = 22;
/// The in-game text size also scales the counts, up to ~1.27x at "large" and "very large".
pub const MAX_TEXT_SCALE: f64 = 1.3;
const MAX_DIGIT_W: f64 = 12.0;
const MAX_DIGIT_H: f64 = 20.0;
/// Counts are white with a black outline; white sparkles in item art have colour around them.
const MIN_OUTLINE: f64 = 0.35;
const DARK: u8 = 110;
/// The white share of a digit's box: 0.29 to 0.55; thin strands of art about 0.16.
const MIN_FILL: f64 = 0.2;

pub enum Glyph {
    Digit(Vec<u8>),
    Point,
}

/// A white blob of the count's area.
#[derive(Clone, Debug)]
pub struct Blob {
    pub id: i32,
    pub x: i32,
    pub y: i32,
    pub w: i32,
    pub h: i32,
    pub area: i32,
    /// The dark share of the pixels around it (digits have a black outline).
    pub outline: f64,
}

/// The count's glyphs in the region (rx, ry, rw, rh) of the image, left to right, a Point
/// where a decimal point is drawn. Empty when no count is drawn. `blobs` gets every blob of
/// digit size found, for the small-text reader's check.
pub fn extract(image: &Image, rx: i32, ry: i32, rw: i32, rh: i32, scale: f64, blobs: Option<&mut Vec<Blob>>) -> Vec<Glyph> {
    let w = rw.min(image.width - rx);
    let h = rh.min(image.height - ry);
    if w <= 0 || h <= 0 || rx < 0 || ry < 0 { return Vec::new(); }
    let (wu, hu) = (w as usize, h as usize);
    let mut white = vec![0u8; wu * hu];
    for y in 0..hu {
        for x in 0..wu {
            let j = (((ry as usize + y) * image.width as usize) + rx as usize + x) * 4;
            let p = &image.pixels[j..j + 3];
            if p[0] > 190 && p[1] > 190 && p[2] > 190 { white[y * wu + x] = 255; }
        }
    }
    let big = scale * MAX_TEXT_SCALE;
    let mut label = vec![0i32; wu * hu];
    let all = connected(&white, wu, hu, &mut label);
    let mut boxes: Vec<Blob> = all
        .iter()
        .filter(|b| b.h as f64 >= 12.0 * scale && b.h as f64 <= 32.0 * big && b.area as f64 >= 20.0 * scale * scale)
        .cloned()
        .collect();
    let dots: Vec<Blob> = all.iter().filter(|b| b.w as f64 <= 5.0 * big && b.h as f64 <= 5.0 * big && b.area as f64 >= 3.0 * scale * scale).cloned().collect();
    for b in &mut boxes {
        b.outline = outline(image, rx, ry, wu, hu, &label, b);
    }
    boxes.sort_by(|a, b| a.x.cmp(&b.x).then(a.y.cmp(&b.y)));
    if let Some(out) = blobs { out.extend(boxes.iter().cloned()); }

    // The count is left-aligned at the top of the cell; item art below it can reach further
    // left. The topmost outlined blob near the left edge sets the line; the first digit is
    // the leftmost blob whose top is on it. Then the run of digits, one decimal point allowed
    // in a wider gap on their baseline, until the first gap or blob of another shape.
    let near: Vec<&Blob> = boxes.iter().filter(|b| b.x as f64 <= 22.0 * big && b.outline >= MIN_OUTLINE).collect();
    let top = near.iter().fold(None::<&Blob>, |t, b| match t { Some(t) if t.y <= b.y => Some(t), _ => Some(b) });
    let start = top.and_then(|top| near.iter().find(|b| b.y as f64 <= top.y as f64 + 3.0 * big).copied());
    let Some(start) = start.filter(|s| digit_shaped(s, big)) else { return Vec::new() };
    let mut run: Vec<&Blob> = vec![start];
    let mut point: Option<usize> = None;
    for b in &boxes {
        if b.id == start.id || b.x < start.x { continue; }
        if b.y >= start.y + start.h || b.y + b.h <= start.y { continue; }
        let last = run[run.len() - 1];
        let end = last.x + last.w;
        let fits = digit_shaped(b, big)
            && b.outline >= MIN_OUTLINE
            && ((b.y - run[0].y).abs() as f64) <= 3.0 * big
            && ((b.h - run[0].h).abs() as f64) <= 3.0 * big;
        if !fits { break; }
        // In tight kerning ("30.2K") the digit after the point can sit as close as two digits
        // do; then the point must stand clear of both, not a speck of art or a piece of a "5".
        let adjacent = b.x as f64 <= end as f64 + 6.0 * big;
        let clear = if adjacent { 1 } else { -1 };
        let baseline = run[0].y + run[0].h;
        let dot = point.is_none()
            && dots.iter().any(|d| {
                d.x >= end + clear
                    && d.x as f64 <= end as f64 + 6.0 * big
                    && d.x + d.w <= b.x - clear
                    && b.x as f64 <= (d.x + d.w) as f64 + 6.0 * big
                    && ((d.y + d.h - baseline).abs() as f64) <= 2.0 * big
                    && outline(image, rx, ry, wu, hu, &label, d) >= MIN_OUTLINE
            });
        if dot { point = Some(run.len()); } else if !adjacent { break; }
        run.push(b);
    }
    let mut glyphs: Vec<Glyph> = run
        .iter()
        .map(|b| {
            let mut cut = vec![0u8; (b.w * b.h) as usize];
            for y in 0..b.h as usize {
                let from = (b.y as usize + y) * wu + b.x as usize;
                cut[y * b.w as usize..(y + 1) * b.w as usize].copy_from_slice(&white[from..from + b.w as usize]);
            }
            Glyph::Digit(resize_area(&Gray { width: b.w as usize, height: b.h as usize, data: cut }, DIGIT_W, DIGIT_H).data)
        })
        .collect();
    if let Some(p) = point.filter(|p| *p > 0) { glyphs.insert(p, Glyph::Point); }
    glyphs
}

fn digit_shaped(b: &Blob, big: f64) -> bool {
    b.w as f64 <= MAX_DIGIT_W * big && b.h as f64 <= MAX_DIGIT_H * big && b.area as f64 >= MIN_FILL * (b.w * b.h) as f64
}

/// The dark share of the non-white pixels touching the blob.
fn outline(image: &Image, rx: i32, ry: i32, w: usize, h: usize, label: &[i32], b: &Blob) -> f64 {
    let (mut dark, mut total) = (0, 0);
    let (y0, y1) = ((b.y - 1).max(0), (b.y + b.h).min(h as i32 - 1));
    let (x0, x1) = ((b.x - 1).max(0), (b.x + b.w).min(w as i32 - 1));
    for y in y0..=y1 {
        for x in x0..=x1 {
            if label[y as usize * w + x as usize] != 0 { continue; }
            let touches = (-1..=1).any(|dy: i32| {
                (-1..=1).any(|dx: i32| {
                    let (nx, ny) = (x + dx, y + dy);
                    nx >= 0 && ny >= 0 && nx < w as i32 && ny < h as i32 && label[ny as usize * w + nx as usize] == b.id
                })
            });
            if !touches { continue; }
            let j = (((ry + y) * image.width + rx + x) * 4) as usize;
            total += 1;
            if image.pixels[j].max(image.pixels[j + 1]).max(image.pixels[j + 2]) < DARK { dark += 1; }
        }
    }
    if total > 0 { dark as f64 / total as f64 } else { 0.0 }
}

/// 8-connected blobs of non-zero pixels, `label` set to each pixel's blob id (from 1).
fn connected(mask: &[u8], w: usize, h: usize, label: &mut [i32]) -> Vec<Blob> {
    let mut blobs = Vec::new();
    let mut stack = Vec::new();
    for start in 0..mask.len() {
        if mask[start] == 0 || label[start] != 0 { continue; }
        let id = blobs.len() as i32 + 1;
        let (mut x0, mut y0, mut x1, mut y1, mut area) = (w, h, 0usize, 0usize, 0);
        label[start] = id;
        stack.push(start);
        while let Some(p) = stack.pop() {
            let (px, py) = (p % w, p / w);
            area += 1;
            x0 = x0.min(px);
            x1 = x1.max(px);
            y0 = y0.min(py);
            y1 = y1.max(py);
            for ny in py.saturating_sub(1)..=(py + 1).min(h - 1) {
                for nx in px.saturating_sub(1)..=(px + 1).min(w - 1) {
                    let q = ny * w + nx;
                    if mask[q] != 0 && label[q] == 0 {
                        label[q] = id;
                        stack.push(q);
                    }
                }
            }
        }
        blobs.push(Blob { id, x: x0 as i32, y: y0 as i32, w: (x1 - x0 + 1) as i32, h: (y1 - y0 + 1) as i32, area, outline: 0.0 });
    }
    blobs
}

/// Pearson correlation of two same-sized pictures.
pub fn correlation(a: &[u8], b: &[u8]) -> f64 {
    let n = a.len().min(b.len());
    if n == 0 { return 0.0; }
    let ma = a[..n].iter().map(|v| *v as f64).sum::<f64>() / n as f64;
    let mb = b[..n].iter().map(|v| *v as f64).sum::<f64>() / n as f64;
    let (mut ab, mut aa, mut bb) = (0.0, 0.0, 0.0);
    for i in 0..n {
        let (x, y) = (a[i] as f64 - ma, b[i] as f64 - mb);
        ab += x * y;
        aa += x * x;
        bb += y * y;
    }
    let den = (aa * bb).sqrt();
    if den > 0.0 { ab / den } else { 0.0 }
}
