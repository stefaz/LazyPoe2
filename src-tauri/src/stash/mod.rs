//! Stash tab reader: the special stash tabs (Currency, Essence, Runes…) found in one capture of
//! the game window, each cell's item named from the tab's layout and its stack count read.
//! Only on the user's key press (the screen read); nothing is sent to the game.
//!
//! A Rust port of the stash reader of greesyB's Exiled Exchange 2 fork
//! (https://github.com/greesyB/Exiled-Exchange-2-stashvalue, MIT), itself based on
//! poe2-stash-tracker by Payton (https://github.com/turlockmike/poe2-stash-tracker, MIT).
//! Its tab layouts, frame and digit templates are used as they are: see
//! assets/THIRD_PARTY_NOTICES.md for both licences.
//!
//! 1. The stash panel doesn't move, so each tab's cells are checked where they always are: the
//!    cell frame's ring is matched at each stored position (the middle, the item, left out).
//!    The tab whose cells are all there is the one open.
//! 2. When no tab is clearly there (a tooltip over cells, a panel elsewhere), the whole panel
//!    is searched for frames, and the layout whose cells best land on those found is used.
//! 3. Stack counts are read from each cell's top left by matching their white digits.
//!
//! Positions are measured at 2560x1440. The game draws its interface in proportion to the
//! window's height, so at any other height the panel is resampled to 1440 px tall to find the
//! cells, and the counts are read in the original pixels.

mod glyphs;
mod small;

use crate::ocr::Image;
use base64::Engine;
use serde::{Deserialize, Serialize};
use std::sync::OnceLock;

const RING: usize = 12;
const CELL_THRESHOLD: f64 = 0.85;
/// A cell missed by the search, checked again where the layout puts it (dim frames at the
/// panel's edge score ~0.84). A tooltip over a cell wipes its frame out: still missed.
const RECHECK_THRESHOLD: f64 = 0.8;
const RECHECK_SLACK: i32 = 3;
const PANEL_WIDTH: f64 = 900.0;
const REF_HEIGHT: f64 = 1440.0;
const FIXED_SLACK: i32 = 1;
const PROBE_CELLS: usize = 8;
/// Every layout's cells lie between y=183 and y=997 at 1440 px.
const GRID_TOP: usize = 150;
const GRID_BOTTOM: usize = 1110;
const LAYOUT_TOLERANCE: i32 = 6;
const MIN_LAYOUT_SCORE: f64 = 0.8;
const MIN_PARTIAL_SCORE: f64 = 0.4;
const MIN_PARTIAL_PRECISION: f64 = 0.9;
const MIN_PARTIAL_MARGIN: f64 = 0.2;
/// The search runs on the panel shrunk this much, then refines what it found.
const COARSE: usize = 3;
const COARSE_THRESHOLD: f64 = 0.78;

/// A grey picture, one byte a pixel.
#[derive(Clone)]
pub(crate) struct Gray {
    pub width: usize,
    pub height: usize,
    pub data: Vec<u8>,
}

#[derive(Deserialize)]
struct LayoutJson {
    name: String,
    signature: Vec<[i32; 2]>,
    slots: std::collections::HashMap<String, String>,
    origin: Option<[i32; 2]>,
    sizes: Option<Vec<usize>>,
}

struct Layout {
    name: String,
    signature: Vec<(i32, i32)>,
    names: Vec<Option<String>>,
    origin: Option<(i32, i32)>,
    sizes: Option<Vec<usize>>,
}

/// One frame style's ring: its pixels, as offsets and values, and which lie in the top-left
/// corner (where some tabs draw a badge).
struct Frame {
    size: usize,
    data: Vec<u8>,
    ring: Vec<(usize, usize, f64, bool)>,
    ring_tt: f64,
    ring_tt_no_corner: f64,
}

struct Assets {
    layouts: Vec<Layout>,
    frames: Vec<Frame>,
    digits: Vec<(String, Vec<u8>)>,
}

fn assets() -> &'static Assets {
    static ASSETS: OnceLock<Assets> = OnceLock::new();
    ASSETS.get_or_init(|| {
        let b64 = base64::engine::general_purpose::STANDARD;
        let layouts: Vec<LayoutJson> = serde_json::from_str(include_str!("assets/layouts.json")).expect("stash layouts");
        let layouts = layouts
            .into_iter()
            .map(|l| Layout {
                names: l.signature.iter().map(|[x, y]| l.slots.get(&format!("{x},{y}")).cloned()).collect(),
                signature: l.signature.iter().map(|[x, y]| (*x, *y)).collect(),
                name: l.name,
                origin: l.origin.map(|[x, y]| (x, y)),
                sizes: l.sizes,
            })
            .collect();
        #[derive(Deserialize)]
        struct FrameJson { width: usize, height: usize, data: String }
        let frames: Vec<FrameJson> = serde_json::from_str(include_str!("assets/frames.json")).expect("stash frames");
        let frames = frames
            .into_iter()
            .map(|f| {
                let data = b64.decode(f.data).expect("frame template");
                let (cw, ch) = (round(f.width as f64 * 0.4) as usize, round(f.height as f64 * 0.4) as usize);
                let mut ring = Vec::new();
                let (mut tt, mut tt_nc) = (0.0, 0.0);
                for y in 0..f.height {
                    for x in 0..f.width {
                        if x >= RING && x < f.width - RING && y >= RING && y < f.height - RING { continue; }
                        let t = data[y * f.width + x] as f64;
                        let corner = x < cw && y < ch;
                        ring.push((x, y, t, corner));
                        tt += t * t;
                        if !corner { tt_nc += t * t; }
                    }
                }
                Frame { size: f.height, data, ring, ring_tt: tt, ring_tt_no_corner: tt_nc }
            })
            .collect();
        let digits: std::collections::BTreeMap<String, String> = serde_json::from_str(include_str!("assets/digits.json")).expect("stash digits");
        let digits = digits.into_iter().map(|(d, data)| (d, b64.decode(data).expect("digit template"))).collect();
        Assets { layouts, frames, digits }
    })
}

