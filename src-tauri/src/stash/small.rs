//! Stack counts below 1440 px window height: the digits are ~10 px tall there, their 1-2 px
//! strokes break apart and touch the art, so they can't be cut out. Grey glyph templates taken
//! at that size slide along the count instead, left to right, as in fixed-font OCR. There is a
//! set per in-game text size; the one that fits the first glyph best is used. A port of
//! greesyB's Exiled Exchange 2 fork (MIT), its templates included.

use super::{Gray, glyphs, resize_area, round};
use crate::ocr::Image;
use base64::Engine;
use serde::Deserialize;
use std::collections::BTreeMap;
use std::sync::Mutex;

/// The lowest score that counts as a glyph: true ones score 0.75+, misses under 0.6.
const MIN_SCORE: f64 = 0.65;
/// The outline share of a blob left unexplained that makes the count unreadable.
const UNREAD_OUTLINE: f64 = 0.45;
const MAX_GLYPHS: usize = 7;
/// A first glyph this good, this far ahead of the other text sizes, settles the text size.
const DECISIVE_SCORE: f64 = 0.85;
const DECISIVE_MARGIN: f64 = 0.1;

#[derive(Deserialize)]
struct SetsJson {
    scale: f64,
    sets: BTreeMap<String, SetJson>,
}
#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct SetJson {
    height: usize,
    start_x: [i32; 2],
    baseline: [i32; 2],
    glyphs: BTreeMap<String, GlyphJson>,
}
#[derive(Deserialize)]
struct GlyphJson {
    w: usize,
    data: String,
}

struct Template {
    glyph: String,
    w: usize,
    t: Vec<f64>,
}

pub struct Set {
    name: String,
    height: usize,
    start_x: [i32; 2],
    baseline: [i32; 2],
    templates: Vec<Template>,
}

/// A glyph found: the glyph, its left edge, bottom row, width and score.
type Hit = (String, i32, i32, i32, f64);

/// One capture's reads share it: once a count shows the text size, the others use only it.
#[derive(Default)]
pub struct Context {
    text_size: Option<String>,
}

/// The template sets resampled for this window height (kept for the last height asked).
pub fn sets(scale: f64) -> std::sync::Arc<Vec<Set>> {
    static CACHE: Mutex<Option<(u64, std::sync::Arc<Vec<Set>>)>> = Mutex::new(None);
    let mut cache = CACHE.lock().unwrap_or_else(|e| e.into_inner());
    if let Some((key, sets)) = cache.as_ref()
        && *key == scale.to_bits()
    {
        return sets.clone();
    }
    let all: SetsJson = serde_json::from_str(include_str!("assets/digits-1080.json")).expect("small digits");
    let f = scale / all.scale;
    let r = |v: f64| round(v * f);
    let b64 = base64::engine::general_purpose::STANDARD;
    let sets: Vec<Set> = all
        .sets
        .into_iter()
        .map(|(name, set)| {
            let height = (r(set.height as f64) as usize).max(4);
            // Digits first, then "." and "K", as the templates were made.
            let mut glyphs: Vec<(String, GlyphJson)> = set.glyphs.into_iter().collect();
            glyphs.sort_by_key(|(g, _)| (!g.bytes().all(|b| b.is_ascii_digit()), g == "K"));
            let templates = glyphs
                .into_iter()
                .map(|(glyph, g)| {
                    let raw = b64.decode(g.data).expect("small digit template");
                    if f == 1.0 {
                        return Template { glyph, w: g.w, t: raw.iter().map(|v| *v as f64).collect() };
                    }
                    let w = (r(g.w as f64) as usize).max(2);
                    let resized = resize_area(&Gray { width: g.w, height: set.height, data: raw }, w, height);
                    Template { glyph, w, t: resized.data.iter().map(|v| *v as f64).collect() }
                })
                .collect();
            Set {
                name,
                height,
                start_x: [r(set.start_x[0] as f64) as i32, r(set.start_x[1] as f64) as i32],
                baseline: [r(set.baseline[0] as f64) as i32, r(set.baseline[1] as f64) as i32],
                templates,
            }
        })
        .collect();
    let sets = std::sync::Arc::new(sets);
    *cache = Some((scale.to_bits(), sets.clone()));
    sets
}

