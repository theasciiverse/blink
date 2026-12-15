//! blink's set for the opening: the laptop with its live terminal, the
//! desk, the wall and window with fairy lights, the city beyond, the
//! programmer's silhouette and the cursor. Dimensions and colours come from
//! `scene/laptop.py`, `room.py`, `character.py` and `materials.py`, in
//! Blender coordinates (Z up, metres).
//!
//! Restaged for the terminal (DESIGN.md): the terminal's line height is
//! exactly two character widths, so its cells have our cells' shape and
//! meet our grid at 1:1 when the camera pushes in square on.

use crate::choreo;
use crate::timeline::{self as tl, t, Term, HOME};
use cine::font::Atlas;
use cine::tag;
use cine::trace::{Light, LightShape, Mat, Shape, Surf, World};
use glam::{Mat3, Quat, Vec3};
use std::sync::Arc;

// laptop.py
pub const BASE: [f32; 3] = [0.310, 0.215, 0.0145];
pub const POS: Vec3 = Vec3::new(0.0, -0.02, 0.75);
pub const LID_TILT_DEG: f32 = -18.0;
pub const SCREEN_W: f32 = 0.285;
pub const SCREEN_H: f32 = 0.180;
pub const SCREEN_CZ: f32 = 0.111;
pub const KEY_PITCH: f32 = 0.0187;
pub const KEY_CAP: f32 = 0.0158;
pub const FN_PITCH: f32 = 0.0106;
pub const CHAR_W: f32 = 0.003375;
/// Restaged: two character widths (the original's is 0.0071).
pub const LINE_H: f32 = 2.0 * CHAR_W;
pub const TERM_X0: f32 = -SCREEN_W / 2.0 + 0.0075;
pub const TERM_Y0: f32 = SCREEN_H / 2.0 - 0.0125;
// room.py
pub const DESK_TOP: f32 = 0.75;
pub const WALL_Y: f32 = 0.42;
pub const WALL_T: f32 = 0.22;
pub const WIN: [f32; 4] = [-0.55, 0.55, 0.88, 2.02];
// character.py
pub const CUR: [f32; 3] = [0.009, 0.0055, 0.018];

/// The terminal's frame on the screen: origin, right, up, out of the glass.
#[derive(Clone, Copy)]
pub struct TermFrame {
    pub o: Vec3,
    pub ex: Vec3,
    pub ey: Vec3,
    pub ez: Vec3,
}

impl TermFrame {
    pub fn new() -> TermFrame {
        let hinge = Vec3::new(POS.x, POS.y + BASE[1] / 2.0 - 0.004, POS.z + BASE[2] + 0.0012);
        let r = Mat3::from_rotation_x(LID_TILT_DEG.to_radians());
        TermFrame { o: hinge + r * Vec3::new(0.0, -0.0007, SCREEN_CZ), ex: Vec3::X, ey: r * Vec3::Z, ez: r * Vec3::NEG_Y }
    }
    pub fn world(&self, x: f32, y: f32, z: f32) -> Vec3 {
        self.o + self.ex * x + self.ey * y + self.ez * z
    }
    pub fn local(&self, p: Vec3) -> (f32, f32) {
        let q = p - self.o;
        (q.dot(self.ex), q.dot(self.ey))
    }
    pub fn rot(&self) -> Mat3 {
        Mat3::from_cols(self.ex, self.ey, self.ez)
    }
}

/// Screen-local centre of a character cell.
pub fn cell_local(col: f32, row: f32) -> (f32, f32) {
    (TERM_X0 + (col + 0.5) * CHAR_W, TERM_Y0 - row * LINE_H + LINE_H * 0.30)
}

pub fn cell_world(f: &TermFrame, col: f32, row: f32, z: f32) -> Vec3 {
    let (x, y) = cell_local(col, row);
    f.world(x, y, z)
}

pub struct Keys {
    /// (label, centre x, centre y, width, depth)
    pub caps: Vec<(String, f32, f32, f32, f32)>,
    pub top: f32,
}

