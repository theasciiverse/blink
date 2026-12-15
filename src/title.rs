//! The end title (shots.build_title), on its own black set far from the
//! room: "blink" typed letter by letter behind the film's block cursor,
//! then "a Compilm film" and the film's credit line. Restaged for the
//! terminal: the set is laid out in the viewer's own cells, seen square on
//! at exactly 1:1, so the two small lines print as real characters and the
//! title's letters are drawn large from the same font, made bold as a
//! terminal does it (the film's are bold; the atlas has only the regular).
//! Kept below the glow, so they stay crisp, as the film's are.
//!
//! Added for Asciiverse (David): at the bottom, "brought to a terminal near
//! you by the" over Asciiverse's wordmark (av's header, the website's),
//! fading in as the rest fades out, in a short tail after the film's end
//! (`timeline::TAIL`).

use crate::timeline as tl;
use cine::font::Atlas;
use cine::tag;
use cine::trace::{Mat, Shape, Surf, World};
use glam::Vec3;
use std::sync::Arc;

/// Where the set is, and one cell's width there.
pub const O: Vec3 = Vec3::new(1000.0, 0.0, 0.0);
pub const CW: f32 = 0.01;
pub const LENS: f32 = 50.0;

pub const WORD: &str = "blink";
pub const SUB: &str = "a Compilm film";
pub const BY: &str = "made entirely in code by Claude Opus 5.5";
pub const BROUGHT: &str = "brought to a terminal near you by the";
/// Asciiverse's wordmark, hand-lettered in half blocks: av's `LOGO`
/// (`av/src/ui.rs`), as on the website. Each character is two pixels, top
/// and bottom, so it is 33 by 4; drawn a pixel to a dot pair, it resolves
/// to these very characters.
const LOGO: [&str; 2] = ["▄▀█ █▀ █▀▀ █ █ █ █ █▀▀ █▀█ █▀ █▀▀", "█▀█ ▄█ █▄▄ █ █ ▀▄▀ ██▄ █▀▄ ▄█ ██▄"];
const LOGO_W: usize = 33;
/// The wordmark's pixels, columns of four (top to bottom) as bits.
fn logo_columns() -> [u32; LOGO_W] {
    let mut cols = [0u32; LOGO_W];
    for (r, line) in LOGO.iter().enumerate() {
        for (x, c) in line.chars().enumerate() {
            let (top, bottom) = match c {
                '█' => (true, true),
                '▀' => (true, false),
                '▄' => (false, true),
                _ => (false, false),
            };
            cols[x] |= (top as u32) << (2 * r) | (bottom as u32) << (2 * r + 1);
        }
    }
    cols
}

/// av's logo_color: green to amber across the wordmark (green-hi, green
/// at 45%, amber), in sRGB.
fn logo_srgb(x: usize) -> [u8; 3] {
    let stops = [(0.0, [0x7f, 0xdc, 0x5e]), (0.45, [0x5f, 0xbf, 0x45]), (1.0, [0xff, 0xb0, 0x00])];
    let t = x as f32 / (LOGO_W - 1) as f32;
    let k = if t <= stops[1].0 { 0 } else { 1 };
    let ((t0, a), (t1, b)) = (stops[k], stops[k + 1]);
    let u = ((t - t0) / (t1 - t0)).clamp(0.0, 1.0);
    [0, 1, 2].map(|i| (a[i] as f32 + (b[i] as f32 - a[i] as f32) * u).round() as u8)
}

/// The light that `cine::display` at `exposure` shows as `c`: the picture's
/// tone curve and sRGB, solved backwards, so the wordmark prints in its
/// own colours.
fn emission_for(c: [u8; 3], exposure: f32) -> Vec3 {
    let curve = |x: f32| ((x * (2.51 * x + 0.03)) / (x * (2.43 * x + 0.59) + 0.14)).clamp(0.0, 1.0);
    let ch = |v: u8| {
        let s = v as f32 / 255.0;
        let lin = if s <= 0.04045 { s / 12.92 } else { ((s + 0.055) / 1.055).powf(2.4) };
        let (mut lo, mut hi) = (0.0f32, 7.3f32);
        for _ in 0..40 {
            let mid = (lo + hi) / 2.0;
            if curve(mid) < lin { lo = mid } else { hi = mid }
        }
        hi / exposure
    };
    Vec3::new(ch(c[0]), ch(c[1]), ch(c[2]))
}