/// JavaScript's Math.round: halves go up.
pub(crate) fn round(v: f64) -> f64 { (v + 0.5).floor() }

/// One cell of the tab read.
#[derive(Clone, Debug, Serialize, PartialEq)]
pub struct Slot {
    /// The cell in the layout ("x,y" at 1440 px from the layout's origin).
    pub key: String,
    /// The item that goes in it, when the layout knows it.
    pub name: Option<String>,
    /// The stack count: 0 for an empty cell, None when not seen (covered) or not readable.
    pub count: Option<u32>,
    /// The count is shown rounded ("21.6K").
    pub approx: bool,
    /// The cell was seen but its count couldn't be read.
    pub unreadable: bool,
    /// The cell's frame in the game window's pixels.
    pub x: i32,
    pub y: i32,
    pub size: i32,
}

#[derive(Clone, Debug, Serialize)]
pub struct StashRead {
    /// The tab's layout ("currency", "essence"…).
    pub tab: String,
    /// "fixed": found where it always is; "search": found elsewhere (a tooltip, a moved panel).
    pub method: &'static str,
    pub slots: Vec<Slot>,
}

/// The look of a tab read, to tell later whether it's still on screen: the layout, where it
/// was, and each cell's count corner (None: the cell wasn't seen).
pub struct Reference {
    layout: usize,
    dx: i32,
    dy: i32,
    corners: Vec<Option<Vec<u8>>>,
}

/// The open stash tab in a capture of the game window, if it's one of the special tabs, and
/// its look for `still_there`.
pub fn read(image: &Image) -> Option<(StashRead, Reference)> {
    if image.width < 100 || image.height < 100 { return None; }
    let a = assets();
    let scale = image.height as f64 / REF_HEIGHT;
    let gray = to_gray(image);
    let px = |v: i32| round(v as f64 * scale) as i32;
    let mut small = small::Context::default();
    let mut slot = |layout: &Layout, i: usize, x: i32, y: i32, seen: bool| {
        let (rx, ry) = layout.signature[i];
        let size = layout.sizes.as_ref().map_or(92, |s| s[i]) as i32;
        // A cell whose frame wasn't seen is covered (a tooltip, the item in hand): no guess.
        let read = if seen { Some(read_count(a, image, x, y, scale, &mut small)) } else { None };
        Slot {
            key: format!("{rx},{ry}"),
            name: layout.names[i].clone(),
            count: read.and_then(|r| r.0),
            approx: read.is_some_and(|r| r.1),
            unreadable: read.is_some_and(|r| r.0.is_none()),
            x: px(x),
            y: px(y),
            size: px(size),
        }
    };
    let reference = |index: usize, dx: i32, dy: i32, seen: &[bool]| {
        let layout = &a.layouts[index];
        let corners = (0..layout.signature.len())
            .map(|i| seen[i].then(|| corner(&gray, layout.signature[i].0 + dx, layout.signature[i].1 + dy)))
            .collect();
        Reference { layout: index, dx, dy, corners }
    };
    let (fixed, glimpsed) = read_fixed(a, &gray);
    if let Some((index, seen)) = fixed {
        let layout = &a.layouts[index];
        let (dx, dy) = layout.origin.unwrap_or_default();
        let slots = (0..layout.signature.len())
            .map(|i| slot(layout, i, layout.signature[i].0 + dx, layout.signature[i].1 + dy, seen[i]))
            .collect();
        return Some((StashRead { tab: layout.name.clone(), method: "fixed", slots }, reference(index, dx, dy, &seen)));
    }
    // No stash cell where one always is: no stash (the search would cost ~0.5 s for nothing).
    if glimpsed < MIN_GLIMPSE { return None; }
    let cells = detect_cells(a, &gray);
    let found = identify_layout(&a.layouts, &cells)?;
    let layout = &a.layouts[found.layout];
    let seen: Vec<bool> = (0..layout.signature.len())
        .map(|i| {
            let (x, y) = (layout.signature[i].0 + found.dx, layout.signature[i].1 + found.dy);
            is_detected(&cells, x, y) || (frame_score_at(a, &gray, x, y) >= RECHECK_THRESHOLD && has_dark_margin(&gray, x, y))
        })
        .collect();
    let slots = (0..layout.signature.len())
        .map(|i| slot(layout, i, layout.signature[i].0 + found.dx, layout.signature[i].1 + found.dy, seen[i]))
        .collect();
    Some((StashRead { tab: layout.name.clone(), method: "search", slots }, reference(found.layout, found.dx, found.dy, &seen)))
}

/// Whether the tab read is still the one on screen, in a new capture of the game window (its
/// left part is enough). Its cells' frames must still be there, and the counts of those not
/// covered (a tooltip, the cursor) mostly unchanged: another tab of the same kind shows
/// other counts. Nothing is read; it's only compared.
#[cfg(test)]
pub fn still_there(reference: &Reference, image: &Image) -> bool {
    look(reference, image) == Look::Same
}