pub fn keys() -> Keys {
    let rows: [(&str, Vec<(&str, f32)>); 6] = [
        ("fn", { let mut v = vec![("esc", 1.5)]; v.extend(["F1", "F2", "F3", "F4", "F5", "F6", "F7", "F8", "F9", "F10", "F11", "F12"].map(|l| (l, 1.0))); v.push(("", 1.0)); v }),
        ("num", { let mut v = vec![("`", 1.0)]; v.extend(["1", "2", "3", "4", "5", "6", "7", "8", "9", "0"].map(|l| (l, 1.0))); v.extend([("-", 1.0), ("=", 1.0), ("del", 1.5)]); v }),
        ("top", { let mut v = vec![("tab", 1.5)]; v.extend("QWERTYUIOP[]\\".split("").filter(|s| !s.is_empty()).map(|s| (s, 1.0))); v }),
        ("home", { let mut v = vec![("caps", 1.75)]; v.extend("ASDFGHJKL;'".split("").filter(|s| !s.is_empty()).map(|s| (s, 1.0))); v.push(("enter", 1.75)); v }),
        ("bottom", { let mut v = vec![("shift", 2.25)]; v.extend("ZXCVBNM,./".split("").filter(|s| !s.is_empty()).map(|s| (s, 1.0))); v.push(("shift", 2.25)); v }),
        ("space", vec![("fn", 1.0), ("ctrl", 1.0), ("alt", 1.0), ("", 1.25), ("", 5.0), ("", 1.25), ("alt", 1.0), ("", 1.0), ("", 1.0), ("", 1.0)]),
    ];
    let top = POS.z + BASE[2];
    let kb_back = POS.y + BASE[1] / 2.0 - 0.026;
    let kb_left = POS.x - 14.5 * KEY_PITCH / 2.0;
    let mut y = kb_back;
    let mut caps = Vec::new();
    for (name, row) in rows.iter() {
        let pitch = if *name == "fn" { FN_PITCH } else { KEY_PITCH };
        let cap_d = pitch - (KEY_PITCH - KEY_CAP);
        let cy = y - pitch / 2.0;
        let mut x = kb_left;
        for (label, wu) in row {
            let w = wu * KEY_PITCH - (KEY_PITCH - KEY_CAP);
            caps.push((label.to_string(), x + wu * KEY_PITCH / 2.0, cy, w, cap_d));
            x += wu * KEY_PITCH;
        }
        y -= pitch;
    }
    Keys { caps, top: top + 0.0006 + 0.0011 }
}

impl Keys {
    pub fn top_of(&self, label: &str) -> Vec3 {
        let k = self.caps.iter().find(|k| k.0 == label).expect("key");
        Vec3::new(k.1, k.2, self.top)
    }
}

fn bx(c: Vec3, size: [f32; 3]) -> Shape {
    Shape::Box { c, r: Mat3::IDENTITY, h: Vec3::from(size) * 0.5 }
}

fn hashu(n: i64) -> f32 {
    tl::hash1(n)
}

fn wood(p: Vec3) -> Surf {
    // bands along x, as the film's desk (wave texture banded in Y, stretched)
    let s = (p.y * 14.0 * 3.2 + 2.0 * (p.x * 1.7).sin() + 0.6 * (p.x * 9.0 + p.y * 30.0).sin()).sin() * 0.5 + 0.5;
    let a = Vec3::new(0.045, 0.022, 0.010);
    let b = Vec3::new(0.16, 0.085, 0.038);
    Surf { albedo: a.lerp(b, s * s), emit: Vec3::ZERO, glyph: 0, tag: None }
}

/// The texture ids of textures.wgsl.
mod gpu {
    pub const WOOD: u32 = 1;
    pub const SCREEN: u32 = 3;
    pub const LEGEND: u32 = 4;
    pub const CURSOR: u32 = 5;
}

/// Where the ripple spreads from: the prompt, and after the dive the cell
/// the cursor went back into (the film's (9, 12)).
fn ripple_at(tt: f32) -> (f32, f32) {
    let col = if tt < t::DIVE { HOME.0 } else { HOME.0 + 5 };
    cell_local(col as f32, HOME.1 as f32)
}