/// How far over the bold copy of each letter is drawn, in letter widths.
const BOLD: f32 = 0.06;
const TIMES: [f32; 5] = [79.35, 79.52, 79.67, 79.86, 80.02];

/// Texture id in `textures.wgsl`.
pub const GPU_TITLE: u32 = 9;

/// The layout on a grid of `cols` by `rows`, in cells: the letters' advance,
/// their left edge, the baseline, the two lines' rows, the last line's, and
/// the wordmark's left edge and top row.
pub struct Layout {
    pub a: f32,
    pub left: f32,
    pub base: f32,
    pub r1: f32,
    pub r2: f32,
    pub r3: f32,
    pub logo_x: f32,
    pub logo_y: f32,
}

pub fn layout(cols: f32, rows: f32) -> Layout {
    // the film's proportions: each letter 0.11 of the width, which here is
    // its height in rows too (a cell is twice as tall as it is wide)
    let a = (0.111 * cols).round().min((rows * 0.42).floor()).max(3.0);
    let left = (cols / 2.0 - 3.0 * a).floor();
    let base = (rows / 2.0 - 0.0625 * a).round();
    let r2 = (base + 0.73 * a).round().max(base + 2.0);
    // the wordmark on the last two rows but one, the line a row above it
    let logo_y = (rows - 3.0).max(r2 + 3.0);
    let logo_x = ((cols - LOGO_W as f32) / 2.0).floor();
    Layout { a, left, base, r1: (base + 0.51 * a).round().max(base + 1.0), r2, r3: logo_y - 2.0, logo_x, logo_y }
}

struct State {
    glow: [f32; 5],
    block: f32,
    block_k: f32,
    sub: f32,
    by: f32,
    brought: f32,
}

fn state(tt: f32) -> State {
    let fade_out = 1.0 - tl::inv(82.6, 83.6, tt);
    let glow = TIMES.map(|x| if tt >= x { fade_out } else { 0.0 });
    let k = TIMES.iter().filter(|&&x| tt >= x).count();
    let last = if k > 0 { TIMES[k - 1] } else { 78.9 };
    let since = tt - last;
    let mut on = if since < 0.5 { 1.0 } else if (since - 0.5) % 1.0 < 0.5 { 0.0 } else { 1.0 };
    if tt < 78.95 {
        on = 0.0;
    }
    on *= 1.0 - tl::smooth(tl::inv(82.8, 83.6, tt));
    let env = |a: f32, b: f32| tl::inv(a, b, tt) * (1.0 - tl::inv(82.9, 83.6, tt));
    // ours: in as the film's credits go, a moment alone, then black
    let brought = tl::smooth(tl::inv(83.2, 83.9, tt)) * (1.0 - tl::smooth(tl::inv(85.8, 86.6, tt)));
    State { glow, block: on, block_k: k as f32, sub: env(80.4, 81.1), by: env(81.0, 81.7), brought }
}

/// A letter of the title, bold: the glyph and a copy a little to its right.
fn bold(font: &Atlas, ch: char, u: f32, v: f32) -> f32 {
    let c = font.cov(ch, u, v);
    if u >= BOLD { c.max(font.cov(ch, u - BOLD, v)) } else { c }
}