/// As `read_count`, the region first shrunk to the height the templates were taken at, when
/// the window is taller: the templates then match as they are, not enlarged.
pub fn read_count_at_template_size(image: &Image, rx: i32, ry: i32, rw: i32, rh: i32, scale: f64, ctx: &mut Context) -> Option<String> {
    let native = template_scale();
    if scale <= native { return read_count(image, rx, ry, rw, rh, scale, ctx); }
    let k = native / scale;
    let (w, h) = (rw.min(image.width - rx).max(1) as usize, rh.min(image.height - ry).max(1) as usize);
    let (sw, sh) = ((round(w as f64 * k) as usize).max(1), (round(h as f64 * k) as usize).max(1));
    let mut pixels = vec![255u8; sw * sh * 4];
    for c in 0..3 {
        let mut data = vec![0u8; w * h];
        for y in 0..h {
            for x in 0..w {
                data[y * w + x] = image.pixels[(((ry as usize + y) * image.width as usize) + rx as usize + x) * 4 + c];
            }
        }
        let small = resize_area(&Gray { width: w, height: h, data }, sw, sh);
        for (i, v) in small.data.iter().enumerate() {
            pixels[i * 4 + c] = *v;
        }
    }
    let region = Image { width: sw as i32, height: sh as i32, pixels };
    read_count(&region, 0, 0, sw as i32, sh as i32, native, ctx)
}

/// The window height / 1440 the templates were taken at.
fn template_scale() -> f64 {
    static SCALE: std::sync::OnceLock<f64> = std::sync::OnceLock::new();
    *SCALE.get_or_init(|| serde_json::from_str::<SetsJson>(include_str!("assets/digits-1080.json")).map_or(0.75, |s| s.scale))
}