/// screen_surface's numbers for textures.wgsl, in the order it reads them:
/// the frame, the text grid's geometry, the block cursor, the ripple, the
/// background, then the visible text as (character, r, g, b) per cell.
fn screen_data(tt: f32, s: f32, f: &TermFrame, term: &Term, out: &mut Vec<f32>) {
    let (bc, br) = term.insertion(s);
    let glow = term.block_glow(s);
    let press = tl::press(tt);
    let (bx0, by0) = cell_local(bc as f32 + tl::glance(tt), br as f32);
    let (bw, bh) = (CHAR_W * 0.98 * (1.0 + 0.25 * press) * 0.5, LINE_H * 0.98 * (1.0 + 0.15 * press) * 0.5);
    let block = Vec3::new(0.85, 1.0, 0.94) * 1.8 * glow * (1.0 + 0.8 * press);
    let (rg, rs) = tl::ripple(tt);
    let (hx, hy) = ripple_at(tt);
    let bg = Vec3::new(0.010, 0.012, 0.022);
    let vis: Vec<_> = term.visible(s).into_iter().filter(|c| c.col >= 0 && c.row >= 0).collect();
    let cols = vis.iter().map(|c| c.col + 1).max().unwrap_or(1);
    let rows = vis.iter().map(|c| c.row + 1).max().unwrap_or(1);
    out.extend(f.o.to_array());
    out.extend(f.ex.to_array());
    out.extend(f.ey.to_array());
    out.extend([TERM_X0, TERM_Y0, CHAR_W, LINE_H, glow, bx0, by0, bw, bh]);
    out.extend(block.to_array());
    out.extend([rg, rs, hx, hy]);
    out.extend(bg.to_array());
    out.extend([cols as f32, rows as f32]);
    let start = out.len();
    out.resize(start + (cols * rows) as usize * 4, 0.0);
    // later characters win a cell, as in screen_surface's map
    for c in vis {
        let k = start + (c.row * cols + c.col) as usize * 4;
        let rgb = Vec3::from(c.colour.0) * c.colour.1;
        out[k..k + 4].copy_from_slice(&[cine::font::gpu_code(c.ch) as f32, rgb.x, rgb.y, rgb.z]);
    }
}

/// Everything the screen shows at time t.
fn screen_surface(tt: f32, s: f32, f: TermFrame, term: Arc<Term>, font: Arc<Atlas>) -> impl Fn(Vec3, [f32; 2], Vec3, Vec3) -> Surf + Sync {
    // the visible text, as a grid
    let mut grid: std::collections::HashMap<(i32, i32), (char, Vec3)> = Default::default();
    for c in term.visible(s) {
        grid.insert((c.col, c.row), (c.ch, Vec3::from(c.colour.0) * c.colour.1));
    }
    let (bc, br) = term.insertion(s);
    let glow = term.block_glow(s);
    let press = tl::press(tt);
    let (bx0, by0) = cell_local(bc as f32 + tl::glance(tt), br as f32);
    let (bw, bh) = (CHAR_W * 0.98 * (1.0 + 0.25 * press) * 0.5, LINE_H * 0.98 * (1.0 + 0.15 * press) * 0.5);
    let block = Vec3::new(0.85, 1.0, 0.94) * 1.8 * glow * (1.0 + 0.8 * press);
    let (rg, rs) = tl::ripple(tt);
    let (hx, hy) = ripple_at(tt);
    let bg = Vec3::new(0.010, 0.012, 0.022);
    move |p: Vec3, _uv: [f32; 2], _n: Vec3, _v: Vec3| {
        let (x, y) = f.local(p);
        let mut emit = bg;
        let mut glyph = 0u32;
        let mut tag = tag::SCREEN;
        // text
        let colf = (x - TERM_X0) / CHAR_W;
        let rowf = (TERM_Y0 + 0.8 * LINE_H - y) / LINE_H;
        let (col, row) = (colf.floor() as i32, rowf.floor() as i32);
        if let Some(&(ch, c)) = grid.get(&(col, row)) {
            let cov = font.cov(ch, colf - colf.floor(), rowf - rowf.floor());
            emit = emit.lerp(c, cov);
            glyph = ch as u32;
            if cov > 0.3 {
                tag = tag::TEXT;
            }
        }
        // the block cursor, in front of the text
        if glow > 0.0 && (x - bx0).abs() <= bw && (y - by0).abs() <= bh {
            emit = block;
            glyph = '\u{2588}' as u32;
            tag = tag::TEXT;
        }
        // LCD pressure ripple: rainbow rings
        if rg > 0.0 {
            let half = 0.025 * rs;
            let dd = ((x - hx).powi(2) + (y - hy).powi(2)).sqrt() / (2.0 * half);
            if dd < 0.5 {
                let ring = (dd * 60.0).sin() * (1.0 - dd * 2.0).clamp(0.0, 1.0);
                let k = (dd * 6.0).fract();
                let stops = [(0.0, Vec3::new(1.0, 0.1, 0.4)), (0.33, Vec3::new(0.2, 1.0, 0.4)), (0.66, Vec3::new(0.2, 0.4, 1.0)), (1.0, Vec3::new(1.0, 0.1, 0.4))];
                let mut c = stops[0].1;
                for w in stops.windows(2) {
                    if k >= w[0].0 && k <= w[1].0 {
                        c = w[0].1.lerp(w[1].1, (k - w[0].0) / (w[1].0 - w[0].0));
                    }
                }
                emit += c * ring.abs() * rg * 0.35;
            }
        }
        Surf { albedo: Vec3::ZERO, emit, glyph, tag: Some(tag) }
    }
}