/// How the tab read looks now.
#[derive(Debug, PartialEq)]
pub enum Look {
    Same,
    /// Partly covered, or other counts: maybe a moment (a tooltip), maybe another tab.
    Changed,
    /// Hardly a cell of it left: the stash closed, or another kind of tab.
    Gone,
}

pub fn look(reference: &Reference, image: &Image) -> Look {
    let a = assets();
    let Some(layout) = a.layouts.get(reference.layout) else { return Look::Gone };
    let gray = to_gray(image);
    let (mut visible, mut changed) = (0, 0);
    for (i, &(rx, ry)) in layout.signature.iter().enumerate() {
        let (x, y) = (rx + reference.dx, ry + reference.dy);
        let size = layout.sizes.as_ref().map_or(92, |s| s[i]);
        if top_score(a, &gray, x, y, size) < RECHECK_THRESHOLD || !has_dark_margin(&gray, x, y) { continue; }
        visible += 1;
        if let Some(before) = &reference.corners[i] {
            let now = corner(&gray, x, y);
            if before.iter().zip(&now).any(|(b, n)| b.abs_diff(*n) > CORNER_CHANGE) { changed += 1; }
        }
    }
    let n = layout.signature.len();
    // A tooltip covers a part of the tab, rarely most of it.
    if visible * 10 < n { Look::Gone } else if visible * 10 >= n * 3 && changed * 10 < visible * 3 { Look::Same } else { Look::Changed }
}

/// How well the top of a frame of this size sits at (x, y), within FIXED_SLACK px. The price
/// tags drawn at the cells' bottom are in Windows' captures: the frame's bottom is left out.
fn top_score(a: &Assets, gray: &Gray, x: i32, y: i32, size: usize) -> f64 {
    let Some(t) = a.frames.iter().find(|f| f.size == size) else { return 0.0 };
    let slack = FIXED_SLACK;
    if x - slack < 0 || y - slack < 0 || x + slack + t.size as i32 > gray.width as i32 || y + slack + t.size as i32 > gray.height as i32 {
        return 0.0;
    }
    let limit = t.size * 3 / 5;
    let tt: f64 = t.ring.iter().filter(|r| r.1 < limit).map(|r| r.2 * r.2).sum();
    let mut best: f64 = 0.0;
    for py in y - slack..=y + slack {
        for px in x - slack..=x + slack {
            let base = py as usize * gray.width + px as usize;
            let (mut num, mut ii) = (0.0, 0.0);
            for &(dx, dy, tv, _) in t.ring.iter().filter(|r| r.1 < limit) {
                let v = gray.data[base + dy * gray.width + dx] as f64;
                num += v * tv;
                ii += v * v;
            }
            if ii > 0.0 { best = best.max(num / (ii * tt).sqrt()); }
        }
    }
    best
}

/// A block's change that counts as another count in the cell.
const CORNER_CHANGE: u8 = 40;

/// A cell's count corner, in 6 x 4 blocks of 7 x 7 px (at 1440 px).
fn corner(gray: &Gray, x: i32, y: i32) -> Vec<u8> {
    let mut out = Vec::with_capacity(24);
    for by in 0..4 {
        for bx in 0..6 {
            let (mut sum, mut n) = (0u32, 0u32);
            for yy in 0..7 {
                for xx in 0..7 {
                    let (px, py) = (x + 8 + bx * 7 + xx, y + 8 + by * 7 + yy);
                    if px >= 0 && py >= 0 && (px as usize) < gray.width && (py as usize) < gray.height {
                        sum += gray.data[py as usize * gray.width + px as usize] as u32;
                        n += 1;
                    }
                }
            }
            out.push(sum.checked_div(n).unwrap_or(0) as u8);
        }
    }
    out
}

/// Probe cells of one layout that must be seen for the panel to be searched: a tooltip over
/// a tab hides some, rarely all.
const MIN_GLIMPSE: usize = 2;

/// The layout clearly on screen where it always is, and which of its cells were seen; and the
/// most probe cells any layout had seen.
fn read_fixed(a: &Assets, gray: &Gray) -> (Option<(usize, Vec<bool>)>, usize) {
    let mut results: Vec<(usize, Vec<bool>, usize)> = Vec::new();
    let mut glimpsed = 0;
    for (index, layout) in a.layouts.iter().enumerate() {
        let (Some((ox, oy)), Some(sizes)) = (layout.origin, layout.sizes.as_ref()) else { continue };
        let visible = |i: usize| {
            let (x, y) = (layout.signature[i].0 + ox, layout.signature[i].1 + oy);
            cell_score(a, gray, x, y, sizes[i], FIXED_SLACK) >= RECHECK_THRESHOLD && has_dark_margin(gray, x, y)
        };
        let n = layout.signature.len();
        let mut seen: Vec<Option<bool>> = vec![None; n];
        // A few cells spread out first: most layouts are ruled out by them.
        let probe = PROBE_CELLS.min(n);
        let mut probe_hits = 0;
        for k in 0..probe {
            let i = k * n / probe;
            let v = visible(i);
            seen[i] = Some(v);
            if v { probe_hits += 1; }
        }
        glimpsed = glimpsed.max(probe_hits);
        if probe_hits * 2 < probe { continue; }
        let seen: Vec<bool> = (0..n).map(|i| seen[i].unwrap_or_else(|| visible(i))).collect();
        let hits = seen.iter().filter(|s| **s).count();
        if hits as f64 / n as f64 >= MIN_LAYOUT_SCORE {
            results.push((index, seen, hits));
        }
    }
    // The most cells seen wins: a smaller layout whose cells all lie in a bigger one on screen
    // matches fully too. Ties go to the layout with fewer cells unaccounted for.
    results.sort_by(|a, b| {
        b.2.cmp(&a.2).then_with(|| {
            let len = |r: &(usize, Vec<bool>, usize)| r.1.len() as f64;
            let (ra, rb) = (a.2 as f64 / len(a), b.2 as f64 / len(b));
            rb.partial_cmp(&ra).unwrap_or(std::cmp::Ordering::Equal)
        })
    });
    (results.into_iter().next().map(|(index, seen, _)| (index, seen)), glimpsed)
}