/// The count whose region (the cell's top left) starts at (rx, ry): the glyphs read, "" when
/// none is drawn, None when a glyph-shaped blob is left unexplained (a glyph the templates
/// don't match must not shorten the count).
pub fn read_count(image: &Image, rx: i32, ry: i32, rw: i32, rh: i32, scale: f64, ctx: &mut Context) -> Option<String> {
    let all = sets(scale);
    let known = ctx.text_size.as_ref().and_then(|n| all.iter().find(|s| &s.name == n));
    let sets: Vec<&Set> = match known { Some(k) => vec![k], None => all.iter().collect() };
    let lo = |x: i32, y: i32| {
        let j = (((ry + y) * image.width + rx + x) * 4) as usize;
        image.pixels[j].min(image.pixels[j + 1]).min(image.pixels[j + 2]) as f64
    };
    let mut patch = vec![0f64; 64 * 64];
    // The best template of the set with its left edge in x0..=x1 and bottom row in b0..=b1.
    let mut best = |p: &'_ Set, x0: i32, x1: i32, b0: i32, b1: i32| -> (usize, i32, i32, i32, f64) {
        let h = p.height as i32;
        let mut r = (0usize, 0, 0, 0, -1.0);
        for b in b0..=b1 {
            let top = b - h + 1;
            if ry + top < 0 || ry + b >= image.height { continue; }
            for x in x0..=x1 {
                for (ti, t) in p.templates.iter().enumerate() {
                    if rx + x < 0 || rx + x + t.w as i32 > image.width { continue; }
                    let n = t.w * p.height;
                    if n > patch.len() { continue; }
                    for y in 0..h {
                        for k in 0..t.w as i32 {
                            patch[(y * t.w as i32 + k) as usize] = lo(x + k, top + y);
                        }
                    }
                    let score = correlation(&patch[..n], &t.t);
                    if score > r.4 { r = (ti, x, b, t.w as i32, score); }
                }
            }
        }
        r
    };
    let hit = |p: &'_ Set, r: (usize, i32, i32, i32, f64)| -> Hit {
        (p.templates.get(r.0).map_or(String::new(), |t| t.glyph.clone()), r.1, r.2, r.3, r.4)
    };
    // The text size whose templates fit the first glyph best.
    let mut firsts: Vec<(&Set, Hit)> = sets
        .iter()
        .map(|p| (*p, hit(p, best(p, p.start_x[0] - 1, p.start_x[1] + 1, p.baseline[0] - 1, p.baseline[1] + 1))))
        .collect();
    firsts.sort_by(|a, b| b.1.4.partial_cmp(&a.1.4).unwrap_or(std::cmp::Ordering::Equal));
    let set = firsts[0].0;
    let mut cur = firsts[0].1.clone();
    if known.is_none() && cur.4 >= DECISIVE_SCORE && cur.4 - firsts.get(1).map_or(0.0, |f| f.1.4) >= DECISIVE_MARGIN {
        ctx.text_size = Some(set.name.clone());
    }
    let gap_slack = (round(set.height as f64 / 4.0) as i32).max(3);
    let mut text = String::new();
    let mut spans: Vec<(i32, i32, i32)> = Vec::new();
    let start_x = sets.iter().map(|p| p.start_x[0]).min().unwrap_or(0) - 1;
    let mut next_x = start_x;
    let mut baseline = set.baseline[1];
    while cur.4 >= MIN_SCORE && text.chars().count() < MAX_GLYPHS {
        text.push_str(&cur.0);
        spans.push((cur.1, cur.3, cur.2));
        // Templates have a 1 px margin each side; glyphs sit ~1 px apart.
        next_x = cur.1 + cur.3 - 2;
        baseline = cur.2;
        cur = hit(set, best(set, next_x, next_x + gap_slack, baseline - 1, baseline + 1));
    }

    // Every outlined, digit-sized blob on the count's line, from its start to just past what
    // was read, must lie within a glyph read: else one was missed or misread.
    let sizes: Vec<&Set> = if text.is_empty() { sets.clone() } else { vec![set] };
    let digit_h = sizes.iter().map(|p| p.height as i32 - 2).max().unwrap_or(0);
    let min_h = sizes.iter().map(|p| p.height as i32 - 2).min().unwrap_or(0) as f64 * 0.5;
    let mut blobs = Vec::new();
    glyphs::extract(image, rx, ry, rw, rh, scale, Some(&mut blobs));
    let first_x = spans.first().map_or(start_x, |s| s.0);
    let limit = if text.is_empty() { next_x + digit_h } else { next_x + gap_slack + 3 };
    let sh = set.height as i32;
    let unread = blobs.iter().any(|b| {
        b.x >= first_x - 1
            && b.x <= limit
            && (text.is_empty() || ((b.y as f64 + b.h as f64 / 2.0) - (baseline as f64 - sh as f64 / 2.0)).abs() <= sh as f64 / 2.0)
            && b.h as f64 >= min_h
            && b.h as f64 <= digit_h as f64 * 1.4
            && b.w <= digit_h
            && b.outline >= UNREAD_OUTLINE
            && !spans.iter().any(|&(sx, sw, sb)| b.x >= sx - 1 && b.x + b.w <= sx + sw + 1 && b.y >= sb - sh && b.y + b.h - 1 <= sb + 1 && b.h <= sh - 2)
    });
    (!unread).then_some(text)
}

fn correlation(a: &[f64], b: &[f64]) -> f64 {
    let n = a.len().min(b.len());
    if n == 0 { return 0.0; }
    let ma = a[..n].iter().sum::<f64>() / n as f64;
    let mb = b[..n].iter().sum::<f64>() / n as f64;
    let (mut ab, mut aa, mut bb) = (0.0, 0.0, 0.0);
    for i in 0..n {
        let (x, y) = (a[i] - ma, b[i] - mb);
        ab += x * y;
        aa += x * x;
        bb += y * y;
    }
    if aa > 0.0 && bb > 0.0 { ab / (aa * bb).sqrt() } else { 0.0 }
}