/// Build the world as it stands at film time `tt`, cut time `s` (the
/// laptop's session, the light in the room, the programmer's breathing).
/// `cols` by `rows` is the grid, which the end title is laid out on.
#[allow(clippy::too_many_arguments)]
pub fn world(tt: f32, s: f32, f: &TermFrame, k: &Keys, term: &Arc<Term>, font: &Arc<Atlas>, cols: f32, rows: f32) -> World {
    if tt >= t::TITLE {
        let mut w = World::default();
        crate::title::add(&mut w, tt, cols, rows, font);
        return w;
    }
    // the screen's light on the room, and the rest of the room's light
    let (lit_screen, room) = tl::lit(s);
    let mut w = World { ambient: Vec3::new(0.0025, 0.0028, 0.0040) * room, ..Default::default() };
    let shot = tl::shot_at(tt);
    let outside = matches!(shot, "S11_ledge" | "S12_roofs" | "S13_dawn" | "S14_race") && tt >= t::JUMP;
    crate::city::add(&mut w, tt, room, outside, font);

    // ---------------------------------------------------------------- materials
    let alu = w.mat(Mat::glossy([0.05, 0.05, 0.055], 0.35, 30.0)); // metal in the film: no diffuse colour, only sheen
    let keycap = w.mat(Mat::glossy([0.010, 0.010, 0.011], 0.12, 20.0));
    let well = w.mat(Mat::diffuse([0.02, 0.02, 0.022]));
    let trackpad = w.mat(Mat::glossy([0.07, 0.072, 0.076], 0.4, 40.0)); // coated glass: mostly gloss
    let bezel = w.mat(Mat::glossy([0.004, 0.004, 0.005], 0.2, 200.0));
    let plaster = w.mat(Mat::diffuse([0.30, 0.29, 0.28]));
    let paint = w.mat(Mat::glossy([0.62, 0.62, 0.60], 0.2, 20.0));
    let mug = w.mat(Mat::glossy([0.03, 0.16, 0.15], 0.8, 120.0));
    let pencil = w.mat(Mat::glossy([0.85, 0.52, 0.04], 0.4, 40.0));
    let phone = w.mat(Mat::glossy([0.03, 0.035, 0.04], 0.6, 80.0));
    let person = w.mat(Mat::diffuse([0.003, 0.003, 0.0035]));
    let terracotta = w.mat(Mat::diffuse([0.30, 0.12, 0.06]));
    let leaf = w.mat(Mat::diffuse([0.05, 0.12, 0.04]));
    let books = [w.mat(Mat::diffuse([0.30, 0.10, 0.08])), w.mat(Mat::diffuse([0.08, 0.14, 0.25])), w.mat(Mat::diffuse([0.40, 0.36, 0.30]))];
    let bulb = w.mat(Mat::emissive([1.0 * 6.0 * room, 0.55 * 6.0 * room, 0.22 * 6.0 * room]));
    let mut desk = Mat::glossy([0.1, 0.05, 0.02], 0.06, 60.0);
    desk.tex = Some(Box::new(|p, _, _, _| wood(p)));
    desk.gpu_tex = (gpu::WOOD, 0);
    let desk = w.mat(desk);
    let stone = w.mat(Mat::diffuse([0.13, 0.12, 0.11]));
    let mut scr = Mat::emissive([0.0; 3]); // the film's screen is pure emission
    scr.tex = Some(Box::new(screen_surface(tt, s, *f, term.clone(), font.clone())));
    scr.gpu_tex = (gpu::SCREEN, w.film_data.len() as u32);
    screen_data(tt, s, f, term, &mut w.film_data);
    let scr = w.mat(scr);

    // ---------------------------------------------------------------- room
    let wy = WALL_Y + WALL_T / 2.0;
    w.add(bx(Vec3::new(WIN[0] - 1.25, wy, 1.5), [2.5, WALL_T, 3.0]), plaster, tag::SCENE);
    w.add(bx(Vec3::new(WIN[1] + 1.25, wy, 1.5), [2.5, WALL_T, 3.0]), plaster, tag::SCENE);
    w.add(bx(Vec3::new(0.0, wy, WIN[2] / 2.0), [WIN[1] - WIN[0], WALL_T, WIN[2]]), plaster, tag::SCENE);
    w.add(bx(Vec3::new(0.0, wy, (3.0 + WIN[3]) / 2.0), [WIN[1] - WIN[0], WALL_T, 3.0 - WIN[3]]), plaster, tag::SCENE);
    w.add(bx(Vec3::new(0.0, -1.6, -0.01), [6.0, 6.0, 0.02]), plaster, tag::SCENE);
    // the rest of the room: seen from outside, through the window
    w.add(bx(Vec3::new(-1.75, -1.8, 1.5), [0.2, 4.5, 3.0]), plaster, tag::SCENE);
    w.add(bx(Vec3::new(1.75, -1.8, 1.5), [0.2, 4.5, 3.0]), plaster, tag::SCENE);
    w.add(bx(Vec3::new(0.0, -1.8, 3.05), [3.6, 4.6, 0.1]), plaster, tag::SCENE);
    w.add(bx(Vec3::new(0.0, -4.0, 1.5), [3.6, 0.2, 3.0]), plaster, tag::SCENE);
    for x in [WIN[0] - 0.01, WIN[1] + 0.01] {
        w.add(bx(Vec3::new(x, wy, (WIN[2] + WIN[3]) / 2.0), [0.02, WALL_T, WIN[3] - WIN[2]]), plaster, tag::SCENE);
    }
    w.add(bx(Vec3::new(0.0, 0.05, DESK_TOP - 0.016), [1.40, 0.70, 0.032]), desk, tag::SCENE);
    // window: sills, frame, sashes (the glass is left out: the city reads
    // through); the lower sash is raised a crack, room.SASH_GAP, for the
    // cursor to squeeze under
    w.add(bx(Vec3::new(0.0, 0.415, choreo::SILL_IN_Z - 0.0125), [WIN[1] - WIN[0] + 0.14, 0.17, 0.025]), paint, tag::SCENE);
    w.add(bx(Vec3::new(0.0, 0.67, choreo::SILL_OUT_Z - 0.025), [WIN[1] - WIN[0] + 0.10, 0.14, 0.05]), stone, tag::SCENE);
    let fw = 0.05;
    let hh = WIN[3] - WIN[2];
    let ww = WIN[1] - WIN[0];
    w.add(bx(Vec3::new(WIN[0] + fw / 2.0, 0.535, WIN[2] + hh / 2.0), [fw, 0.10, hh]), paint, tag::SCENE);
    w.add(bx(Vec3::new(WIN[1] - fw / 2.0, 0.535, WIN[2] + hh / 2.0), [fw, 0.10, hh]), paint, tag::SCENE);
    w.add(bx(Vec3::new(0.0, 0.535, WIN[3] - fw / 2.0), [ww, 0.10, fw]), paint, tag::SCENE);
    w.add(bx(Vec3::new(0.0, 0.535, WIN[2] + 0.006), [ww, 0.10, 0.012]), paint, tag::SCENE);
    let mid = (WIN[2] + WIN[3]) / 2.0 + 0.02;
    let inner = ww - 2.0 * fw;
    let rail = 0.042;
    for (z0, z1, gy) in [(WIN[2] + 0.012 + 0.016, mid + 0.03, 0.515), (mid - 0.01, WIN[3] - fw, 0.555)] {
        let h = z1 - z0;
        w.add(bx(Vec3::new(0.0, gy, z0 + rail / 2.0), [inner, 0.035, rail]), paint, tag::SCENE);
        w.add(bx(Vec3::new(0.0, gy, z1 - rail * 0.35), [inner, 0.035, rail * 0.7]), paint, tag::SCENE);
        for sx in [-1.0, 1.0] {
            w.add(bx(Vec3::new(sx * (inner / 2.0 - rail * 0.4), gy, z0 + h / 2.0), [rail * 0.8, 0.035, h]), paint, tag::SCENE);
        }
    }
    // fairy lights: up the left side, along the top with sag, down the right
    for i in 0..34 {
        let u = i as f32 / 33.0;
        let p = if u < 0.22 {
            Vec3::new(WIN[0] - 0.035, WALL_Y - 0.01, 0.95 + u / 0.22 * 0.98)
        } else if u < 0.78 {
            let kk = (u - 0.22) / 0.56;
            let sag = (kk * std::f32::consts::PI * 3.0).sin().powi(2) * 0.05;
            Vec3::new(WIN[0] - 0.035 + kk * (ww + 0.07), WALL_Y - 0.02, WIN[3] + 0.03 - sag)
        } else {
            Vec3::new(WIN[1] + 0.035, WALL_Y - 0.01, 1.93 - (u - 0.78) / 0.22 * 0.98)
        };
        w.add_unshadowed(Shape::Ell { c: p, r: Mat3::IDENTITY, rad: Vec3::splat(0.0045) }, bulb, tag::SCENE);
    }
    // props
    let mug_pos = Vec3::new(0.265, 0.0, DESK_TOP);
    w.add(Shape::Cyl { c: mug_pos + Vec3::Z * 0.048, r: Mat3::IDENTITY, rad: 0.041, half: 0.048 }, mug, tag::SCENE);
    w.add(Shape::Box { c: mug_pos + Vec3::new(0.041 + 0.014, 0.0, 0.05), r: Mat3::IDENTITY, h: Vec3::new(0.014, 0.0055, 0.024) }, mug, tag::SCENE);
    // the pencil lies along x and rolls off the desk (Blender's XYZ Euler)
    let (pc, pe) = choreo::pen_state(tt);
    let pen_r = Mat3::from_rotation_z(pe.z) * Mat3::from_rotation_y(pe.y) * Mat3::from_rotation_x(pe.x) * Mat3::from_rotation_y(90f32.to_radians());
    w.add(Shape::Cyl { c: pc, r: pen_r, rad: 0.0046, half: 0.142 * 0.45 }, pencil, tag::SCENE);
    w.add(Shape::Box { c: Vec3::new(-0.36, 0.02, DESK_TOP + 0.0039), r: Mat3::from_rotation_z((-12f32).to_radians()), h: Vec3::new(0.036, 0.075, 0.0039) }, phone, tag::SCENE);
    let mut z = DESK_TOP;
    for (i, (bw, bd, bh, rz)) in [(0.24, 0.17, 0.028, 4.0f32), (0.22, 0.155, 0.022, -6.0), (0.20, 0.14, 0.03, 2.0)].into_iter().enumerate() {
        w.add(Shape::Box { c: Vec3::new(0.52, 0.22, z + bh / 2.0), r: Mat3::from_rotation_z(rz.to_radians()), h: Vec3::new(bw, bd, bh) * 0.5 }, books[i], tag::SCENE);
        z += bh;
    }
    w.add(Shape::Cyl { c: Vec3::new(0.40, 0.43, 0.88 + 0.03), r: Mat3::IDENTITY, rad: 0.038, half: 0.03 }, terracotta, tag::SCENE);
    for i in 0..9 {
        let a = i as f32 * 2.4;
        let l = 0.05 + 0.04 * hashu(i * 7);
        let tip = Vec3::new(0.40 + a.cos() * l * 0.7, 0.43 + a.sin() * l * 0.5, 0.88 + 0.06 + l * 0.9);
        let base = Vec3::new(0.40, 0.43, 0.94);
        let c = (tip + base) * 0.5;
        let dir = (tip - base).normalize();
        let r = Mat3::from_quat(Quat::from_rotation_arc(Vec3::Z, dir));
        w.add(Shape::Ell { c, r, rad: Vec3::new(0.012, 0.004, (tip - base).length() * 0.55) }, leaf, tag::SCENE);
    }

    // ---------------------------------------------------------------- laptop
    let top = POS.z + BASE[2];
    w.add(bx(POS + Vec3::Z * (BASE[2] / 2.0), BASE), alu, tag::SCENE);
    let kb_depth = FN_PITCH + 5.0 * KEY_PITCH;
    let kb_back = POS.y + BASE[1] / 2.0 - 0.026;
    w.add(bx(Vec3::new(POS.x, kb_back - kb_depth / 2.0, top + 0.0001), [14.5 * KEY_PITCH + 0.004, kb_depth + 0.004, 0.0006]), well, tag::SCENE);
    let backlight = |g: f32| Vec3::new(1.0, 0.95, 0.88) * 0.9 * g;
    for (label, cx, cy, cw, cd) in &k.caps {
        let (dz, glow) = tl::key_press(label, tt);
        let c = Vec3::new(*cx, *cy, top + 0.0006 + 0.00055 + dz);
        let single = label.chars().count() == 1;
        let mat = if single || glow > 0.0 {
            // the legend, from laptop.py: a centred letter 4.2 mm tall (em),
            // baseline 0.36 of that below the key's centre; it glows when pressed
            let ch = label.chars().next().unwrap_or(' ');
            let font = font.clone();
            let (kx, ky) = (*cx, *cy);
            let size = 0.0042f32;
            let adv = size * 0.6;
            let base = ky - size * 0.36;
            let mut m = Mat::glossy([0.010, 0.010, 0.011], 0.12, 20.0);
            m.tex = Some(Box::new(move |p: Vec3, _, n: Vec3, _| {
                let cap = Vec3::new(0.010, 0.010, 0.011);
                if !single || n.z < 0.5 {
                    return Surf { albedo: cap, emit: Vec3::ZERO, glyph: 0, tag: None };
                }
                let hcell = 2.0 * adv;
                let u = (p.x - (kx - adv / 2.0)) / adv;
                let v = (base + 0.8 * hcell - p.y) / hcell;
                let cov = if (0.0..1.0).contains(&u) && (0.0..1.0).contains(&v) { font.cov(ch, u, v) } else { 0.0 };
                Surf {
                    albedo: cap.lerp(Vec3::new(0.32, 0.33, 0.34), cov),
                    emit: Vec3::new(1.0, 0.96, 0.90) * 6.0 * glow * cov,
                    glyph: 0,
                    tag: None,
                }
            }));
            m.gpu_tex = (gpu::LEGEND, w.film_data.len() as u32);
            w.film_data.extend([kx, ky, adv, base, ch as u32 as f32, glow, single as u32 as f32]);
            w.mat(m)
        } else {
            keycap
        };
        w.add(bx(c, [*cw, *cd, 0.0011]), mat, tag::SCENE);
        if glow > 0.0 {
            let ring = w.mat(Mat::emissive(backlight(glow).into()));
            w.add_unshadowed(bx(Vec3::new(*cx, *cy, top + 0.00045), [*cw + 0.0006, *cd + 0.0006, 0.0003]), ring, tag::SCENE);
        }
    }
    let tp_y = POS.y - BASE[1] / 2.0 + 0.010 + 0.035;
    w.add(bx(Vec3::new(POS.x, tp_y, top + 0.0001), [0.120, 0.070, 0.0004]), trackpad, tag::SCENE);
    // the lid: shell, bezel, screen (in the terminal's frame)
    let lr = f.rot();
    let lid_h = 0.212;
    let lid_c = |y_up: f32, out: f32| f.o + f.ey * (y_up - SCREEN_CZ) + f.ez * out;
    w.add(Shape::Box { c: lid_c(lid_h / 2.0, -0.0007 - 0.00275 - 0.0004), r: lr, h: Vec3::new(BASE[0] / 2.0, lid_h / 2.0, 0.00275) }, alu, tag::SCENE);
    w.add(Shape::Quad { c: lid_c(lid_h / 2.0, 0.0005), ex: f.ex * ((BASE[0] - 0.006) / 2.0), ey: f.ey * ((lid_h - 0.006) / 2.0) }, bezel, tag::SCENE);
    w.add(Shape::Quad { c: lid_c(SCREEN_CZ, 0.0007), ex: f.ex * (SCREEN_W / 2.0), ey: f.ey * (SCREEN_H / 2.0) }, scr, tag::SCREEN);

    // ---------------------------------------------------------------- the programmer
    // there through the pull back too: their head comes in across the
    // screen as the camera passes it, a shape in the dark (David)
    let (pp, present) = tl::person(tt, s);
    if present {
        let o = Vec3::from(pp);
        w.add(Shape::Ell { c: o + Vec3::new(0.0, 0.0, 0.42), r: Mat3::IDENTITY, rad: Vec3::new(0.085 * 0.92, 0.085 * 1.05, 0.085 * 1.18) }, person, tag::SCENE);
        w.add(Shape::Cyl { c: o + Vec3::new(0.0, 0.01, 0.30), r: Mat3::IDENTITY, rad: 0.05, half: 0.06 }, person, tag::SCENE);
        w.add(Shape::Ell { c: o + Vec3::new(0.0, 0.03, 0.05), r: Mat3::IDENTITY, rad: Vec3::new(0.24, 0.24 * 0.45, 0.24) }, person, tag::SCENE);
        w.add(Shape::Ell { c: o + Vec3::new(0.0, 0.035, 0.36), r: Mat3::IDENTITY, rad: Vec3::new(0.11, 0.11 * 0.8, 0.11 * 0.7) }, person, tag::SCENE);
    }

    // ---------------------------------------------------------------- the cursor
    let cur = choreo::cursor_state(tt, f, k);
    if cur.vis {
        let (cp, cr, cs, light, glow) = (cur.p, cur.r, cur.s, cur.light, cur.glow);
        let half = Vec3::new(CUR[0], CUR[1], CUR[2]) * cs * 0.5;
        let c = cp + cr * Vec3::new(0.0, 0.0, half.z);
        // the film's cursor material: white at the edges, mint where it faces you
        let mut hm = Mat::emissive([0.0; 3]);
        hm.tex = Some(Box::new(move |_, _, n: Vec3, v: Vec3| {
            let facing = n.dot(v).clamp(0.0, 1.0);
            let stops = [(0.0, Vec3::new(1.0, 1.0, 1.0)), (0.55, Vec3::new(0.80, 1.0, 0.92)), (1.0, Vec3::new(0.45, 1.0, 0.78))];
            let c = if facing < 0.55 { stops[0].1.lerp(stops[1].1, facing / 0.55) } else { stops[1].1.lerp(stops[2].1, (facing - 0.55) / 0.45) };
            Surf { albedo: Vec3::ZERO, emit: c * 0.8 * glow, glyph: 0, tag: None }
        }));
        hm.gpu_tex = (gpu::CURSOR, w.film_data.len() as u32);
        w.film_data.push(glow);
        let hero = w.mat(hm);
        let rad = (0.0016 * cs.min_element()).min(half.min_element() * 0.95);
        w.add_unshadowed(Shape::RoundBox { c, r: cr, h: half, rad }, hero, tag::HERO);
        w.lights.push(Light { spec: 1.0, shape: LightShape::Sphere { c, rad: 0.003 }, power: Vec3::new(0.80, 1.0, 0.92) * light * 0.25 }); // Blender W carry about 1/pi more than plain radiometric falloff
    }

    // ---------------------------------------------------------------- lights
    // the terminal's own light on the keyboard and the programmer
    w.lights.push(Light { shape: LightShape::Rect { c: f.world(0.0, 0.0, 0.004), ex: f.ex * (SCREEN_W / 2.0), ey: f.ey * (SCREEN_H / 2.0), n: f.ez },
        power: Vec3::new(0.70, 0.78, 1.0) * 0.9 * lit_screen,
        // a fill for the dim screen: it lights, but a real reflection of the screen is dark
        spec: 0.0,
    });
    // cool city light through the window
    w.lights.push(Light { spec: 1.0, shape: LightShape::Rect { c: Vec3::new(0.0, 0.40, 1.45), ex: Vec3::new(0.5, 0.0, 0.0), ey: Vec3::new(0.0, 0.0, 0.5), n: Vec3::NEG_Y }, power: Vec3::new(0.55, 0.65, 1.0) * (6.0 + 18.0 * tl::dawn(tt)) * room });
    // the fairy lights' warm glow on the wall and desk
    w.lights.push(Light { spec: 1.0, shape: LightShape::Rect { c: Vec3::new(0.0, WALL_Y - 0.05, WIN[3] + 0.02), ex: Vec3::new(0.6, 0.0, 0.0), ey: Vec3::new(0.0, 0.03, 0.0), n: Vec3::new(0.0, -0.5, -0.85).normalize() },
        power: Vec3::new(1.0, 0.55, 0.25) * 2.2 * room,
    });
    // a dim fill so the room is not pure black
    w.lights.push(Light { spec: 1.0, shape: LightShape::Rect { c: Vec3::new(0.0, -1.5, 2.9), ex: Vec3::new(1.0, 0.0, 0.0), ey: Vec3::new(0.0, 1.0, 0.0), n: Vec3::NEG_Z }, power: Vec3::new(0.7, 0.75, 1.0) * 0.5 * room });
    // the hallway, through the door, until it closes
    let hall = tl::hallway(tt);
    if hall > 0.0 {
        w.lights.push(Light { spec: 1.0, shape: LightShape::Rect { c: Vec3::new(-1.62, -1.6, 1.05), ex: Vec3::new(0.0, 0.0, 1.0), ey: Vec3::new(0.025, 0.054, 0.0), n: Vec3::new(0.906, -0.423, 0.0) },
            power: Vec3::new(1.0, 0.62, 0.32) * 22.0 * hall * room,
        });
    }
    w
}
