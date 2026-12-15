//! One camera per shot, from the film's `scene/shots.py`: position, target,
//! lens (mm on a 36 mm sensor), f-stop, the point in focus, and exposure in
//! stops. S01 and S02 are restaged for the terminal (DESIGN.md): square on
//! to the laptop, so its screen is a rectangle of cells, and S02's push ends
//! with the laptop's terminal on our grid at exactly 1:1.

use crate::set::{self, cell_local, cell_world, Keys, TermFrame, CHAR_W, LINE_H};
use crate::timeline::{self as tl, cut, t, HOME};
use glam::Vec3;

pub struct Shot {
    pub pos: Vec3,
    pub target: Vec3,
    pub lens: f32,
    pub fstop: f32,
    pub focus: Vec3,
    pub exposure: f32,
    /// Framed for 100x30; false for the 1:1 shots, which fit any grid as is.
    pub fit: bool,
}

fn hand(tt: f32, amp: f32, seed: i64, freq: f32) -> Vec3 {
    Vec3::new(tl::fbm(tt * freq, seed) * amp, tl::fbm(tt * freq, seed + 5) * amp, tl::fbm(tt * freq, seed + 9) * amp * 0.6)
}

/// Where the laptop's terminal sits on our grid at 1:1: its 80 columns
/// centred, and its screen centred in height (column 10, row 3 at 100x30).
/// Whole cells, so the two grids meet.
pub fn align(cols: f32, rows: f32) -> (f32, f32) {
    (((cols - 80.0) / 2.0).round(), (rows / 2.0 - 11.5).floor())
}

/// The shape the shots were framed for: 100x30 cells, 200x120 dots.
const FRAMED_ASPECT: f32 = 200.0 / 120.0;

/// The camera square on to the screen, `cols` of our columns showing as
/// many laptop columns times `scale`, aimed so that at scale 1 the grids meet.
fn square_on(f: &TermFrame, scale: f32, lens: f32, cols: f32, rows: f32) -> (Vec3, Vec3) {
    let (x0, y0) = cell_local(0.0, 0.0);
    let al = align(cols, rows);
    let cx = x0 + (cols / 2.0 - (al.0 + 0.5)) * CHAR_W;
    let cy = y0 - (rows / 2.0 - (al.1 + 0.5)) * LINE_H;
    let c = f.world(cx, cy, 0.0);
    let width = cols * CHAR_W / scale;
    let d = width / 2.0 / (18.0 / lens);
    (c + f.ez * d, c)
}

/// The camera at cut time `s`: the opening's own moves, then the film's
/// shots on film time (`tl::film`).
pub fn camera_at(s: f32, f: &TermFrame, k: &Keys, cols: f32, rows: f32) -> Shot {
    if s >= cut::FADE1 {
        return camera(tl::film(s), f, k, cols, rows);
    }
    // where it lands: S01 as the film resumes, already fitted to the grid
    let s01 = camera(tl::film(cut::FADE1), f, k, cols, rows);
    let lens = s01.lens;
    let n = f.ez;
    let sc = f.world(0.0, 0.0, 0.0);
    // 1:1 with the laptop's top-left cell on ours: the session sits where a
    // shell's would, as the plain characters before it did
    let (x0, y0) = cell_local(0.0, 0.0);
    let c0 = f.world(x0 + (cols / 2.0 - 0.5) * CHAR_W, y0 - (rows / 2.0 - 0.5) * LINE_H, 0.0);
    let d0 = cols * CHAR_W / 2.0 / (18.0 / lens);
    // the screen alone on black: about a quarter of the frame at 100x30
    let d1 = 1.0;
    let one = |pos: Vec3, target: Vec3, exposure: f32| Shot { pos, target, lens, fstop: s01.fstop, focus: sc, exposure, fit: false };
    if s < cut::ZOOM0 {
        return one(c0 + n * d0, c0, 0.2);
    }
    // the pull back comes out over the programmer's shoulder, on S01's
    // line (straight back would pass through their head), aimed at the
    // screen so it stays in the middle of the black
    let side = s01.pos - (sc + n * (s01.pos - sc).dot(n));
    if s < cut::FADE0 {
        // distance eased in its logarithm, so it reads as one steady move out
        let u = tl::smoother(tl::inv(cut::ZOOM0, cut::ZOOM1, s));
        let d = d0 * (d1 / d0).powf(u);
        let w = tl::smoother(tl::inv(0.0, 0.8, u));
        let c = c0.lerp(sc, w);
        return one(c + n * d + side * (d / d1).min(1.0) * w, c, 0.2);
    }
    // the room comes up, and the camera settles into S01 (square on)
    let v = tl::smoother(tl::inv(cut::FADE0, cut::FADE1, s));
    let pos = (sc + n * d1 + side).lerp(s01.pos, v);
    let target = sc.lerp(s01.target, v);
    Shot { pos, target, lens, fstop: s01.fstop, focus: sc, exposure: tl::lerp(0.2, s01.exposure, v), fit: false }
}