/// How well a frame of this size sits at (x, y), within `slack` px: the normalised
/// correlation over its ring, or over its ring without the top-left corner, the better one.
fn cell_score(a: &Assets, gray: &Gray, x: i32, y: i32, size: usize, slack: i32) -> f64 {
    let Some(t) = a.frames.iter().find(|f| f.size == size) else { return 0.0 };
    let (w, h) = (gray.width as i32, gray.height as i32);
    if x - slack < 0 || y - slack < 0 || x + slack + t.size as i32 > w || y + slack + t.size as i32 > h {
        return 0.0;
    }
    let mut best: f64 = 0.0;
    for py in y - slack..=y + slack {
        for px in x - slack..=x + slack {
            let base = py as usize * gray.width + px as usize;
            let (mut num, mut ii, mut num_c, mut ii_c) = (0.0, 0.0, 0.0, 0.0);
            for &(dx, dy, tv, corner) in &t.ring {
                let v = gray.data[base + dy * gray.width + dx] as f64;
                num += v * tv;
                ii += v * v;
                if corner {
                    num_c += v * tv;
                    ii_c += v * v;
                }
            }
            if ii > 0.0 { best = best.max(num / (ii * t.ring_tt).sqrt()); }
            let ii_n = ii - ii_c;
            if ii_n > 0.0 { best = best.max((num - num_c) / (ii_n * t.ring_tt_no_corner).sqrt()); }
        }
    }
    best
}

/// The best score of any frame style within RECHECK_SLACK px of (x, y).
fn frame_score_at(a: &Assets, gray: &Gray, x: i32, y: i32) -> f64 {
    a.frames.iter().map(|t| cell_score(a, gray, x, y, t.size, RECHECK_SLACK)).fold(0.0, f64::max)
}

/// The top left of every cell frame in the stash panel, row by row. The panel shrunk COARSE
/// times is searched first; each likely spot is then scored at full size.
fn detect_cells(a: &Assets, gray: &Gray) -> Vec<(i32, i32)> {
    let panel_w = gray.width.min(PANEL_WIDTH as usize);
    let top = GRID_TOP.min(gray.height);
    let bottom = GRID_BOTTOM.min(gray.height);
    if bottom <= top { return Vec::new(); }
    let (cw, ch) = (panel_w / COARSE, (bottom - top) / COARSE);
    let coarse = |x: usize, y: usize| {
        let mut s = 0u32;
        for yy in 0..COARSE {
            for xx in 0..COARSE {
                s += gray.data[(top + y * COARSE + yy) * gray.width + x * COARSE + xx] as u32;
            }
        }
        s as f64 / (COARSE * COARSE) as f64
    };
    let mut small = vec![0f64; cw * ch];
    for y in 0..ch {
        for x in 0..cw {
            small[y * cw + x] = coarse(x, y);
        }
    }
    let mut candidates: Vec<(f64, i32, i32, usize)> = Vec::new();
    for t in &a.frames {
        // The template shrunk the same way; its ring keeps only blocks wholly in the ring.
        let n = t.size / COARSE;
        let inner = |v: usize| v >= RING.div_ceil(COARSE) && v < (t.size - RING) / COARSE;
        let mut ring: Vec<(usize, usize, f64)> = Vec::new();
        for y in 0..n {
            for x in 0..n {
                if inner(x) && inner(y) { continue; }
                let mut s = 0u32;
                for yy in 0..COARSE {
                    for xx in 0..COARSE {
                        s += t.data[(y * COARSE + yy) * t.size + x * COARSE + xx] as u32;
                    }
                }
                ring.push((x, y, s as f64 / (COARSE * COARSE) as f64));
            }
        }
        let tt: f64 = ring.iter().map(|r| r.2 * r.2).sum();
        if cw < n || ch < n { continue; }
        let (rw, rh) = (cw - n + 1, ch - n + 1);
        let mut scores = vec![0f64; rw * rh];
        for y in 0..rh {
            for x in 0..rw {
                let (mut num, mut ii) = (0.0, 0.0);
                for &(dx, dy, tv) in &ring {
                    let v = small[(y + dy) * cw + x + dx];
                    num += v * tv;
                    ii += v * v;
                }
                if ii > 0.0 { scores[y * rw + x] = num / (ii * tt).sqrt(); }
            }
        }
        // Local peaks only, then scored at full size around them.
        for y in 0..rh {
            for x in 0..rw {
                let v = scores[y * rw + x];
                if v < COARSE_THRESHOLD { continue; }
                // A plateau (a flat area scores the same everywhere) gives one peak: its first.
                let peak = (y.saturating_sub(1)..=(y + 1).min(rh - 1)).all(|yy| {
                    (x.saturating_sub(1)..=(x + 1).min(rw - 1)).all(|xx| {
                        let o = scores[yy * rw + xx];
                        o < v || (o == v && (yy, xx) >= (y, x))
                    })
                });
                let (fx, fy) = ((x * COARSE) as i32, (top + y * COARSE) as i32);
                if !peak || !has_dark_margin(gray, fx, fy) { continue; }
                let mut best = (0.0, fx, fy);
                for py in fy - 2..=fy + COARSE as i32 + 1 {
                    for px in fx - 2..=fx + COARSE as i32 + 1 {
                        let s = cell_score_full_ring(t, gray, px, py);
                        if s > best.0 { best = (s, px, py); }
                    }
                }
                if best.0 >= CELL_THRESHOLD { candidates.push((best.0, best.1, best.2, t.size)); }
            }
        }
    }
    select_cells(gray, candidates)
}

