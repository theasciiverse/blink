//! The city outside, from the film's `scene/city.py` and the city materials
//! in `materials.py` (Apoorv Darshan, MIT): our building's facade with its
//! apartments, the wet street six floors down with lamps and cars, the low
//! buildings across it with their neon signs, the skyline behind, and the
//! sky from night to dawn. Textures exist twice: here and in
//! `textures.wgsl` (facade, sky, sign).

use crate::timeline::{self as tl, hash1};
use cine::font::Atlas;
use cine::tag;
use cine::trace::{Light, LightShape, Mat, Shape, Surf, World};
use glam::{Mat3, Vec3};
use std::sync::Arc;

pub const STREET_Z: f32 = -18.0;
pub const FACADE_Y: f32 = 0.64;
const STREET_Y0: f32 = 3.6;
const STREET_Y1: f32 = 13.6;
const OPP_Y: f32 = 16.0;

/// Texture ids in `textures.wgsl`.
pub mod gpu {
    pub const FACADE: u32 = 6;
    pub const SKY: u32 = 7;
    pub const SIGN: u32 = 8;
}

// ---------------------------------------------------------------- noise and hashes (as in textures.wgsl)

/// A hash of three lattice coordinates to [0, 1).
pub fn hash3(x: i32, y: i32, z: i32) -> f32 {
    let n = (x as u32).wrapping_mul(73856093) ^ (y as u32).wrapping_mul(19349663) ^ (z as u32).wrapping_mul(83492791);
    hash1(n as i64)
}

fn vnoise(p: Vec3) -> f32 {
    let i = p.floor();
    let f = p - i;
    let u = f * f * (Vec3::splat(3.0) - 2.0 * f);
    let (x, y, z) = (i.x as i32, i.y as i32, i.z as i32);
    let h = |a: i32, b: i32, c: i32| hash3(x + a, y + b, z + c);
    let l = |a: f32, b: f32, t: f32| a + (b - a) * t;
    let x00 = l(h(0, 0, 0), h(1, 0, 0), u.x);
    let x10 = l(h(0, 1, 0), h(1, 1, 0), u.x);
    let x01 = l(h(0, 0, 1), h(1, 0, 1), u.x);
    let x11 = l(h(0, 1, 1), h(1, 1, 1), u.x);
    l(l(x00, x10, u.y), l(x01, x11, u.y), u.z)
}

/// Blender's noise texture, roughly: fractal value noise in [0, 1].
pub fn fbm3(p: Vec3, octaves: u32) -> f32 {
    let (mut v, mut a, mut f, mut tot) = (0.0, 1.0, 1.0, 0.0);
    for _ in 0..octaves {
        v += vnoise(p * f) * a;
        tot += a;
        a *= 0.5;
        f *= 2.0;
    }
    v / tot
}

fn ramp(x: f32, stops: &[(f32, [f32; 3])]) -> Vec3 {
    if x <= stops[0].0 {
        return Vec3::from(stops[0].1);
    }
    for w in stops.windows(2) {
        if x <= w[1].0 {
            let u = (x - w[0].0) / (w[1].0 - w[0].0);
            return Vec3::from(w[0].1).lerp(Vec3::from(w[1].1), u);
        }
    }
    Vec3::from(stops[stops.len() - 1].1)
}

// ---------------------------------------------------------------- textures

