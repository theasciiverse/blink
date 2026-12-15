//! The end title (shots.build_title), on its own black set far from the
//! room: "blink" typed letter by letter behind the film's block cursor,
//! then "a Compilm film" and the film's credit line. Restaged for the
//! terminal: the set is laid out in the viewer's own cells, seen square on
//! at exactly 1:1, so the two small lines print as real characters and the
//! title's letters are drawn large from the same font.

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
const TIMES: [f32; 5] = [79.35, 79.52, 79.67, 79.86, 80.02];

/// Texture id in `textures.wgsl`.
pub const GPU_TITLE: u32 = 9;

/// The layout on a grid of `cols` by `rows`, in cells: the letters' advance,
/// their left edge, the baseline, and the two lines' rows.
pub struct Layout {
    pub a: f32,
    pub left: f32,
    pub base: f32,
    pub r1: f32,
    pub r2: f32,
}

pub fn layout(cols: f32, rows: f32) -> Layout {
    // the film's proportions: each letter 0.11 of the width, which here is
    // its height in rows too (a cell is twice as tall as it is wide)
    let a = (0.111 * cols).round().min((rows * 0.42).floor()).max(3.0);
    let left = (cols / 2.0 - 3.0 * a).floor();
    let base = (rows / 2.0 - 0.0625 * a).round();
    Layout { a, left, base, r1: (base + 0.51 * a).round().max(base + 1.0), r2: (base + 0.73 * a).round().max(base + 2.0) }
}

struct State {
    glow: [f32; 5],
    block: f32,
    block_k: f32,
    sub: f32,
    by: f32,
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
    State { glow, block: on, block_k: k as f32, sub: env(80.4, 81.1), by: env(81.0, 81.7) }
}

/// What the set shows at a point (x across, z up, in cells from the
/// grid's top-left).
fn surface(font: &Atlas, l: &Layout, st: &State, cols: f32, colf: f32, rowf: f32) -> (Vec3, u32, u8) {
    let white = Vec3::new(0.95, 0.96, 1.0) * 2.2;
    let grey = Vec3::new(0.35, 0.40, 0.55) * 1.0;
    let mint = Vec3::new(0.80, 1.0, 0.92) * 6.0;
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
        emit += white * st.glow[i] * font.cov(ch, u - u.floor(), v);
    }
    // the two lines, a character to a cell
    for (row, text, a) in [(l.r1, SUB, st.sub), (l.r2, BY, st.by)] {
        if a <= 0.0 || rowf < row || rowf >= row + 1.0 {
            continue;
        }
        let start = ((cols - text.len() as f32) / 2.0).floor();
        let c = colf - start;
        if c >= 0.0 && (c as usize) < text.len() {
            let ch = text.as_bytes()[c as usize] as char;
            let cov = font.cov(ch, c - c.floor(), rowf - row);
            if ch != ' ' {
                return (emit + grey * a * cov, ch as u32, if cov > 0.3 { tag::TEXT } else { tag::SCREEN });
            }
        }
    }
    (emit, 0, tag::SCENE)
}

/// Adds the title set for a grid of `cols` by `rows` at film time `tt`.
pub fn add(w: &mut World, tt: f32, cols: f32, rows: f32, font: &Arc<Atlas>) {
    let l = layout(cols, rows);
    let st = state(tt);
    let mut m = Mat::emissive([0.0; 3]);
    m.gpu_tex = (GPU_TITLE, w.film_data.len() as u32);
    w.film_data.extend([O.x, O.z, CW, cols, rows, l.a, l.left, l.base, l.r1, l.r2]);
    w.film_data.extend(st.glow);
    w.film_data.extend([st.block, st.block_k, st.sub, st.by]);
    for text in [SUB, BY] {
        w.film_data.push(text.len() as f32);
        w.film_data.extend(text.chars().map(|c| c as u32 as f32));
    }
    let font = font.clone();
    m.tex = Some(Box::new(move |p: Vec3, _, _, _| {
        let colf = (p.x - O.x) / CW + cols / 2.0;
        let rowf = (O.z - p.z) / (2.0 * CW) + rows / 2.0;
        let (emit, glyph, tg) = surface(&font, &l, &st, cols, colf, rowf);
        Surf { albedo: Vec3::ZERO, emit, glyph, tag: Some(tg) }
    }));
    let m = w.mat(m);
    let (hw, hh) = ((cols + 4.0) * CW / 2.0, (rows + 4.0) * CW);
    w.add_unshadowed(Shape::Quad { c: O, ex: Vec3::X * hw, ey: Vec3::Z * hh }, m, tag::SCREEN);
}