/// Normalised correlation of the whole ring at one position (the search's score).
fn cell_score_full_ring(t: &Frame, gray: &Gray, x: i32, y: i32) -> f64 {
    if x < 0 || y < 0 || x as usize + t.size > gray.width || y as usize + t.size > gray.height { return 0.0; }
    let base = y as usize * gray.width + x as usize;
    let (mut num, mut ii) = (0.0, 0.0);
    for &(dx, dy, tv, _) in &t.ring {
        let v = gray.data[base + dy * gray.width + dx] as f64;
        num += v * tv;
        ii += v * v;
    }
    if ii > 0.0 { num / (ii * t.ring_tt).sqrt() } else { 0.0 }
}

/// Cells from the candidates: strongest first, none closer than 60% of the smaller frame to
/// one kept, and only where a dark margin lies inside the frame.
fn select_cells(gray: &Gray, mut candidates: Vec<(f64, i32, i32, usize)>) -> Vec<(i32, i32)> {
    candidates.sort_by(|a, b| b.0.partial_cmp(&a.0).unwrap_or(std::cmp::Ordering::Equal).then(b.1.cmp(&a.1)).then(b.2.cmp(&a.2)));
    let mut keep: Vec<(i32, i32, usize)> = Vec::new();
    for (_, x, y, s) in candidates {
        let clear = keep.iter().all(|&(kx, ky, ks)| (x - kx).abs().max((y - ky).abs()) > (s.min(ks) as f64 * 0.6).floor() as i32);
        if clear && has_dark_margin(gray, x, y) { keep.push((x, y, s)); }
    }
    keep.sort_by(|a, b| a.1.cmp(&b.1).then(a.0.cmp(&b.0)));
    keep.into_iter().map(|(x, y, _)| (x, y)).collect()
}

/// Real cells have a near-black margin just inside the frame; frame-like background art
/// doesn't. The 25th percentile, so an icon reaching into the margin doesn't matter.
fn has_dark_margin(gray: &Gray, x: i32, y: i32) -> bool {
    if x < 0 || y < 0 { return false; }
    let (x0, y0) = (x as usize + RING, y as usize + RING);
    let x1 = (x as usize + 73).min(gray.width);
    let y1 = (y as usize + 73).min(gray.height);
    if x1 < x0 + 20 || y1 < y0 + 20 { return false; }
    let (w, h) = (x1 - x0, y1 - y0);
    let mut hist = [0u32; 256];
    let mut n = 0usize;
    for cy in 0..h {
        let row = (y0 + cy) * gray.width + x0;
        if cy < 5 || cy >= h - 5 {
            for cx in 0..w { hist[gray.data[row + cx] as usize] += 1; }
            n += w;
        }
        for cx in 0..5 { hist[gray.data[row + cx] as usize] += 1; }
        for cx in w - 5..w { hist[gray.data[row + cx] as usize] += 1; }
        n += 10;
    }
    let idx = (n - 1) as f64 * 25.0 / 100.0;
    let at = |rank: usize| {
        let mut seen = 0usize;
        for (v, c) in hist.iter().enumerate() {
            seen += *c as usize;
            if seen > rank { return v as f64; }
        }
        255.0
    };
    let (lo, hi) = (at(idx.floor() as usize), at(idx.ceil() as usize));
    lo + (hi - lo) * (idx - idx.floor()) <= 20.0
}

struct LayoutMatch {
    layout: usize,
    recall: f64,
    precision: f64,
    dx: i32,
    dy: i32,
}

