//! Blitter lab for blink: a PNG frame in, character cells out, with each of
//! the six blitters from terminal-ascii-city (blit.rs, MIT, Christopher Davis),
//! adapted to write cells instead of a ratatui buffer.
//!
//!   blit-lab FRAME.png COLS ROWS BLITTER OUT_STEM [--lift=EV]
//!
//! Writes OUT_STEM.ans (24-bit ANSI, `cat` it in a terminal) and OUT_STEM.cells
//! (one cell per line: kind mask codepoint fg bg) for the PNG previewer.

mod glyphs;
mod octants;

use glyphs::GLYPHS;
use image::imageops::FilterType;
use octants::OCTANTS;
use std::fmt::Write as _;

#[derive(Clone, Copy, PartialEq)]
enum B { Octant, Sextant, Quadrant, Half, Braille, Ascii }

impl B {
    fn parse(s: &str) -> B {
        match s {
            "octant" => B::Octant, "sextant" => B::Sextant, "quadrant" => B::Quadrant,
            "half" => B::Half, "braille" => B::Braille, _ => B::Ascii,
        }
    }
    fn geometry(self) -> (usize, usize) {
        match self {
            B::Octant | B::Braille | B::Ascii => (2, 4),
            B::Sextant => (2, 3),
            B::Quadrant => (2, 2),
            B::Half => (1, 2),
        }
    }
}

fn sextant(mask: u32) -> char {
    match mask {
        0 => ' ', 63 => '\u{2588}', 21 => '\u{258C}', 42 => '\u{2590}',
        m => {
            let mut i = m - 1;
            if m > 21 { i -= 1; }
            if m > 42 { i -= 1; }
            char::from_u32(0x1FB00 + i).unwrap_or('?')
        }
    }
}

fn quadrant(mask: u32) -> char {
    const Q: [char; 16] = [' ', '\u{2598}', '\u{259D}', '\u{2580}', '\u{2596}', '\u{258C}', '\u{259E}', '\u{259B}', '\u{2597}', '\u{259A}', '\u{2590}', '\u{259C}', '\u{2584}', '\u{2599}', '\u{259F}', '\u{2588}'];
    Q[mask as usize]
}

const BRAILLE_BIT: [[u32; 2]; 4] = [[0x01, 0x08], [0x02, 0x10], [0x04, 0x20], [0x40, 0x80]];

fn luma(c: [u8; 3]) -> f32 { 0.299 * c[0] as f32 + 0.587 * c[1] as f32 + 0.114 * c[2] as f32 }
fn lumaf(c: [f32; 3]) -> f32 { 0.299 * c[0] + 0.587 * c[1] + 0.114 * c[2] }

fn two_colour(px: &[[u8; 3]]) -> (u32, [f32; 3], [f32; 3]) {
    let n = px.len();
    let mut tot = [0f32; 3];
    for p in px { for k in 0..3 { tot[k] += p[k] as f32; } }
    let score_of = |m: u32| {
        let mut s = [0f32; 3];
        let mut c = 0usize;
        for (i, p) in px.iter().enumerate() {
            if m >> i & 1 == 1 { for k in 0..3 { s[k] += p[k] as f32; } c += 1; }
        }
        let rest = n - c;
        let mut score = 0.0;
        if c > 0 { score += (s[0] * s[0] * 0.3 + s[1] * s[1] * 0.59 + s[2] * s[2] * 0.11) / c as f32; }
        if rest > 0 {
            let r = [tot[0] - s[0], tot[1] - s[1], tot[2] - s[2]];
            score += (r[0] * r[0] * 0.3 + r[1] * r[1] * 0.59 + r[2] * r[2] * 0.11) / rest as f32;
        }
        score
    };
    let mut best = (0u32, -1f32);
    if n <= 4 {
        for m in 0..(1u32 << (n - 1)) { let sc = score_of(m); if sc > best.1 { best = (m, sc); } }
    } else {
        let mut order: Vec<(f32, u8)> = px.iter().enumerate().map(|(i, p)| (luma(*p), i as u8)).collect();
        order.sort_by(|a, b| b.0.partial_cmp(&a.0).unwrap());
        let mut m = 0u32;
        for k in 0..n - 1 {
            m |= 1 << order[k].1;
            let sc = score_of(m);
            if sc > best.1 { best = (m, sc); }
        }
    }
    let m = best.0;
    let (mut a, mut b) = ([0f32; 3], [0f32; 3]);
    let (mut na, mut nb) = (0f32, 0f32);
    for (i, p) in px.iter().enumerate() {
        if m >> i & 1 == 1 { for k in 0..3 { a[k] += p[k] as f32; } na += 1.0; } else { for k in 0..3 { b[k] += p[k] as f32; } nb += 1.0; }
    }
    for k in 0..3 { if na > 0.0 { a[k] /= na; } if nb > 0.0 { b[k] /= nb; } }
    if na == 0.0 { a = b; }
    if nb == 0.0 { b = a; }
    let full = (1u32 << n) - 1;
    if lumaf(a) < lumaf(b) { (full & !m, b, a) } else { (m, a, b) }
}