/// The name of what is on screen at cut time `s`, for notes.
pub fn name_at(s: f32) -> &'static str {
    if s < cut::ZOOM0 {
        "O1_terminal"
    } else if s < cut::ZOOM1 {
        "O2_pullback"
    } else if s < cut::FADE0 {
        "O3_screen"
    } else if s < cut::FADE1 {
        "O4_room"
    } else {
        tl::shot_at(tl::film(s))
    }
}

/// The shot at `tt` on a grid of `cols` by `rows`. Lenses fit the width, so
/// a taller grid shows more above and below; a wider one than 100x30 widens
/// the lens instead, so nothing framed at 100x30 is cut off.
pub fn camera(tt: f32, f: &TermFrame, k: &Keys, cols: f32, rows: f32) -> Shot {
    let mut s = framed(tt, f, k, cols, rows);
    let aspect = cols / (2.0 * rows);
    if s.fit && aspect > FRAMED_ASPECT {
        // the same aperture in metres, so the blur keeps its size in the frame
        let k = FRAMED_ASPECT / aspect;
        s.lens *= k;
        s.fstop *= k;
    }
    s
}

fn framed(tt: f32, f: &TermFrame, k: &Keys, cols: f32, rows: f32) -> Shot {
    let hc = cell_world(f, HOME.0 as f32, HOME.1 as f32, 0.0);
    let sc = f.world(0.0, 0.0, 0.0);
    let n = f.ez;
    match tl::shot_at(tt) {
        "S01_desk" => {
            // over the programmer's shoulder, square on to the laptop
            let u = tl::smooth(tl::inv(0.0, 7.8, tt));
            let pos = sc + n * tl::lerp(1.45, 1.28, u) + Vec3::new(0.30, 0.0, 0.0) + hand(tt, 0.004, 1, 0.6);
            Shot { pos, target: pos - n, lens: 35.0, fstop: 2.0, focus: sc, exposure: 0.6, fit: true }
        }
        "S02_screen" => {
            // the push in: from texture to real characters, landing on 1:1
            let s = tl::lerp(0.55, 1.0, tl::smooth(tl::inv(7.8, 9.7, tt)));
            let (pos, target) = square_on(f, s, 50.0, cols, rows);
            Shot { pos, target, lens: 50.0, fstop: 4.0, focus: target, exposure: 0.2, fit: false }
        }
        "S04_landing" => {
            // low on the keyboard beside the A key, looking up at the end
            let ka = k.top_of("A");
            let u = tl::smooth(tl::inv(14.75, 18.4, tt));
            let look_up = tl::smooth(tl::inv(17.8, 18.3, tt));
            let pos = ka + Vec3::new(-0.05, -0.088, 0.020) + Vec3::new(0.008, 0.012, 0.0) * u + hand(tt, 0.0012, 4, 0.6);
            let target = ka + Vec3::new(0.004, 0.0, 0.010 + 0.035 * look_up);
            Shot { pos, target, lens: 50.0, fstop: 4.0, focus: set::cursor_centre(tt, f, k), exposure: 0.6, fit: true }
        }
        "S05_hops" | "S05c_off" => {
            let c = set::cursor_centre(tt, f, k);
            let u = tl::smooth(tl::inv(18.4, 22.0, tt));
            let pos = Vec3::new(0.065, -0.205, 0.862).lerp(Vec3::new(0.075, -0.19, 0.858), u) + hand(tt, 0.0015, 5, 0.6);
            let target = Vec3::new(-0.03, 0.02, 0.79).lerp(c, 0.3);
            Shot { pos, target, lens: 35.0, fstop: 5.6, focus: c, exposure: 0.9, fit: true }
        }
        "S05b_text" => {
            // restaged: the screen at 1:1 again, so "hello" is typed onto
            // the viewer's grid in real characters
            let (pos, target) = square_on(f, 1.0, 50.0, cols, rows);
            Shot { pos, target, lens: 50.0, fstop: 5.6, focus: target, exposure: 0.2, fit: false }
        }
        _ => {
            // extreme macro on the prompt; pulls back as it pops out, then
            // tilts down after it (as the film)
            let mut d = tl::lerp(0.042, 0.050, tl::smooth(tl::inv(10.5, 14.3, tt)));
            d += 0.05 * tl::smooth(tl::inv(t::POP - 0.05, t::POP + 0.25, tt));
            let cc = set::cursor_centre(tt, f, k);
            let tgt = if tt > t::POP { hc.lerp(cc, tl::smooth(tl::inv(t::POP, 14.75, tt))) } else { hc };
            let pos = hc + n * d + Vec3::new(0.0, 0.0, 0.004) - Vec3::new(0.0, 0.0, 0.03) * tl::smooth(tl::inv(14.5, 14.75, tt)) + hand(tt, 0.0004, 3, 1.0);
            let focus = if tt < t::POP { hc } else { cc };
            Shot { pos, target: tgt, lens: 100.0, fstop: 9.0, focus, exposure: -0.3, fit: true }
        }
    }
}