/// Every layout placed at its best on the cells found, best recall first.
fn rank_layouts(layouts: &[Layout], cells: &[(i32, i32)]) -> Vec<LayoutMatch> {
    if cells.is_empty() { return Vec::new(); }
    let tol = LAYOUT_TOLERANCE;
    let pad = tol + 1;
    let w = cells.iter().map(|c| c.0).max().unwrap_or(0) + pad * 2 + 1;
    let h = cells.iter().map(|c| c.1).max().unwrap_or(0) + pad * 2 + 1;
    let mut present = vec![0u8; (w * h) as usize];
    for &(x, y) in cells {
        for yy in y + pad - tol..=y + pad + tol {
            for xx in x + pad - tol..=x + pad + tol {
                if xx >= 0 && yy >= 0 && xx < w && yy < h { present[(yy * w + xx) as usize] = 1; }
            }
        }
    }
    let mut ranked = Vec::new();
    for (index, layout) in layouts.iter().enumerate() {
        let sig = &layout.signature;
        let (mut best_hit, mut best_dx, mut best_dy) = (-1i32, 0, 0);
        let mut tried = std::collections::HashSet::new();
        // Every layout cell anchored on every cell found: the match survives any cell hidden.
        for &(ax, ay) in cells {
            for &(ox, oy) in sig {
                let (dx, dy) = (ax - ox, ay - oy);
                if !tried.insert((dx, dy)) { continue; }
                let mut hit = 0;
                for &(rx, ry) in sig {
                    let (sx, sy) = (rx + dx + pad, ry + dy + pad);
                    if sx >= 0 && sx < w && sy >= 0 && sy < h { hit += present[(sy * w + sx) as usize] as i32; }
                }
                if hit > best_hit { (best_hit, best_dx, best_dy) = (hit, dx, dy); }
            }
        }
        // Centred on the median offset of the cells it matches: the anchor may be a few px off.
        let (mut rdx, mut rdy) = (Vec::new(), Vec::new());
        for &(rx, ry) in sig {
            if let Some(c) = cells.iter().find(|(cx, cy)| (rx + best_dx - cx).abs() <= tol && (ry + best_dy - cy).abs() <= tol) {
                rdx.push(c.0 - rx - best_dx);
                rdy.push(c.1 - ry - best_dy);
            }
        }
        best_dx += median(&mut rdx);
        best_dy += median(&mut rdy);
        let explained = cells
            .iter()
            .filter(|(cx, cy)| sig.iter().any(|(rx, ry)| (rx + best_dx - cx).abs() <= tol && (ry + best_dy - cy).abs() <= tol))
            .count();
        ranked.push(LayoutMatch {
            layout: index,
            recall: best_hit.max(0) as f64 / sig.len() as f64,
            precision: explained as f64 / cells.len() as f64,
            dx: best_dx,
            dy: best_dy,
        });
    }
    ranked.sort_by(|a, b| b.recall.partial_cmp(&a.recall).unwrap_or(std::cmp::Ordering::Equal));
    ranked
}

/// The open tab: a clear view needs MIN_LAYOUT_SCORE of its cells; a partly covered one is
/// taken when the layout explains nearly every cell seen and clearly beats every other.
fn identify_layout(layouts: &[Layout], cells: &[(i32, i32)]) -> Option<LayoutMatch> {
    let mut ranked = rank_layouts(layouts, cells).into_iter();
    let best = ranked.next()?;
    if best.recall >= MIN_LAYOUT_SCORE { return Some(best); }
    let margin = best.recall - ranked.next().map_or(0.0, |s| s.recall);
    (best.recall >= MIN_PARTIAL_SCORE && best.precision >= MIN_PARTIAL_PRECISION && margin >= MIN_PARTIAL_MARGIN).then_some(best)
}

fn is_detected(cells: &[(i32, i32)], x: i32, y: i32) -> bool {
    cells.iter().any(|(cx, cy)| (cx - x).abs() <= LAYOUT_TOLERANCE && (cy - y).abs() <= LAYOUT_TOLERANCE)
}

fn median(values: &mut [i32]) -> i32 {
    if values.is_empty() { return 0; }
    values.sort();
    values[values.len() / 2]
}

/// A cell's stack count, (x, y) its frame at 1440 px: (count, shown rounded). Count 0 is an
/// empty cell, None digits that couldn't be read.
fn read_count(a: &Assets, image: &Image, x: i32, y: i32, scale: f64, small: &mut small::Context) -> (Option<u32>, bool) {
    let rx = round((x + 8) as f64 * scale) as i32;
    let ry = round((y + 8) as f64 * scale) as i32;
    let rw = round(64.0 * scale) as i32;
    // Tall enough for the counts at the largest text size.
    let rh = round(34.0 * glyphs::MAX_TEXT_SCALE * scale) as i32;
    if scale < 1.0 {
        // Too small to cut the digits out cleanly: templates matched in place, at their size.
        return match small::read_count_at_template_size(image, rx, ry, rw, rh, scale, small) {
            Some(text) => parse_count(&text),
            None => (None, false),
        };
    }
    let found = glyphs::extract(image, rx, ry, rw, rh, scale, None);
    if found.is_empty() { return (Some(0), false); }
    let mut text = String::new();
    for g in found {
        match g {
            glyphs::Glyph::Point => text.push('.'),
            glyphs::Glyph::Digit(g) => {
                let best = a.digits.iter().map(|(d, t)| (d, glyphs::correlation(&g, t))).max_by(|x, y| x.1.partial_cmp(&y.1).unwrap_or(std::cmp::Ordering::Equal));
                match best {
                    Some((d, score)) if score >= 0.5 => text.push_str(d),
                    _ => return (None, false),
                }
            }
        }
    }
    parse_count(&text)
}

/// The count shown: "" an empty cell; "21.6K" is 21,600 to 21,699, "19K" 19,000 to 19,099.
fn parse_count(text: &str) -> (Option<u32>, bool) {
    if text.is_empty() { return (Some(0), false); }
    // A count is never drawn as "0" or with a leading zero: a misread.
    if text.starts_with('0') { return (None, false); }
    if let Some(k) = text.strip_suffix('K') {
        let (whole, tenth) = k.split_once('.').unwrap_or((k, ""));
        let digits = |s: &str| !s.is_empty() && s.bytes().all(|b| b.is_ascii_digit());
        if digits(whole) && (tenth.is_empty() || (tenth.len() == 1 && digits(tenth))) {
            let v: u32 = whole.parse().ok().map(|w: u32| w * 1000 + tenth.parse::<u32>().unwrap_or(0) * 100).unwrap_or(0);
            return (Some(v), true);
        }
        return (None, false);
    }
    if text.bytes().all(|b| b.is_ascii_digit()) { (text.parse().ok(), false) } else { (None, false) }
}