/// materials.facade: concrete with a grid of windows 3.1 by 3.2 m, a
/// third of them lit, warm or cool, some behind curtains. `seed` is the
/// building's own (Blender's per-object random), `off` how far its lights
/// have gone out at dawn (anim.bake's lights_off). Roofs are tar.
pub fn facade(p: Vec3, n: Vec3, seed: f32, off: f32, room: f32) -> Surf {
    if n.z > 0.5 {
        let k = 0.02 + 0.03 * hash3((p.x * 3.0).floor() as i32, (p.y * 3.0).floor() as i32, 7);
        return Surf { albedo: Vec3::splat(k), emit: Vec3::ZERO, glyph: 0, tag: None };
    }
    let u = if n.x.abs() > 0.5 { p.y } else { p.x };
    let cx = u / 3.1;
    let cz = p.z / 3.2;
    let (fx, fz) = (cx - cx.floor(), cz - cz.floor());
    let win = fx > 0.30 && fx < 0.70 && fz > 0.30 && fz < 0.80;
    if !win {
        let k = 0.07 + 0.05 * hash3((p.x * 0.7).floor() as i32, (p.z * 0.7).floor() as i32, (p.y * 0.7).floor() as i32);
        return Surf { albedo: Vec3::new(k, k * 0.93, k * 0.85), emit: Vec3::ZERO, glyph: 0, tag: None };
    }
    let rv = hash3(cx.floor() as i32, cz.floor() as i32, seed as i32);
    let mut emit = Vec3::ZERO;
    if rv > 0.64 {
        let warmth = (rv * 7.13).fract();
        let wcol = ramp(warmth, &[(0.0, [1.0, 0.55, 0.25]), (0.6, [1.0, 0.72, 0.42]), (0.85, [0.75, 0.85, 1.0]), (1.0, [0.55, 0.75, 1.0])]);
        let bright = (rv * 31.7).fract() * 1.6 + 0.4;
        let curtain = (rv * 13.3).fract() > 0.6;
        let edge = (1.0 - (fx - 0.5).abs() * 2.6).clamp(0.0, 1.0);
        let cf = if curtain { 1.0 - edge } else { 1.0 };
        emit = wcol * bright * cf * 1.3 * (1.0 - 0.7 * off) * room;
    }
    Surf { albedo: Vec3::new(0.01, 0.012, 0.016), emit, glyph: 0, tag: None }
}

/// city.build_world: the sky by elevation, night ramp to dawn ramp, with
/// clouds multiplied in.
pub fn sky(dir: Vec3, dawn: f32, room: f32) -> Vec3 {
    // Blender's world Generated coordinate is the direction itself
    let e = (2.0 * dir.z - 1.0).clamp(0.0, 1.0);
    let night = ramp(e, &[(0.0, [0.055, 0.035, 0.030]), (0.12, [0.030, 0.022, 0.028]), (0.5, [0.004, 0.006, 0.014])]);
    let day = ramp(e, &[(0.0, [0.55, 0.22, 0.10]), (0.10, [0.45, 0.25, 0.22]), (0.25, [0.16, 0.16, 0.30]), (0.55, [0.05, 0.09, 0.22])]);
    let c = night.lerp(day, dawn);
    let nz = fbm3(dir * 3.0, 6);
    let cl = 0.55 + (1.25 - 0.55) * ((nz - 0.35) / 0.4).clamp(0.0, 1.0);
    c.lerp(c * cl, 0.6) * room
}

/// The sky's mean light over the upper hemisphere, cosine weighted.
fn sky_light(dawn: f32, room: f32) -> Vec3 {
    let (mut sum, mut wsum) = (Vec3::ZERO, 0.0);
    for i in 0..8 {
        for j in 0..24 {
            let el = (i as f32 + 0.5) / 8.0 * std::f32::consts::FRAC_PI_2;
            let az = j as f32 / 24.0 * std::f32::consts::TAU;
            let d = Vec3::new(el.cos() * az.cos(), el.cos() * az.sin(), el.sin());
            let wgt = el.sin() * el.cos();
            sum += sky(d, dawn, room) * wgt;
            wsum += wgt;
        }
    }
    sum / wsum
}

/// A neon sign: text in the font, glowing in its colour.
pub struct Sign {
    pub o: Vec3,
    pub size: f32,
    pub text: &'static str,
    pub rgb: [f32; 3],
    pub k: f32,
}

fn sign_cov(font: &Atlas, s: &Sign, p: Vec3) -> f32 {
    let adv = 0.6 * s.size;
    let ch_h = 2.0 * adv;
    let u = (p.x - s.o.x) / adv;
    let v = (s.o.z + 0.8 * ch_h - p.z) / ch_h;
    let i = u.floor();
    if i < 0.0 || v < 0.0 || v >= 1.0 {
        return 0.0;
    }
    match s.text.chars().nth(i as usize) {
        Some(ch) => font.cov(ch, u - i, v),
        None => 0.0,
    }
}

// ---------------------------------------------------------------- building

fn bx(c: Vec3, size: [f32; 3]) -> Shape {
    Shape::Box { c, r: Mat3::IDENTITY, h: Vec3::from(size) * 0.5 }
}

fn cyl(c: Vec3, rad: f32, height: f32) -> Shape {
    Shape::Cyl { c, r: Mat3::IDENTITY, rad, half: height / 2.0 }
}

struct Mats {
    plain: usize,
    metal: usize,
    black: usize,
    wood: usize,
}