const BAYER: [[f32; 2]; 4] = [[0.0, 0.5], [0.75, 0.25], [0.1875, 0.6875], [0.9375, 0.4375]];
const ASCII_ART: &str = " .,:;'\"-_=+*~^/\\|()[]<>!#%@";

fn c8(c: [f32; 3]) -> [u8; 3] { [c[0].clamp(0.0, 255.0) as u8, c[1].clamp(0.0, 255.0) as u8, c[2].clamp(0.0, 255.0) as u8] }

/// (char, mask, fg, bg)
type Cell = (char, u32, [u8; 3], [u8; 3]);

fn cell_of(cell: &[[u8; 3]], b: B) -> Cell {
    match b {
        B::Half => ('\u{2580}', 1, cell[0], cell[1]),
        B::Quadrant | B::Sextant | B::Octant => {
            let (m, fg, bg) = two_colour(cell);
            let ch = match b { B::Quadrant => quadrant(m), B::Sextant => sextant(m), _ => OCTANTS[m as usize] };
            (ch, m, c8(fg), c8(bg))
        }
        B::Braille => {
            let (m, fg, bg) = two_colour(cell);
            let (la, lb) = (lumaf(fg), lumaf(bg));
            let mut bits = 0u32;
            let (fgc, bgc);
            if la - lb > 24.0 {
                for i in 0..8 { if m >> i & 1 == 1 { bits |= BRAILLE_BIT[i / 2][i % 2]; } }
                fgc = fg;
                bgc = [bg[0] * 0.55, bg[1] * 0.55, bg[2] * 0.55];
            } else {
                let mut mean = [0f32; 3];
                for p in cell { for k in 0..3 { mean[k] += p[k] as f32 / 8.0; } }
                let l = lumaf(mean) / 255.0;
                let level = (l * 1.6).min(1.0);
                for i in 0..8 { if BAYER[i / 2][i % 2] < level { bits |= BRAILLE_BIT[i / 2][i % 2]; } }
                let boost = if l > 0.0 { (0.85 / l.max(0.05)).min(2.5) } else { 1.0 };
                fgc = [mean[0] * boost, mean[1] * boost, mean[2] * boost];
                bgc = [mean[0] * 0.4, mean[1] * 0.4, mean[2] * 0.4];
            }
            (char::from_u32(0x2800 + bits).unwrap_or(' '), bits, c8(fgc), c8(bgc))
        }
        B::Ascii => ascii_cell(cell),
    }
}

fn font_profile() -> [f32; 8] {
    let mut p = [0f32; 8];
    for (_, cov) in GLYPHS.iter().filter(|(c, _)| ASCII_ART.contains(*c)) { for i in 0..8 { p[i] += cov[i] as f32; } }
    let mean = p.iter().sum::<f32>() / 8.0;
    for v in &mut p { *v = (*v / mean.max(1e-6)).max(0.15); }
    p
}