/// The stash panel (the left 900 px at 1440) in grey, resampled to 1440 px tall.
fn to_gray(image: &Image) -> Gray {
    let scale = image.height as f64 / REF_HEIGHT;
    let width = (round(PANEL_WIDTH * scale) as usize).min(image.width as usize);
    let height = image.height as usize;
    let mut data = vec![0u8; width * height];
    for y in 0..height {
        for x in 0..width {
            let j = (y * image.width as usize + x) * 4;
            let p = &image.pixels[j..j + 3];
            data[y * width + x] = round(0.114 * p[0] as f64 + 0.587 * p[1] as f64 + 0.299 * p[2] as f64) as u8;
        }
    }
    let gray = Gray { width, height, data };
    if image.height as f64 == REF_HEIGHT { return gray; }
    let (w, h) = (round(width as f64 / scale) as usize, REF_HEIGHT as usize);
    if scale < 1.0 { resize_linear(&gray, w, h) } else { resize_area(&gray, w, h) }
}

/// Bilinear resampling, pixel centres matched (OpenCV's INTER_LINEAR).
pub(crate) fn resize_linear(src: &Gray, w: usize, h: usize) -> Gray {
    let (sx, sy) = (src.width as f64 / w as f64, src.height as f64 / h as f64);
    let axis = |d: usize, s: f64, n: usize| {
        let f = ((d as f64 + 0.5) * s - 0.5).max(0.0);
        let i = (f.floor() as usize).min(n - 1);
        (i, (i + 1).min(n - 1), f - f.floor())
    };
    let cols: Vec<_> = (0..w).map(|x| axis(x, sx, src.width)).collect();
    let mut data = vec![0u8; w * h];
    for y in 0..h {
        let (y0, y1, fy) = axis(y, sy, src.height);
        for (x, &(x0, x1, fx)) in cols.iter().enumerate() {
            let p = |xx: usize, yy: usize| src.data[yy * src.width + xx] as f64;
            let top = p(x0, y0) * (1.0 - fx) + p(x1, y0) * fx;
            let bottom = p(x0, y1) * (1.0 - fx) + p(x1, y1) * fx;
            data[y * w + x] = round(top * (1.0 - fy) + bottom * fy).clamp(0.0, 255.0) as u8;
        }
    }
    Gray { width: w, height: h, data }
}