/// city.building: a block with a parapet, and on near ones AC units and
/// sometimes a water tank.
#[allow(clippy::too_many_arguments)]
fn building(w: &mut World, m: &Mats, at: &mut Dawn, x0: f32, x1: f32, y0: f32, y1: f32, h: f32, details: bool, seed: i64) {
    let (bw, bd) = (x1 - x0, y1 - y0);
    let (cx, cy) = ((x0 + x1) / 2.0, (y0 + y1) / 2.0);
    // its lights go out at dawn, all at once, at its own moment (anim.bake)
    let i = at.next as i64;
    at.next += 1;
    let to = 60.6 + hash1(i * 31 + 3) * 6.0;
    let off = tl::smooth(tl::inv(to, to + 0.3, at.tt)) * if hash1(i * 17) > 0.25 { 1.0 } else { 0.4 };
    let fseed = (i * 97 + 11) as f32;
    let room = at.room;
    let mut fm = Mat::glossy([0.09, 0.085, 0.08], 0.5, 40.0);
    fm.tex = Some(Box::new(move |p, _, n, _| facade(p, n, fseed, off, room)));
    fm.gpu_tex = (gpu::FACADE, w.film_data.len() as u32);
    w.film_data.extend([fseed, off, room]);
    let fm = w.mat(fm);
    w.add(bx(Vec3::new(cx, cy, STREET_Z + h / 2.0), [bw, bd, h]), fm, tag::SCENE);
    let rz = STREET_Z + h;
    for (sx, sy, lx, ly) in [(bw + 0.3, 0.3, cx, y1), (bw + 0.3, 0.3, cx, y0), (0.3, bd, x1, cy), (0.3, bd, x0, cy)] {
        w.add(bx(Vec3::new(lx, ly, rz + 0.45), [sx, sy, 0.9]), m.plain, tag::SCENE);
    }
    if !details {
        return;
    }
    let r = hash1;
    for i in 0..(2.0 + r(seed * 7) * 4.0) as i64 {
        let ax = x0 + 1.5 + r(seed * 31 + i) * (bw - 3.0);
        let ay = y0 + 1.5 + r(seed * 53 + i) * (bd - 3.0);
        w.add(bx(Vec3::new(ax, ay, rz + 0.45), [1.2, 0.9, 0.9]), m.metal, tag::SCENE);
        w.add(cyl(Vec3::new(ax, ay, rz + 0.92), 0.32, 0.05), m.black, tag::SCENE);
    }
    if r(seed * 11) > 0.5 {
        let (tx, ty) = (x0 + bw * 0.3, y0 + bd * 0.6);
        w.add(cyl(Vec3::new(tx, ty, rz + 3.2), 1.4, 2.8), m.wood, tag::SCENE);
        w.add(cyl(Vec3::new(tx, ty, rz + 4.75), 1.5, 0.3), m.metal, tag::SCENE);
        for lx in [-0.9, 0.9] {
            for ly in [-0.9, 0.9] {
                w.add(bx(Vec3::new(tx + lx, ty + ly, rz + 0.9), [0.12, 0.12, 1.8]), m.metal, tag::SCENE);
            }
        }
    }
}

/// The buildings' count so far, and the moment and light they are built at.
struct Dawn {
    next: usize,
    tt: f32,
    room: f32,
}

fn emissive(w: &mut World, rgb: [f32; 3], k: f32) -> usize {
    w.mat(Mat::emissive([rgb[0] * k, rgb[1] * k, rgb[2] * k]))
}