/// What the set shows at a point (x across, z up, in cells from the
/// grid's top-left).
fn surface(font: &Atlas, l: &Layout, st: &State, logo: &Logo, cols: f32, colf: f32, rowf: f32) -> (Vec3, u32, u8) {
    // half: the film's exposure doubles it to just white, so fades show
    // from their start and nothing reaches the glow
    let white = Vec3::new(0.95, 0.96, 1.0) * 0.5;
    let grey = Vec3::new(0.35, 0.40, 0.55);
    let amber = Vec3::new(1.0, 0.70, 0.25) * 0.8;
    let mint = Vec3::new(0.80, 1.0, 0.92) * 0.5;
    let mut emit = Vec3::ZERO;
    // the block cursor after the last letter typed
    let bx0 = l.left + st.block_k * l.a;
    let (bc, bh) = (l.base - 0.3 * l.a, 0.42 * l.a);
    if st.block > 0.0 && colf >= bx0 + 0.04 * l.a && colf < bx0 + 0.96 * l.a && (rowf - bc).abs() < bh {
        return (mint * st.block, 0, tag::SCENE);
    }
    // the title's letters, drawn large
    let top = l.base - 0.8 * l.a;
    let u = (colf - l.left) / l.a;
    let v = (rowf - top) / l.a;
    if u >= 0.0 && u < 5.0 && (0.0..1.0).contains(&v) {
        let i = u.floor() as usize;
        let ch = WORD.as_bytes()[i] as char;
        emit += white * st.glow[i] * bold(font, ch, u - u.floor(), v);
    }
    // Asciiverse's wordmark, a pixel to a column and half a row
    if st.brought > 0.0 && rowf >= l.logo_y && rowf < l.logo_y + 2.0 && colf >= l.logo_x && colf < l.logo_x + LOGO_W as f32 {
        let x = (colf - l.logo_x) as usize;
        let y = ((rowf - l.logo_y) * 2.0) as u32;
        if logo.cols[x] >> y & 1 == 1 {
            return (logo.emit[x] * st.brought, 0, tag::SCENE);
        }
        return (Vec3::ZERO, 0, tag::SCENE);
    }
    // the lines, a character to a cell
    for (row, text, a, accent) in [(l.r1, SUB, st.sub, (0, 0)), (l.r2, BY, st.by, (0, 0)), (l.r3, BROUGHT, st.brought, (0, 0))] {
        if a <= 0.0 || rowf < row || rowf >= row + 1.0 {
            continue;
        }
        let start = ((cols - text.len() as f32) / 2.0).floor();
        let c = colf - start;
        if c >= 0.0 && (c as usize) < text.len() {
            let i = c as usize;
            let ch = text.as_bytes()[i] as char;
            let cov = font.cov(ch, c - c.floor(), rowf - row);
            let col = if (accent.0..accent.1).contains(&i) { amber } else { grey };
            if ch != ' ' {
                return (emit + col * a * cov, ch as u32, if cov > 0.3 { tag::TEXT } else { tag::SCREEN });
            }
        }
    }
    (emit, 0, tag::SCENE)
}

/// The wordmark's pixels and each column's light.
struct Logo {
    cols: [u32; LOGO_W],
    emit: [Vec3; LOGO_W],
}

/// Adds the title set for a grid of `cols` by `rows` at film time `tt`.
pub fn add(w: &mut World, tt: f32, cols: f32, rows: f32, font: &Arc<Atlas>) {
    let l = layout(cols, rows);
    let st = state(tt);
    let exposure = crate::BASE_EXPOSURE; // S18 is at 0 stops
    let logo = Logo { cols: logo_columns(), emit: std::array::from_fn(|x| emission_for(logo_srgb(x), exposure)) };
    // under the glow, which would smear it (cine::focus: linear luminance over 1.2)
    debug_assert!(logo.emit.iter().all(|e| e.dot(Vec3::new(0.2126, 0.7152, 0.0722)) < 1.2));
    let mut m = Mat::emissive([0.0; 3]);
    m.gpu_tex = (GPU_TITLE, w.film_data.len() as u32);
    w.film_data.extend([O.x, O.z, CW, cols, rows, l.a, l.left, l.base, l.r1, l.r2, l.r3]);
    w.film_data.extend([l.logo_x, l.logo_y]);
    for x in 0..LOGO_W {
        w.film_data.extend([logo.cols[x] as f32, logo.emit[x].x, logo.emit[x].y, logo.emit[x].z]);
    }
    w.film_data.extend(st.glow);
    w.film_data.extend([st.block, st.block_k, st.sub, st.by, st.brought]);
    for (text, accent) in [(SUB, (0, 0)), (BY, (0, 0)), (BROUGHT, (0, 0))] {
        w.film_data.extend([text.len() as f32, accent.0 as f32, accent.1 as f32]);
        w.film_data.extend(text.chars().map(|c| c as u32 as f32));
    }
    let font = font.clone();
    m.tex = Some(Box::new(move |p: Vec3, _, _, _| {
        let colf = (p.x - O.x) / CW + cols / 2.0;
        let rowf = (O.z - p.z) / (2.0 * CW) + rows / 2.0;
        let (emit, glyph, tg) = surface(&font, &l, &st, &logo, cols, colf, rowf);
        Surf { albedo: Vec3::ZERO, emit, glyph, tag: Some(tg) }
    }));
    let m = w.mat(m);
    let (hw, hh) = ((cols + 4.0) * CW / 2.0, (rows + 4.0) * CW);
    w.add_unshadowed(Shape::Quad { c: O, ex: Vec3::X * hw, ey: Vec3::Z * hh }, m, tag::SCREEN);
}