/// Area resampling (OpenCV's INTER_AREA): shrinking averages the pixels each one covers;
/// enlarging blends a pixel with the next only where a source pixel edge falls.
pub(crate) fn resize_area(src: &Gray, w: usize, h: usize) -> Gray {
    // As OpenCV: averaging only when both axes shrink, else the blend on both.
    let shrink = src.width >= w && src.height >= h;
    // Per axis: the source pixels each target pixel takes, with their weights.
    let weights = |n_src: usize, n_dst: usize| -> Vec<Vec<(usize, f64)>> {
        let scale = n_src as f64 / n_dst as f64;
        (0..n_dst)
            .map(|d| {
                if shrink {
                    let (from, to) = (d as f64 * scale, (d as f64 + 1.0) * scale);
                    let mut out = Vec::new();
                    let mut s = from.floor() as usize;
                    while (s as f64) < to && s < n_src {
                        let cover = (to.min(s as f64 + 1.0) - from.max(s as f64)).max(0.0);
                        if cover > 0.0 { out.push((s, cover / scale)); }
                        s += 1;
                    }
                    out
                } else {
                    let inv = n_dst as f64 / n_src as f64;
                    let s = (d as f64 * scale).floor() as usize;
                    let f = (d as f64 + 1.0) - (s as f64 + 1.0) * inv;
                    let f = if f <= 0.0 { 0.0 } else { f - f.floor() };
                    if s + 1 >= n_src || f == 0.0 { vec![(s.min(n_src - 1), 1.0)] } else { vec![(s, 1.0 - f), (s + 1, f)] }
                }
            })
            .collect()
    };
    let (wx, wy) = (weights(src.width, w), weights(src.height, h));
    let mut data = vec![0u8; w * h];
    for (y, ry) in wy.iter().enumerate() {
        for (x, rx) in wx.iter().enumerate() {
            let mut v = 0.0;
            for &(sy, fy) in ry {
                for &(sx, fx) in rx {
                    v += src.data[sy * src.width + sx] as f64 * fx * fy;
                }
            }
            data[y * w + x] = round(v).clamp(0.0, 255.0) as u8;
        }
    }
    Gray { width: w, height: h, data }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_counts_as_drawn() {
        assert_eq!(parse_count(""), (Some(0), false));
        assert_eq!(parse_count("241"), (Some(241), false));
        assert_eq!(parse_count("21.6K"), (Some(21600), true));
        assert_eq!(parse_count("19K"), (Some(19000), true));
        assert_eq!(parse_count("07"), (None, false));
        assert_eq!(parse_count("2.1"), (None, false));
        assert_eq!(parse_count("1.23K"), (None, false));
    }

    #[test]
    fn the_assets_load() {
        let a = assets();
        assert_eq!(a.layouts.len(), 13);
        assert!(a.layouts.iter().all(|l| l.origin.is_some() && l.sizes.as_ref().is_some_and(|s| s.len() == l.signature.len())));
        assert_eq!(a.frames.iter().map(|f| f.size).collect::<Vec<_>>(), vec![92, 85, 154]);
        assert_eq!(a.digits.len(), 11);
        assert!(a.digits.iter().all(|(_, t)| t.len() == glyphs::DIGIT_W * glyphs::DIGIT_H));
        assert!(small::sets(1.0).len() == 3);
    }

    #[test]
    fn area_resampling_averages_and_keeps_flat_areas() {
        let src = Gray { width: 4, height: 2, data: vec![0, 100, 200, 200, 0, 100, 200, 200] };
        assert_eq!(resize_area(&src, 2, 1).data, vec![50, 200]);
        let flat = Gray { width: 3, height: 3, data: vec![77; 9] };
        assert!(resize_area(&flat, 7, 7).data.iter().all(|v| *v == 77));
        assert!(resize_linear(&flat, 5, 4).data.iter().all(|v| *v == 77));
    }

    #[test]
    fn nothing_on_a_blank_screen() {
        let image = Image { width: 1280, height: 720, pixels: vec![30; 1280 * 720 * 4] };
        assert!(read(&image).is_none());
    }

    /// The fork's sample screenshots, converted to raw BGRA ("W H\n" then the pixels), with
    /// its expected reads: STASH_SAMPLES=dir holding raw/ and expected/.
    #[test]
    #[ignore]
    fn reads_the_sample_screenshots() {
        let dir = std::path::PathBuf::from(std::env::var("STASH_SAMPLES").expect("STASH_SAMPLES"));
        let filter = std::env::var("STASH_FILTER").unwrap_or_default();
        let mut failures = 0;
        let mut files = Vec::new();
        for res in std::fs::read_dir(dir.join("raw")).unwrap() {
            for f in std::fs::read_dir(res.unwrap().path()).unwrap() {
                files.push(f.unwrap().path());
            }
        }
        files.sort();
        for path in files {
            if !path.to_string_lossy().contains(&filter) { continue; }
            let bytes = std::fs::read(&path).unwrap();
            let nl = bytes.iter().position(|b| *b == b'\n').unwrap();
            let header = std::str::from_utf8(&bytes[..nl]).unwrap();
            let (w, h) = header.split_once(' ').unwrap();
            let image = Image { width: w.parse().unwrap(), height: h.parse().unwrap(), pixels: bytes[nl + 1..].to_vec() };
            let rel = path.strip_prefix(dir.join("raw")).unwrap().with_extension("json");
            let want: serde_json::Value = serde_json::from_slice(&std::fs::read(dir.join("expected").join(&rel)).unwrap()).unwrap();
            let started = std::time::Instant::now();
            let got = read(&image).map(|(read, reference)| {
                // The read's own picture: still there.
                assert!(still_there(&reference, &image), "{} not still there", path.display());
                read
            });
            let ms = started.elapsed().as_millis();
            let mut errors = Vec::new();
            let tab = got.as_ref().map(|g| g.tab.clone());
            if want["tab"].as_str().map(String::from) != tab { errors.push(format!("tab: want {}, got {:?}", want["tab"], tab)); }
            if let Some(got) = &got {
                for s in &got.slots {
                    let g = if s.unreadable { serde_json::json!("unreadable") } else if let Some(c) = s.count { if s.approx { serde_json::json!(format!("~{c}")) } else { serde_json::json!(c) } } else { serde_json::Value::Null };
                    let w = &want["slots"][&s.key];
                    if *w != g { errors.push(format!("slot {}: want {w}, got {g}", s.key)); }
                }
            }
            let method = got.as_ref().map_or("-", |g| g.method);
            println!("{} {} ({method}, want {}) {ms} ms{}", if errors.is_empty() { "ok  " } else { "FAIL" }, rel.display(), want["method"], if errors.is_empty() { String::new() } else { format!(": {}", errors.join("; ")) });
            if !errors.is_empty() { failures += 1; }
        }
        assert_eq!(failures, 0);
    }

    /// Each sample's look against the others': only the same picture is still there.
    #[test]
    #[ignore]
    fn another_tab_is_not_still_there() {
        let dir = std::path::PathBuf::from(std::env::var("STASH_SAMPLES").expect("STASH_SAMPLES")).join("raw/2560x1440");
        let load = |name: &str| {
            let bytes = std::fs::read(dir.join(format!("{name}.bgra"))).unwrap();
            let nl = bytes.iter().position(|b| *b == b'\n').unwrap();
            let (w, h) = std::str::from_utf8(&bytes[..nl]).unwrap().split_once(' ').unwrap();
            Image { width: w.parse().unwrap(), height: h.parse().unwrap(), pixels: bytes[nl + 1..].to_vec() }
        };
        let names = ["stash_clean", "currency_art_near_count", "currency_text_large", "essence", "runes", "runes_part2", "ritual", "expedition", "expedition_decimal"];
        let images: Vec<Image> = names.iter().map(|n| load(n)).collect();
        let refs: Vec<Reference> = images.iter().map(|i| read(i).unwrap().1).collect();
        for (i, r) in refs.iter().enumerate() {
            let there: Vec<&str> = images.iter().enumerate().filter(|(_, img)| still_there(r, img)).map(|(j, _)| names[j]).collect();
            println!("{} still there in: {there:?}", names[i]);
        }
        let blank = Image { width: 2560, height: 1440, pixels: vec![20; 2560 * 1440 * 4] };
        assert!(refs.iter().all(|r| look(r, &blank) == Look::Gone));
    }
}