fn ascii_cell(px: &[[u8; 3]]) -> Cell {
    let n = px.len() as f32;
    let (mut mean, mut mx) = ([0f32; 3], [0f32; 3]);
    let mut lmax: f32 = -1.0;
    let mut lum = [0f32; 8];
    for (i, p) in px.iter().enumerate() {
        let l = luma(*p) / 255.0;
        lum[i] = l;
        if l > lmax { lmax = l; mx = [p[0] as f32, p[1] as f32, p[2] as f32]; }
        for k in 0..3 { mean[k] += p[k] as f32 / n; }
    }
    let lm = lumaf(mean) / 255.0;
    let lmin = lum[..px.len()].iter().copied().fold(1.0f32, f32::min);
    let flat = 1.0 - ((lmax - lmin) / 0.12).clamp(0.0, 1.0);
    let dens = (0.03 + 0.2 * lm.powf(0.85)) * (1.0 - 0.55 * flat);
    let mut target = [0f32; 8];
    for i in 0..px.len() { target[i] = (dens + (lum[i] - lm) * 0.9).clamp(0.0, 0.62); }
    let prof = font_profile();
    let mut best = (' ', f32::INFINITY);
    for (ch, cov) in GLYPHS.iter().filter(|(c, _)| ASCII_ART.contains(*c)) {
        let mut e = 0.0;
        for i in 0..8 { let d = cov[i] as f32 / 255.0 * 0.62 - target[i] * prof[i]; e += d * d; }
        if e < best.1 { best = (*ch, e); }
    }
    let peak = mx[0].max(mx[1]).max(mx[2]).max(1.0);
    let lift = (250.0 / peak).min(1.8);
    let lift = lift + (1.2f32.min(lift) - lift) * flat;
    let fg = [mx[0] * lift, mx[1] * lift, mx[2] * lift];
    let k = 0.38 + 0.37 * flat;
    (best.0, 0, c8(fg), c8([mean[0] * k, mean[1] * k, mean[2] * k]))
}

fn to_lin(c: u8) -> f32 { let c = c as f32 / 255.0; if c <= 0.04045 { c / 12.92 } else { ((c + 0.055) / 1.055).powf(2.4) } }
fn to_srgb(l: f32) -> u8 { let l = l.clamp(0.0, 1.0); let c = if l <= 0.0031308 { l * 12.92 } else { 1.055 * l.powf(1.0 / 2.4) - 0.055 }; (c * 255.0 + 0.5) as u8 }

fn main() {
    let a: Vec<String> = std::env::args().collect();
    let (path, cols, rows, b, stem) = (&a[1], a[2].parse::<usize>().unwrap(), a[3].parse::<usize>().unwrap(), B::parse(&a[4]), &a[5]);
    let lift: f32 = a.iter().find_map(|s| s.strip_prefix("--lift=")).map(|s| s.parse().unwrap()).unwrap_or(0.0);
    let (bw, bh) = b.geometry();
    let (pw, ph) = (cols * bw, rows * bh);
    // Downsample in linear light, so a bright cursor on black keeps its energy instead of greying out.
    let src = image::open(path).unwrap().to_rgb8();
    let lin = image::ImageBuffer::<image::Rgb<f32>, Vec<f32>>::from_fn(src.width(), src.height(), |x, y| {
        let p = src.get_pixel(x, y).0;
        image::Rgb([to_lin(p[0]), to_lin(p[1]), to_lin(p[2])])
    });
    let small = image::imageops::resize(&lin, pw as u32, ph as u32, FilterType::Triangle);
    let gain = 2f32.powf(lift);
    let img: Vec<[u8; 3]> = small.pixels().map(|p| [to_srgb(p.0[0] * gain), to_srgb(p.0[1] * gain), to_srgb(p.0[2] * gain)]).collect();

    let (mut ans, mut cells) = (String::new(), String::new());
    let kind = match b { B::Braille => "braille", B::Ascii => "ascii", _ => "block" };
    writeln!(cells, "{kind} {bw} {bh} {cols} {rows}").unwrap();
    for cy in 0..rows {
        let mut last: Option<([u8; 3], [u8; 3])> = None;
        for cx in 0..cols {
            let mut px = Vec::with_capacity(8);
            for r in 0..bh { for c in 0..bw { px.push(img[(cy * bh + r) * pw + cx * bw + c]); } }
            let (ch, m, fg, bg) = cell_of(&px, b);
            if last != Some((fg, bg)) {
                write!(ans, "\x1b[38;2;{};{};{};48;2;{};{};{}m", fg[0], fg[1], fg[2], bg[0], bg[1], bg[2]).unwrap();
                last = Some((fg, bg));
            }
            ans.push(ch);
            writeln!(cells, "{} {} {:02x}{:02x}{:02x} {:02x}{:02x}{:02x}", ch as u32, m, fg[0], fg[1], fg[2], bg[0], bg[1], bg[2]).unwrap();
        }
        ans.push_str("\x1b[0m\n");
    }
    std::fs::write(format!("{stem}.ans"), ans).unwrap();
    std::fs::write(format!("{stem}.cells"), cells).unwrap();
}
