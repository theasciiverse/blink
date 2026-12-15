//! One camera per shot, from the film's `scene/shots.py`: position, target,
//! lens (mm on a 36 mm sensor), f-stop, the point in focus, and exposure in
//! stops. S01 and S02 are restaged for the terminal (DESIGN.md): square on
//! to the laptop, so its screen is a rectangle of cells, and S02's push ends
//! with the laptop's terminal on our grid at exactly 1:1.

use crate::choreo;
use crate::set::{cell_local, cell_world, Keys, TermFrame, CHAR_W, LINE_H};
use crate::timeline::{self as tl, cut, t, HOME};
use crate::title;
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

/// How far from the screen a square-on camera may stand: in front of the
/// programmer's head, which a camera 0.56 m out (120 columns) stood inside.
/// 100 columns put it 0.469 m out, so every grid up to that is unchanged.
const SQUARE_ON_MAX: f32 = 0.47;

/// The camera square on to the screen, `cols` of our columns showing as
/// many laptop columns times `scale`, aimed so that at scale 1 the grids
/// meet: (position, target, lens). A wider grid needs more of the screen in
/// view, so the camera would back off with it, and at 158 columns it stood
/// inside the programmer's head; past SQUARE_ON_MAX the lens widens instead.
/// A flat screen seen square on looks the same through any lens.
fn square_on(f: &TermFrame, scale: f32, lens: f32, cols: f32, rows: f32) -> (Vec3, Vec3, f32) {
    let (x0, y0) = cell_local(0.0, 0.0);
    let al = align(cols, rows);
    let cx = x0 + (cols / 2.0 - (al.0 + 0.5)) * CHAR_W;
    let cy = y0 - (rows / 2.0 - (al.1 + 0.5)) * LINE_H;
    let c = f.world(cx, cy, 0.0);
    let width = cols * CHAR_W / scale;
    let lens = lens.min(SQUARE_ON_MAX * 36.0 / width);
    let d = width / 2.0 / (18.0 / lens);
    (c + f.ez * d, c, lens)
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
    // where it ends: S01's own camera, square on like everything here
    let d1 = (s01.pos - sc).dot(n);
    let c1 = s01.pos - n * d1;
    let one = |c: Vec3, d: f32, exposure: f32| Shot { pos: c + n * d, target: c, lens, fstop: s01.fstop, focus: sc, exposure, fit: false };
    if s < cut::ZOOM0 {
        return one(c0, d0, 0.2);
    }
    // the pull back, without turning: the screen shrinks and slides to
    // where S01 has it. Distance eases in its logarithm, so the shrinking
    // reads as one steady move, and the screen's place in the frame eases
    // in step, so it glides there in a straight line.
    let u = tl::smoother(tl::inv(cut::ZOOM0, cut::ZOOM1, s));
    let d = d0 * (d1 / d0).powf(u);
    let (q0, q1) = ((sc - c0) / d0, (sc - c1) / d1);
    let c = sc - q0.lerp(q1, u) * d;
    // the room comes up around it; the light brings the exposure with it
    let v = tl::smoother(tl::inv(cut::FADE0, cut::FADE1, s));
    one(c, d, tl::lerp(0.2, s01.exposure, v))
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

/// The flight's heading at `tt` (+y when hovering).
fn forward(tt: f32) -> Vec3 {
    let v = choreo::flight().vel(tt);
    if v.length() > 0.1 {
        v.normalize()
    } else {
        Vec3::Y
    }
}

/// shots.chase: behind the cursor along its flight, looking ahead of it.
/// Returns (position, target, the cursor's middle).
#[allow(clippy::too_many_arguments)]
fn chase(tt: f32, f: &TermFrame, k: &Keys, back: f32, up: f32, side: f32, lead: f32, seed: i64) -> (Vec3, Vec3, Vec3) {
    let c = choreo::cursor_centre(tt, f, k);
    let fw = forward(tt);
    let r = fw.cross(Vec3::Z);
    let r = if r.length() > 1e-4 { r.normalize() } else { Vec3::X };
    (c - fw * back + Vec3::new(0.0, 0.0, up) + r * side + hand(tt, 0.006, seed, 1.5), c + fw * lead, c)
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
            let (pos, target, lens) = square_on(f, s, 50.0, cols, rows);
            Shot { pos, target, lens, fstop: 4.0, focus: target, exposure: 0.2, fit: false }
        }
        "S04_landing" => {
            // low on the keyboard beside the A key, looking up at the end
            let ka = k.top_of("A");
            let u = tl::smooth(tl::inv(14.75, 18.4, tt));
            let look_up = tl::smooth(tl::inv(17.8, 18.3, tt));
            let pos = ka + Vec3::new(-0.05, -0.088, 0.020) + Vec3::new(0.008, 0.012, 0.0) * u + hand(tt, 0.0012, 4, 0.6);
            let target = ka + Vec3::new(0.004, 0.0, 0.010 + 0.035 * look_up);
            Shot { pos, target, lens: 50.0, fstop: 4.0, focus: choreo::cursor_centre(tt, f, k), exposure: 0.6, fit: true }
        }
        "S05_hops" | "S05c_off" => {
            let c = choreo::cursor_centre(tt, f, k);
            let u = tl::smooth(tl::inv(18.4, 22.0, tt));
            let pos = Vec3::new(0.065, -0.205, 0.862).lerp(Vec3::new(0.075, -0.19, 0.858), u) + hand(tt, 0.0015, 5, 0.6);
            let target = Vec3::new(-0.03, 0.02, 0.79).lerp(c, 0.3);
            Shot { pos, target, lens: 35.0, fstop: 5.6, focus: c, exposure: 0.9, fit: true }
        }
        "S05b_text" => {
            // restaged: the screen at 1:1 again, so "hello" is typed onto
            // the viewer's grid in real characters
            let (pos, target, lens) = square_on(f, 1.0, 50.0, cols, rows);
            Shot { pos, target, lens, fstop: 5.6, focus: target, exposure: 0.2, fit: false }
        }
        "S06_mug" => {
            // side on: the cursor on the left, the mug's glossy wall (and its reflection) on the right
            let c = choreo::cursor_centre(tt, f, k);
            let u = tl::smooth(tl::inv(22.0, 27.05, tt));
            let pos = Vec3::new(0.236, -0.175, 0.781).lerp(Vec3::new(0.234, -0.160, 0.779), u) + hand(tt, 0.0008, 6, 0.6);
            let mut target = Vec3::new(0.236, -0.004, 0.769);
            if tt < 22.6 {
                // catch it as it jumps down from the laptop
                target = c.lerp(target, tl::smooth(tl::inv(22.0, 22.6, tt)));
            }
            let focus = if tt > 23.0 { c.lerp(Vec3::new(0.224, -0.004, 0.76), 0.5) } else { c };
            Shot { pos, target, lens: 50.0, fstop: 8.0, focus, exposure: 0.9, fit: true }
        }
        "S07_pen" => {
            let c = choreo::cursor_centre(tt, f, k);
            let pen = choreo::pen_state(tt).0;
            let pos = Vec3::new(0.32, -0.40, 0.84) + hand(tt, 0.0008, 7, 0.6);
            let mut target = Vec3::new(0.19, -0.16, 0.755);
            let focus = if t::BUMP < tt && tt < t::FALL + 0.1 { pen } else { c };
            if t::BUMP < tt && tt < t::FALL + 0.3 {
                target = target.lerp(Vec3::new(pen.x, pen.y, 0.758), 0.5);
            }
            Shot { pos, target, lens: 35.0, fstop: 9.0, focus, exposure: 1.0, fit: true }
        }
        "S08_climb" => {
            let c = choreo::cursor_centre(tt, f, k);
            let u = tl::smooth(tl::inv(31.6, 35.9, tt));
            let pos = Vec3::new(0.16, -0.13, 0.80).lerp(Vec3::new(0.15, -0.09, 0.86), u) + hand(tt, 0.0015, 8, 0.6);
            Shot { pos, target: c + Vec3::new(0.0, 0.02, 0.03), lens: 32.0, fstop: 4.0, focus: c, exposure: 0.5, fit: true }
        }
        "S09_top" => {
            let c = choreo::cursor_centre(tt, f, k);
            let top = choreo::lid(f, Vec3::new(0.10, 0.00275, 0.212));
            let pos = top + Vec3::new(0.03, -0.14, 0.012) + Vec3::new(0.0, 0.05, 0.01) * tl::smooth(tl::inv(t::LEAP, t::SILL, tt)) + hand(tt, 0.0012, 9, 0.6);
            Shot { pos, target: top + Vec3::new(-0.02, 0.40, 0.05), lens: 32.0, fstop: 3.5, focus: c, exposure: 0.4, fit: true }
        }
        "S10_gap" => {
            let c = choreo::cursor_centre(tt, f, k);
            let pos = Vec3::new(0.175, 0.385, 0.902) + hand(tt, 0.0008, 10, 0.6);
            Shot { pos, target: Vec3::new(0.10, 0.52, 0.898).lerp(c, 0.4), lens: 32.0, fstop: 3.2, focus: c, exposure: 0.1, fit: true }
        }
        "S11_ledge" => {
            let c = choreo::cursor_centre(tt, f, k);
            let start = Vec3::new(0.115, 0.522, 1.02);
            if tt < t::JUMP {
                return Shot { pos: start + hand(tt, 0.0008, 11, 0.6), target: Vec3::new(0.10, 1.40, 0.30), lens: 24.0, fstop: 4.0, focus: c, exposure: 0.4, fit: true };
            }
            // follow the dive and the swoop over the street
            let fw = forward(tt);
            let chase = c - fw * 0.22 + Vec3::new(0.0, 0.0, 0.06);
            let kk = tl::smooth(tl::inv(t::JUMP, 45.9, tt));
            let pos = start.lerp(chase, kk) + hand(tt, 0.004, 11, 1.2);
            Shot { pos, target: c + fw * 0.3 * kk, lens: 28.0, fstop: 2.8, focus: c, exposure: 0.4, fit: true }
        }
        "S12_roofs" => {
            let side = 0.08 * (tt * 0.7).sin();
            let (pos, target, c) = chase(tt, f, k, 0.26, 0.11, side, 0.4, 12);
            // keep the city in the frame, not just sky
            Shot { pos, target: target - Vec3::new(0.0, 0.0, 0.16), lens: 28.0, fstop: 2.8, focus: c, exposure: 0.4, fit: true }
        }
        "S13_dawn" => {
            let c = choreo::cursor_centre(tt, f, k);
            let u = tl::smooth(tl::inv(58.8, 63.0, tt));
            let pos = c + Vec3::new(0.10 - 0.06 * u, -0.48 + 0.08 * u, 0.02 + 0.01 * u);
            Shot { pos, target: c + Vec3::new(0.0, 10.0, 0.35 + 0.25 * u), lens: 40.0, fstop: 4.0, focus: c, exposure: 0.2, fit: true }
        }
        "S14_race" => {
            let (pos, target, c) = chase(tt, f, k, 0.30, 0.07, 0.0, 0.5, 14);
            let kk = tl::smooth(tl::inv(66.6, 67.25, tt));
            let pos = pos.lerp(Vec3::new(0.16, 1.35, 1.0), kk);
            let target = target.lerp(Vec3::new(0.10, 0.50, 0.90), kk);
            Shot { pos, target, lens: 30.0, fstop: 2.8, focus: c, exposure: 0.4, fit: true }
        }
        "S15_home" => {
            let c = choreo::cursor_centre(tt, f, k);
            let pos = Vec3::new(0.085, -0.31, 0.965) + hand(tt, 0.0012, 15, 0.6);
            let target = Vec3::new(-0.04, 0.10, 0.895).lerp(c, 0.25);
            let focus = if tt < t::DIVE + 0.1 { c } else { cell_world(f, HOME.0 as f32 + 5.0, HOME.1 as f32, 0.0) };
            Shot { pos, target, lens: 33.0, fstop: 4.5, focus, exposure: 0.5, fit: true }
        }
        "S16_return" if tt < 72.7 => {
            // the programmer comes back and sits down: S01's view again,
            // restaged square on as S01 is
            let u = tl::smooth(tl::inv(69.95, 72.7, tt));
            let pos = sc + n * tl::lerp(1.45, 1.36, u) + Vec3::new(0.30, 0.0, 0.0) + hand(tt, 0.004, 16, 0.6);
            Shot { pos, target: pos - n, lens: 35.0, fstop: 2.2, focus: sc, exposure: 0.4, fit: true }
        }
        "S16_return" => {
            // restaged: close on the text at 1:1, so "git status" and its
            // answer come up on the viewer's grid in real characters
            let (pos, target, lens) = square_on(f, 1.0, 50.0, cols, rows);
            Shot { pos, target, lens, fstop: 5.6, focus: target, exposure: 0.2, fit: false }
        }
        "S17_wink" => {
            // macro on the block cursor at the new prompt, as it winks
            let u = tl::smooth(tl::inv(75.6, 78.6, tt));
            let end = hc;
            let pos = end + n * tl::lerp(0.075, 0.058, u) + Vec3::new(0.006, 0.0, 0.004) + hand(tt, 0.0004, 18, 1.0);
            Shot { pos, target: end + Vec3::new(0.004, 0.0, 0.0), lens: 100.0, fstop: 8.0, focus: end, exposure: -0.2, fit: true }
        }
        "S18_title" => {
            // square on to the title's set, one of its cells to one of ours
            let d = cols * title::CW / 2.0 / (18.0 / title::LENS);
            Shot { pos: title::O - Vec3::Y * d, target: title::O, lens: title::LENS, fstop: 1.0e4, focus: title::O, exposure: 0.0, fit: false }
        }
        _ => {
            // extreme macro on the prompt; pulls back as it pops out, then
            // tilts down after it (as the film)
            let mut d = tl::lerp(0.042, 0.050, tl::smooth(tl::inv(10.5, 14.3, tt)));
            d += 0.05 * tl::smooth(tl::inv(t::POP - 0.05, t::POP + 0.25, tt));
            let cc = choreo::cursor_centre(tt, f, k);
            let tgt = if tt > t::POP { hc.lerp(cc, tl::smooth(tl::inv(t::POP, 14.75, tt))) } else { hc };
            let pos = hc + n * d + Vec3::new(0.0, 0.0, 0.004) - Vec3::new(0.0, 0.0, 0.03) * tl::smooth(tl::inv(14.5, 14.75, tt)) + hand(tt, 0.0004, 3, 1.0);
            let focus = if tt < t::POP { hc } else { cc };
            Shot { pos, target: tgt, lens: 100.0, fstop: 9.0, focus, exposure: -0.3, fit: true }
        }
    }
}