/// Everything outside, at film time `tt`; `room` scales its light (the
/// opening keeps it dark), `street` adds the street lamps' light (only
/// worth its cost when the camera is out there).
pub fn add(w: &mut World, tt: f32, room: f32, street: bool, font: &Arc<Atlas>) {
    let dawn = tl::dawn(tt);
    // ---------------------------------------------------------------- materials
    let mut at = Dawn { next: 0, tt, room };
    let m = Mats {
        plain: w.mat(Mat::diffuse([0.13, 0.12, 0.11])),
        metal: w.mat(Mat::glossy([0.08, 0.08, 0.085], 0.5, 30.0)),
        black: w.mat(Mat::diffuse([0.01, 0.01, 0.01])),
        wood: w.mat(Mat::diffuse([0.12, 0.07, 0.04])),
    };
    let asphalt = w.mat(Mat::glossy([0.012, 0.012, 0.013], 0.6, 80.0));
    let sidewalk = w.mat(Mat::glossy([0.05, 0.05, 0.05], 0.3, 30.0));
    let paint = w.mat(Mat::diffuse([0.62, 0.62, 0.60]));
    let glass = w.mat(Mat::glossy([0.01, 0.012, 0.015], 0.7, 200.0));
    let car_paint = w.mat(Mat::glossy([0.04, 0.05, 0.06], 0.6, 120.0));
    let sodium = emissive(w, [1.0, 0.55, 0.22], 60.0 * room * if tt < 64.45 { 1.0 } else { 0.0 });
    let headlight = emissive(w, [1.0, 0.95, 0.85], 200.0 * room);
    let taillight = emissive(w, [1.0, 0.05, 0.03], 120.0 * room);

    // ---------------------------------------------------------------- the sky
    let mut sm = Mat::emissive([0.0; 3]);
    sm.tex = Some(Box::new(move |_, _, _, v: Vec3| Surf { albedo: Vec3::ZERO, emit: sky(-v, dawn, room), glyph: 0, tag: None }));
    sm.gpu_tex = (gpu::SKY, w.film_data.len() as u32);
    w.film_data.extend([dawn, room]);
    let sm = w.mat(sm);
    w.add_unshadowed(Shape::Ell { c: Vec3::ZERO, r: Mat3::IDENTITY, rad: Vec3::splat(1500.0) }, sm, tag::SCENE);
    if street {
        // out there the sky lights everything (Cycles' world light): a
        // great soft light overhead, as bright as the sky's mean over the
        // upper half, so that only what sees the sky gets it (not the room)
        let (half, at) = (300.0, Vec3::new(0.0, 60.0, 300.0));
        // cine's light falloff stops at three light sizes: power for the
        // sky's light on open ground, at a mean cosine of about 0.6
        let near = (3.0 * half) * (3.0 * half);
        let power = sky_light(dawn, room) * std::f32::consts::PI * std::f32::consts::PI * near / 0.6;
        w.lights.push(Light { spec: 0.0, shape: LightShape::Rect { c: at, ex: Vec3::X * half, ey: Vec3::Y * half, n: Vec3::NEG_Z }, power });
    }

    // ---------------------------------------------------------------- our building's facade
    let fy = FACADE_Y;
    for (x0, x1, z0, z1) in [(-20.0, 20.0, STREET_Z, 0.0), (-20.0, 20.0, 3.0, 14.0), (-20.0, -3.05, 0.0, 3.0), (3.05, 20.0, 0.0, 3.0)] {
        w.add(bx(Vec3::new((x0 + x1) / 2.0, fy - 0.2, (z0 + z1) / 2.0), [x1 - x0, 0.4, z1 - z0]), m.plain, tag::SCENE);
    }
    for floor in -6i64..4 {
        for col in -6i64..7 {
            if floor == 0 && col == 0 {
                continue; // that's us
            }
            let (x, z) = (col as f32 * 3.2, floor as f32 * 3.0 + 1.45);
            let quad = |hw: f32, hh: f32| Shape::Quad { c: Vec3::new(x, fy + 0.004, z), ex: Vec3::X * hw, ey: Vec3::Z * hh };
            if hash1(floor * 97 + col * 13 + 5) > 0.62 {
                let glow = 0.25 + 0.75 * hash1(floor * 7 + col);
                let tint = if hash1(floor * 3 + col * 5) > 0.3 { [1.0, 0.62, 0.32] } else { [0.6, 0.75, 1.0] };
                let mm = emissive(w, tint, glow * 3.0 * room);
                w.add(quad(0.53, 0.55), mm, tag::SCENE);
            } else {
                w.add(quad(0.55, 0.575), glass, tag::SCENE);
            }
            for sx in [-0.6, 0.6] {
                w.add(bx(Vec3::new(x + sx, fy + 0.04, z), [0.06, 0.08, 1.25]), m.plain, tag::SCENE);
            }
            w.add(bx(Vec3::new(x, fy + 0.07, z - 0.62), [1.35, 0.14, 0.05]), m.plain, tag::SCENE);
        }
    }

    // ---------------------------------------------------------------- ground
    w.add(bx(Vec3::new(0.0, (fy + STREET_Y0) / 2.0, STREET_Z + 0.09), [140.0, STREET_Y0 - fy + 0.2, 0.18]), sidewalk, tag::SCENE);
    w.add(bx(Vec3::new(0.0, (STREET_Y0 + STREET_Y1) / 2.0, STREET_Z), [140.0, STREET_Y1 - STREET_Y0, 0.1]), asphalt, tag::SCENE);
    w.add(bx(Vec3::new(0.0, (STREET_Y1 + OPP_Y) / 2.0, STREET_Z + 0.09), [140.0, OPP_Y - STREET_Y1, 0.18]), sidewalk, tag::SCENE);
    w.add(bx(Vec3::new(0.0, 300.0, STREET_Z - 0.06), [600.0, 600.0, 0.1]), asphalt, tag::SCENE);
    for i in -30..31 {
        w.add(bx(Vec3::new(i as f32 * 4.5, (STREET_Y0 + STREET_Y1) / 2.0, STREET_Z + 0.055), [2.2, 0.12, 0.01]), paint, tag::SCENE);
    }

    // ---------------------------------------------------------------- across the street
    let (mut x, mut i) = (-70.0f32, 0i64);
    while x < 70.0 {
        let bw = 10.0 + hash1(i * 17 + 3) * 10.0;
        let mut h = 9.0 + hash1(i * 29 + 1) * 7.0; // low-rise: we look over their roofs
        if -14.0 < x + bw / 2.0 && x + bw / 2.0 < 10.0 {
            h = 13.0; // the one we fly over
        }
        if i % 5 == 3 {
            h = 24.0 + hash1(i) * 8.0;
        }
        building(w, &m, &mut at, x, x + bw - 0.4, OPP_Y, OPP_Y + 16.0, h, true, i + 1);
        x += bw;
        i += 1;
    }
    // neon signs
    for s in [
        Sign { o: Vec3::new(-6.0 - 0.6 * 1.1 * 4.0, OPP_Y - 0.15, STREET_Z + 4.2), size: 1.1, text: "OPEN 24H", rgb: [1.0, 0.2, 0.55], k: 40.0 },
        Sign { o: Vec3::new(14.0, OPP_Y - 0.15, STREET_Z + 3.6), size: 0.9, text: "ramen", rgb: [0.15, 0.45, 1.0], k: 40.0 },
    ] {
        let adv = 0.6 * s.size;
        let (len, hgt) = (adv * s.text.chars().count() as f32, 2.0 * adv);
        let c = Vec3::new(s.o.x + len / 2.0, s.o.y, s.o.z + 0.8 * hgt - hgt / 2.0);
        let mut mm = Mat::emissive([0.0; 3]);
        mm.gpu_tex = (gpu::SIGN, w.film_data.len() as u32);
        w.film_data.extend([s.o.x, s.o.z, s.size, s.rgb[0] * s.k * room, s.rgb[1] * s.k * room, s.rgb[2] * s.k * room, s.text.len() as f32]);
        w.film_data.extend(s.text.chars().map(|ch| ch as u32 as f32));
        let font = font.clone();
        let col = Vec3::from(s.rgb) * s.k * room;
        mm.tex = Some(Box::new(move |p, _, _, _| Surf { albedo: Vec3::ZERO, emit: col * sign_cov(&font, &s, p), glyph: 0, tag: None }));
        let mm = w.mat(mm);
        w.add_unshadowed(Shape::Quad { c, ex: Vec3::X * (len / 2.0), ey: Vec3::Z * (hgt / 2.0) }, mm, tag::SCENE);
    }
    // the antenna with a red beacon on the tallest nearby roof
    let ant = Vec3::new(-4.0, OPP_Y + 11.0, STREET_Z + 13.0);
    w.add(cyl(ant + Vec3::Z * 4.5, 0.06, 9.0), m.metal, tag::SCENE);
    let mut beacons = vec![(ant + Vec3::Z * 9.1, 0.18)];

    // ---------------------------------------------------------------- the skyline
    for (row, (y0, hmin, hmax)) in [(42.0, 14.0, 30.0), (70.0, 25.0, 60.0), (105.0, 30.0, 90.0), (150.0, 40.0, 120.0), (210.0, 40.0, 140.0)].into_iter().enumerate() {
        let row = row as i64;
        let (mut x, mut k) = (-160.0f32, 0i64);
        while x < 160.0 {
            let bw = 12.0 + hash1(row * 1000 + k * 7) * 18.0;
            let h = hmin + hash1(row * 777 + k * 13) * (hmax - hmin);
            if hash1(row * 31 + k) > 0.12 {
                building(w, &m, &mut at, x, x + bw - 2.0, y0, y0 + 18.0, h, row < 2, row * 100 + k);
                if h > 60.0 && hash1(k * 3 + row) > 0.5 {
                    beacons.push((Vec3::new(x + bw / 2.0, y0 + 9.0, STREET_Z + h + 2.5), 0.6));
                }
            }
            x += bw;
            k += 1;
        }
    }
    // our side of the street, left and right of our building
    for (side, xs) in [(7i64, (-80..-20).step_by(14)), (3, (22..80).step_by(14))] {
        for (k, x0) in xs.enumerate() {
            let h = 20.0 + hash1(k as i64 * 5 + side) * 20.0;
            building(w, &m, &mut at, x0 as f32, x0 as f32 + 13.0, -16.0, fy, h, false, 50 + k as i64);
        }
    }
    // the beacons blink, each in its own phase (anim.bake)
    for (i, (p, r)) in beacons.into_iter().enumerate() {
        let ph = hash1(i as i64 * 7) * 1.5;
        let q = (tt - ph).rem_euclid(1.5);
        let g = if q < 0.05 { tl::lerp(0.05, 1.0, q / 0.05) } else if q < 0.2 { 1.0 } else if q < 0.35 { tl::lerp(1.0, 0.05, (q - 0.2) / 0.15) } else { 0.05 };
        let mm = emissive(w, [1.0, 0.04, 0.02], 80.0 * g * room);
        w.add_unshadowed(Shape::Ell { c: p, r: Mat3::IDENTITY, rad: Vec3::splat(r) }, mm, tag::SCENE);
    }

    // ---------------------------------------------------------------- street lamps
    for (side_y, facing) in [(STREET_Y0 + 0.5, 1.0f32), (STREET_Y1 - 0.5, -1.0)] {
        for i in -5..6 {
            let lx = i as f32 * 14.0 + if facing < 0.0 { 7.0 } else { 0.0 };
            w.add(cyl(Vec3::new(lx, side_y, STREET_Z + 3.25), 0.08, 6.5), m.metal, tag::SCENE);
            w.add(bx(Vec3::new(lx, side_y + facing * 0.7, STREET_Z + 6.45), [0.08, 1.4, 0.08]), m.metal, tag::SCENE);
            let head = Vec3::new(lx, side_y + facing * 1.35, STREET_Z + 6.38);
            w.add_unshadowed(bx(head, [0.35, 0.55, 0.12]), sodium, tag::SCENE);
            if street && tt < 64.45 {
                // the film's 900 W spots, as small round lights a little below the heads
                w.lights.push(Light { spec: 1.0, shape: LightShape::Sphere { c: head - Vec3::Z * 0.3, rad: 0.25 }, power: Vec3::new(1.0, 0.62, 0.32) * 900.0 * 0.25 * room });
            }
        }
    }

    // ---------------------------------------------------------------- cars
    for i in 0..6i64 {
        let lane_y = if i % 2 == 0 { 6.2 } else { 11.0 };
        let dir = if i % 2 == 0 { 1.0 } else { -1.0f32 };
        let speed = 9.0 + hash1(i * 7) * 6.0;
        let x0 = hash1(i * 13) * 140.0 - 70.0;
        let o = Vec3::new(x0 + dir * speed * (tt - 47.0), lane_y, STREET_Z + 0.05);
        let at = |v: Vec3| o + Vec3::new(v.x * dir, v.y * dir, v.z);
        let rr = Mat3::IDENTITY;
        w.add(Shape::RoundBox { c: at(Vec3::new(0.0, 0.0, 0.6)), r: rr, h: Vec3::new(2.15, 0.9, 0.4), rad: 0.15 }, car_paint, tag::SCENE);
        w.add(Shape::RoundBox { c: at(Vec3::new(-0.2, 0.0, 1.25)), r: rr, h: Vec3::new(1.1, 0.8, 0.275), rad: 0.12 }, glass, tag::SCENE);
        for sy in [-0.65, 0.65] {
            w.add_unshadowed(Shape::Ell { c: at(Vec3::new(2.16, sy, 0.7)), r: rr, rad: Vec3::splat(0.11) }, headlight, tag::SCENE);
            w.add_unshadowed(bx(at(Vec3::new(-2.16, sy, 0.75)), [0.04, 0.35, 0.12]), taillight, tag::SCENE);
        }
    }
}
