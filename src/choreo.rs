//! The cursor's whole journey, the pen, and the flight path, ported from the
//! film's `scene/anim.py` (`cursor_state`, `pen_state`, `Path`, `monotone`)
//! (Apoorv Darshan, MIT). Film time throughout; Blender coordinates.

use crate::set::{cell_world, Keys, TermFrame, CHAR_W, CUR, DESK_TOP, LINE_H};
use crate::timeline::{self as tl, t, HOME};
use glam::{Mat3, Quat, Vec3};
use std::f32::consts::PI;
use std::sync::OnceLock;

// room.py
pub const SILL_IN_Z: f32 = 0.88;
pub const SILL_OUT_Z: f32 = 0.866;
pub const PEN_POS: Vec3 = Vec3::new(0.200, -0.125, DESK_TOP + 0.0046);
const LID_H: f32 = 0.212;

/// Where the cursor is and how it looks at a moment.
#[derive(Clone, Copy)]
pub struct Pose {
    pub vis: bool,
    /// The bottom centre.
    pub p: Vec3,
    pub r: Mat3,
    pub s: Vec3,
    /// How bright its body glows (1 normally; it blinks and winces).
    pub glow: f32,
    /// Its inner light, in the film's watts.
    pub light: f32,
}

fn pose(p: Vec3, r: Mat3, s: Vec3, glow: f32, light: f32) -> Pose {
    Pose { vis: true, p, r, s, glow, light }
}

/// anim.orient: local -Y along `front`, local +Z along `up`.
pub fn orient(front: Vec3, up: Vec3) -> Mat3 {
    let f = front.normalize();
    let y = -f;
    let mut x = y.cross(up);
    if x.length() < 1e-6 {
        x = Vec3::X;
    }
    let x = x.normalize();
    let z = x.cross(y).normalize();
    Mat3::from_cols(x, y, z)
}

fn up(front: Vec3) -> Mat3 {
    orient(front, Vec3::Z)
}

pub fn yaw_front(deg: f32) -> Vec3 {
    let a = deg.to_radians();
    Vec3::new(a.sin(), -a.cos(), 0.0)
}

fn slerp(a: Mat3, b: Mat3, u: f32) -> Mat3 {
    Mat3::from_quat(Quat::from_mat3(&a).slerp(Quat::from_mat3(&b), u))
}

fn arc(a: Vec3, b: Vec3, u: f32, h: f32) -> Vec3 {
    a.lerp(b, u) + Vec3::Z * (4.0 * h * u * (1.0 - u))
}

/// A point on the lid, in its own frame (origin on the hinge, z up the lid).
pub fn lid(f: &TermFrame, v: Vec3) -> Vec3 {
    let hinge = f.o - f.ez * 0.0007 - f.ey * crate::set::SCREEN_CZ;
    hinge + f.ex * v.x - f.ez * v.y + f.ey * v.z
}

// ---------------------------------------------------------------- timed curves

/// anim.monotone: monotone cubic interpolation through (xs, ys).
struct Monotone {
    xs: Vec<f32>,
    ys: Vec<f32>,
    c1: Vec<f32>,
    c2: Vec<f32>,
    c3: Vec<f32>,
}

impl Monotone {
    fn new(xs: Vec<f32>, ys: Vec<f32>) -> Monotone {
        let n = xs.len();
        let dx: Vec<f32> = (0..n - 1).map(|i| xs[i + 1] - xs[i]).collect();
        let m: Vec<f32> = (0..n - 1).map(|i| (ys[i + 1] - ys[i]) / dx[i]).collect();
        let mut c1 = vec![m[0]];
        for i in 0..n - 2 {
            let (a, b) = (m[i], m[i + 1]);
            if a * b <= 0.0 {
                c1.push(0.0);
            } else {
                let com = dx[i] + dx[i + 1];
                c1.push(3.0 * com / ((com + dx[i + 1]) / a + (com + dx[i]) / b));
            }
        }
        c1.push(m[n - 2]);
        let (mut c2, mut c3) = (Vec::new(), Vec::new());
        for i in 0..n - 1 {
            let (c, invd, com) = (c1[i], 1.0 / dx[i], c1[i] + c1[i + 1] - 2.0 * m[i]);
            c2.push((m[i] - c - com) * invd);
            c3.push(com * invd * invd);
        }
        Monotone { xs, ys, c1, c2, c3 }
    }

    fn at(&self, x: f32) -> f32 {
        let (xs, n) = (&self.xs, self.xs.len());
        if x <= xs[0] {
            return self.ys[0];
        }
        if x >= xs[n - 1] {
            return self.ys[n - 1];
        }
        let (mut lo, mut hi) = (0, n - 2);
        while lo < hi {
            let mid = (lo + hi + 1) / 2;
            if xs[mid] <= x {
                lo = mid;
            } else {
                hi = mid - 1;
            }
        }
        let d = x - xs[lo];
        self.ys[lo] + self.c1[lo] * d + self.c2[lo] * d * d + self.c3[lo] * d * d * d
    }
}

/// anim.Path: a Catmull-Rom curve through timed points, at a speed that
/// passes each point on time.
pub struct Path {
    dense: Vec<Vec3>,
    dense_s: Vec<f32>,
    s_of_t: Monotone,
}

impl Path {
    pub fn new(keys: &[(f32, [f32; 3])]) -> Path {
        let p: Vec<Vec3> = keys.iter().map(|k| Vec3::from(k.1)).collect();
        let n = p.len();
        let mut pts = vec![p[0] + (p[0] - p[1])];
        pts.extend(&p);
        pts.push(p[n - 1] + (p[n - 1] - p[n - 2]));
        let (mut dense, mut dense_s, mut wp_s) = (Vec::new(), Vec::new(), Vec::new());
        let mut s = 0.0;
        let mut prev: Option<Vec3> = None;
        for i in 1..pts.len() - 2 {
            let (p0, p1, p2, p3) = (pts[i - 1], pts[i], pts[i + 1], pts[i + 2]);
            for j in 0..40 {
                let u = j as f32 / 40.0;
                let q = 0.5 * ((2.0 * p1) + (-p0 + p2) * u + (2.0 * p0 - 5.0 * p1 + 4.0 * p2 - p3) * u * u + (-p0 + 3.0 * p1 - 3.0 * p2 + p3) * u * u * u);
                if let Some(pr) = prev {
                    s += (q - pr).length();
                }
                if j == 0 {
                    wp_s.push(s);
                }
                dense.push(q);
                dense_s.push(s);
                prev = Some(q);
            }
        }
        s += (p[n - 1] - prev.unwrap()).length();
        dense.push(p[n - 1]);
        dense_s.push(s);
        wp_s.push(s);
        Path { dense, dense_s, s_of_t: Monotone::new(keys.iter().map(|k| k.0).collect(), wp_s) }
    }

    pub fn pos(&self, tt: f32) -> Vec3 {
        let s = self.s_of_t.at(tt);
        let ds = &self.dense_s;
        if s <= ds[0] {
            return self.dense[0];
        }
        if s >= ds[ds.len() - 1] {
            return self.dense[ds.len() - 1];
        }
        let (mut lo, mut hi) = (0, ds.len() - 1);
        while hi - lo > 1 {
            let mid = (lo + hi) / 2;
            if ds[mid] <= s {
                lo = mid;
            } else {
                hi = mid;
            }
        }
        let u = (s - ds[lo]) / (ds[hi] - ds[lo]).max(1e-9);
        self.dense[lo].lerp(self.dense[hi], u)
    }

    pub fn vel(&self, tt: f32) -> Vec3 {
        let h = 1.0 / 120.0;
        (self.pos(tt + h) - self.pos(tt - h)) / (2.0 * h)
    }
}

/// The flight out over the city and back (anim._paths).
pub fn flight() -> &'static Path {
    static P: OnceLock<Path> = OnceLock::new();
    P.get_or_init(|| {
        Path::new(&[
            (t::JUMP, [0.10, 0.70, 0.876]), (45.25, [0.10, 1.05, 0.985]), (45.70, [0.12, 1.85, 0.25]),
            (46.10, [0.20, 3.0, -2.6]), (46.70, [0.6, 4.4, -5.5]), (47.60, [1.5, 6.5, -8.6]), (48.60, [3.0, 9.5, -9.2]),
            (49.40, [4.0, 12.6, -7.2]), (50.10, [4.8, 15.0, -5.0]), (50.60, [5.2, 16.3, -3.7]), (51.40, [5.8, 19.5, -3.5]),
            (52.40, [6.6, 24.0, -3.4]), (53.30, [7.6, 29.0, -2.4]), (54.20, [9.5, 33.5, 4.0]), (55.40, [14.0, 40.0, 12.0]),
            (56.60, [22.0, 46.0, 22.0]), (57.80, [32.0, 49.0, 32.0]), (59.00, [41.0, 45.0, 40.0]), (60.00, [44.0, 39.5, 44.0]),
            (61.00, [44.5, 37.6, 44.4]), (62.20, [44.4, 37.2, 44.5]), (63.00, [43.4, 35.4, 43.0]), (63.80, [38.0, 28.0, 34.0]),
            (64.70, [28.0, 18.0, 22.0]), (65.60, [16.0, 9.0, 10.0]), (66.40, [6.0, 3.2, 3.0]), (66.95, [1.2, 1.15, 1.05]),
            (67.25, [0.12, 0.66, 0.902]), (t::GAP, [0.10, 0.51, 0.899]), (t::INSIDE, [0.10, 0.36, 0.905]),
            (68.05, [0.05, 0.20, 0.99]), (68.50, [-0.02, 0.03, 0.955]), (68.95, [-0.07, 0.06, 0.885]),
        ])
    })
}

// ---------------------------------------------------------------- the cursor

fn squash_after(tt: f32, times: &[f32], k: f32, sx: &mut f32, sz: &mut f32) {
    for &tl_ in times {
        let w = tl::wobble(tt - tl_, 4.5, 7.0) * k;
        *sz *= 1.0 - w;
        *sx *= 1.0 + w * 0.6;
    }
}

/// The cursor at film time `tt` (anim.cursor_state).
pub fn cursor_state(tt: f32, f: &TermFrame, k: &Keys) -> Pose {
    let (w, d, h) = (CUR[0], CUR[1], CUR[2]);
    let (n, up_s) = (f.ez, f.ey);
    let pop_from = cell_world(f, HOME.0 as f32, HOME.1 as f32, 0.0);
    let emerge = |sy: f32, sz: f32, g: f32| pop_from + n * (d * 0.5 * sy + 0.0003 + 0.004 * g) - up_s * (0.5 * h * sz);
    let hidden = Pose { vis: false, p: pop_from, r: orient(n, up_s), s: Vec3::splat(0.3), glow: 0.0, light: 0.0 };
    if tt < t::POP || tt >= t::DIVE + 0.12 {
        return hidden;
    }
    // ---- emerging from the screen
    if tt < t::POP + 0.15 {
        let u = tl::inv(t::POP, t::POP + 0.15, tt);
        let g = tl::ease_out_back(u, 2.2);
        let s = Vec3::new(tl::lerp(CHAR_W / w, 1.0, g), tl::lerp(0.05, 1.0, g), tl::lerp(LINE_H / h, 1.0, g));
        return pose(emerge(s.y, s.z, g), orient(n, up_s), s, 1.0, 0.12 * g);
    }
    // ---- popping out and falling onto the keyboard
    let land_a = k.top_of("A");
    if tt < t::LAND {
        let u = tl::inv(t::POP + 0.15, t::LAND, tt);
        let p = arc(emerge(1.0, 1.0, 1.0), land_a, u, 0.018);
        let q = slerp(orient(n, up_s), up(yaw_front(-10.0)), tl::smooth(u));
        let st = 1.0 + 0.18 * (PI * u).sin();
        return pose(p, q, Vec3::new(1.0 / st.sqrt(), 1.0 / st.sqrt(), st), 1.0, 0.12);
    }
    // ---- on the keyboard: dazed, looks around, then hops "hello"
    if tt < t::HOP_OFF {
        let mut pos = land_a;
        let mut yaw = -10.0f32;
        let (mut sx, mut sz) = (1.0f32, 1.0f32);
        for &(ta, tl_, a, b, hgt) in tl::HOPS.iter() {
            let (pa, pb) = (k.top_of(a), k.top_of(b));
            if tt >= tl_ {
                pos = pb;
            } else if tt >= ta {
                let u = tl::inv(ta, tl_, tt);
                pos = arc(pa, pb, u, hgt);
                let dd = pb - pa;
                if dd.length() > 1e-4 {
                    yaw = dd.x.atan2(-dd.y).to_degrees() * 0.35;
                }
                let st = 1.0 + 0.25 * (PI * u).sin();
                sx = 1.0 / st.sqrt();
                sz = st;
            } else if tt >= ta - 0.1 {
                let u = tl::inv(ta - 0.1, ta, tt);
                sx = 1.0 + 0.12 * tl::smooth(u);
                sz = 1.0 - 0.22 * tl::smooth(u);
            }
        }
        let lands: Vec<f32> = std::iter::once(t::LAND).chain(tl::HOPS.iter().map(|h| h.1)).collect();
        squash_after(tt, &lands, 0.28, &mut sx, &mut sz);
        let (mut lx, mut ly) = (0.0f32, 0.0f32);
        if tt < t::HOP_H - 0.1 {
            let daze = (-(tt - t::LAND) * 1.2).exp() * ((tt - t::LAND) * 9.0).sin() * 0.06 * tl::inv(t::LAND, t::LAND + 0.2, tt);
            let look = tl::track(
                &[(15.6, [0.0, 0.0]), (16.1, [-1.0, 0.2]), (16.9, [-1.0, 0.2]), (17.3, [1.0, 0.0]), (17.8, [1.0, 0.0]), (18.1, [0.0, -1.0]), (18.4, [0.0, -1.0]), (18.5, [0.0, 0.0])],
                tt,
            );
            lx = look[0] * 0.22 + daze;
            yaw = -10.0 + look[0] * 25.0;
            if 17.95 < tt && tt < 18.5 {
                lx = 0.0;
                ly = 0.22; // leans back: looks up at the screen
            }
        }
        let r = up(yaw_front(yaw)) * Mat3::from_rotation_y(lx) * Mat3::from_rotation_x(ly);
        return pose(pos, r, Vec3::new(sx, sx, sz), 1.0, 0.3);
    }
    // ---- off the laptop onto the desk, to the mug
    if tt < t::BACKUP {
        let p_o = k.top_of("O");
        let desk1 = Vec3::new(0.19, -0.028, DESK_TOP);
        let mugside = [Vec3::new(0.203, -0.016, DESK_TOP), Vec3::new(0.2125, -0.007, DESK_TOP)];
        let back = Vec3::new(0.200, -0.012, DESK_TOP);
        let touch = Vec3::new(0.2175, -0.003, DESK_TOP);
        let seg = [
            (t::HOP_OFF, t::LAND_DESK, p_o, desk1, 0.035),
            (22.75, 23.15, desk1, mugside[0], 0.01),
            (23.35, 23.7, mugside[0], mugside[1], 0.008),
            (t::STARTLE, 25.35, mugside[1], back, 0.012),
            (25.9, t::TAP, back, touch, 0.006),
            (26.25, 26.55, touch, back, 0.006),
        ];
        let mut pos = p_o;
        let (mut sx, mut sz) = (1.0f32, 1.0f32);
        for (ta, tb, a, b, hgt) in seg {
            if tt >= tb {
                pos = b;
            } else if tt >= ta {
                let u = tl::inv(ta, tb, tt);
                pos = arc(a, b, u, hgt);
                let st = 1.0 + 0.2 * (PI * u).sin();
                sx = 1.0 / st.sqrt();
                sz = st;
                break;
            }
        }
        squash_after(tt, &[t::LAND_DESK, 23.15, 23.7, 25.35, t::TAP, 26.55], 0.25, &mut sx, &mut sz);
        // peeking at the reflection: lean in slowly
        let mut lean = 0.28 * tl::smooth(tl::inv(t::MUG_PEEK, 24.8, tt)) * (1.0 - tl::smooth(tl::inv(t::STARTLE - 0.05, t::STARTLE + 0.1, tt)));
        lean += 0.18 * tl::smooth(tl::inv(25.4, 25.85, tt)) * (1.0 - tl::smooth(tl::inv(26.6, 26.9, tt)));
        // happy wiggle after the "ding"
        let wig = ((tt - 26.6) * 22.0).sin() * 0.12 * tl::inv(26.55, 26.6, tt) * (-(tt - 26.6).max(0.0) * 3.0).exp();
        let yaw = tl::lerp(-20.0, 90.0, tl::smooth(tl::inv(22.4, 23.3, tt)));
        let r = up(yaw_front(yaw)) * Mat3::from_rotation_x(-lean) * Mat3::from_rotation_z(wig);
        if (t::STARTLE..25.35).contains(&tt) {
            sz *= 1.0 + 0.25 * (PI * tl::inv(t::STARTLE, 25.35, tt)).sin();
        }
        return pose(pos, r, Vec3::new(sx, sx, sz), 1.0, 0.3);
    }
    // ---- backing into the pen, the fall, the guilty freeze
    if tt < t::CLIMB + 0.6 {
        let back = Vec3::new(0.200, -0.012, DESK_TOP);
        let p1 = Vec3::new(0.199, -0.062, DESK_TOP);
        let p2 = Vec3::new(0.199, -0.1178, DESK_TOP);
        let p3 = Vec3::new(0.20, -0.105, DESK_TOP); // a little jump forward after the bump
        let seg = [(27.05, 27.32, back, p1, 0.008), (27.38, t::BUMP, p1, p2, 0.008), (t::BUMP + 0.02, t::BUMP + 0.3, p2, p3, 0.016)];
        let mut pos = back;
        let (mut sx, mut sz) = (1.0f32, 1.0f32);
        for (ta, tb, a, b, hgt) in seg {
            if tt >= tb {
                pos = b;
            } else if tt >= ta {
                pos = arc(a, b, tl::inv(ta, tb, tt), hgt);
                break;
            }
        }
        squash_after(tt, &[27.32, t::BUMP, t::BUMP + 0.3], 0.25, &mut sx, &mut sz);
        // watches the pen roll, reaches out at the edge, winces at the clatter
        let mut yaw = tl::lerp(90.0, 10.0, tl::smooth(tl::inv(t::BUMP + 0.3, 28.1, tt)));
        let lean = 0.25 * tl::smooth(tl::inv(28.4, t::EDGE + 0.1, tt)) * (1.0 - tl::smooth(tl::inv(t::FALL + 0.1, t::FALL + 0.4, tt)));
        let wince = tl::smooth(tl::inv(t::CLATTER, t::CLATTER + 0.08, tt)) * (1.0 - tl::smooth(tl::inv(29.9, 30.3, tt)));
        sz *= 1.0 - 0.3 * wince;
        sx *= 1.0 + 0.12 * wince;
        // looks at the door (left), then a relieved breath
        yaw = tl::lerp(yaw, -50.0, tl::smooth(tl::inv(30.2, 30.7, tt)) * (1.0 - tl::smooth(tl::inv(31.15, 31.5, tt))));
        let breath = (PI * tl::inv(31.0, 31.5, tt)).sin() * 0.08;
        sz *= 1.0 + breath;
        // turn around and hop back onto the laptop towards the screen
        let pos2 = Vec3::new(0.10, 0.052, POS_TOP_Z + 0.0017);
        let mut r = up(yaw_front(yaw)) * Mat3::from_rotation_x(-lean);
        if tt >= t::CLIMB {
            let u = tl::inv(t::CLIMB, t::CLIMB + 0.32, tt);
            let yaw2 = tl::lerp(10.0, -180.0, tl::smooth(tl::inv(t::CLIMB - 0.25, t::CLIMB, tt)));
            pos = arc(p3, pos2, u, 0.03);
            r = up(yaw_front(yaw2));
            if tt >= t::CLIMB + 0.32 {
                let v = tl::inv(t::CLIMB + 0.32, t::CLIMB + 0.6, tt);
                pos = pos2.lerp(climb_pivot(f, 0.018), tl::smooth(v)) + Vec3::Z * (4.0 * 0.008 * v * (1.0 - v));
                r = slerp(up(yaw_front(-180.0)), orient(-n, up_s), tl::smooth(v));
            }
        } else if tt >= t::CLIMB - 0.25 {
            r = up(yaw_front(tl::lerp(yaw, -180.0, tl::smooth(tl::inv(t::CLIMB - 0.25, t::CLIMB, tt)))));
        }
        let g = 1.0 - 0.25 * wince;
        return pose(pos, r, Vec3::new(sx, sx, sz), g, 0.3 * g);
    }
    // ---- climbing the screen like a wall
    if tt < t::TOP {
        let steps = 6.0;
        let (t0, t1) = (t::CLIMB + 0.6, t::TOP - 0.35);
        let kk = tl::inv(t0, t1, tt) * steps;
        let i = (kk.floor()).min(steps - 1.0);
        let fr = kk - i;
        // inchworm: squash, then reach
        let mut zl = 0.018 + (0.195 - 0.018) * (i + tl::smoother(tl::inv(0.3, 1.0, fr))) / steps;
        let sz = 1.0 - 0.25 * (PI * tl::inv(0.0, 0.35, fr)).sin() + 0.2 * (PI * tl::inv(0.3, 1.0, fr)).sin();
        let sx = 1.0 / sz.max(0.5).sqrt();
        if tt >= t1 {
            zl = 0.195 + 0.012 * tl::smooth(tl::inv(t1, t::TOP, tt));
        }
        return pose(climb_pivot(f, zl), orient(-n, up_s), Vec3::new(sx, sx, sz), 1.0, 0.13);
    }
    // ---- on top of the lid: awe, then the leap to the sill
    let top = lid(f, Vec3::new(0.10, 0.00275, LID_H));
    let sill = Vec3::new(0.10, 0.40, SILL_IN_Z);
    if tt < t::SILL {
        if tt < t::TOP + 0.35 {
            let u = tl::inv(t::TOP, t::TOP + 0.35, tt);
            let r = slerp(orient(-n, up_s), up(Vec3::Y), tl::smooth(u));
            return pose(top, r, Vec3::new(1.0, 1.0, 0.85 + 0.15 * u), 1.0, 0.13);
        }
        if tt < t::LEAP {
            let rise = 0.12 * tl::smooth(tl::inv(36.3, 37.0, tt)) * (1.0 - tl::smooth(tl::inv(38.4, 38.9, tt)));
            let crouch = tl::smooth(tl::inv(38.95, t::LEAP, tt));
            let sz = 1.0 + rise - 0.28 * crouch;
            let sx = 1.0 / sz.sqrt();
            let g = 1.0 - 0.95 * if 37.55 < tt && tt < 37.85 { (PI * tl::inv(37.55, 37.85, tt)).sin() } else { 0.0 };
            return pose(top, up(Vec3::Y), Vec3::new(sx, sx, sz), g, 0.13);
        }
        // ballistic, in slow motion
        let u = tl::inv(t::LEAP, t::SILL, tt);
        let p = arc(top, sill, u, 0.055);
        let st = 1.0 + 0.25 * (PI * u).sin();
        return pose(p, up(Vec3::new(0.0, 1.0, -0.4 + 0.8 * u)), Vec3::new(1.0 / st.sqrt(), 1.0 / st.sqrt(), st), 1.0, 0.13);
    }
    // ---- along the sill and out under the sash
    if tt < t::JUMP {
        let pts = [
            (t::SILL, sill),
            (41.2, Vec3::new(0.10, 0.455, SILL_IN_Z)),
            (42.1, Vec3::new(0.10, 0.49, SILL_IN_Z + 0.012)),
            (42.9, Vec3::new(0.10, 0.588, SILL_IN_Z + 0.012)),
            (t::OUT, Vec3::new(0.10, 0.655, SILL_OUT_Z)),
        ];
        let mut pos = pts[pts.len() - 1].1;
        for wnd in pts.windows(2) {
            let ((ta, a), (tb, b)) = (wnd[0], wnd[1]);
            if ta <= tt && tt < tb {
                let u = tl::inv(ta, tb, tt);
                let hop = if tb - ta < 0.7 { 0.012 } else { 0.0 };
                pos = a.lerp(b, if hop == 0.0 { tl::smooth(u) } else { u }) + Vec3::Z * (4.0 * hop * u * (1.0 - u));
                break;
            }
        }
        let (mut sx, mut sz) = (1.0f32, 1.0f32);
        let sq = tl::smooth(tl::inv(42.15, 42.35, tt)) * (1.0 - tl::smooth(tl::inv(42.85, 42.95, tt)));
        sz *= 1.0 - 0.22 * sq;
        sx *= 1.0 + 0.1 * sq;
        squash_after(tt, &[t::SILL, 41.2, 42.1, t::OUT], 0.25, &mut sx, &mut sz);
        // a pop when it gets through
        sz *= 1.0 + tl::wobble(tt - 42.92, 5.0, 8.0) * 0.3;
        let mut lean = 0.2 * tl::smooth(tl::inv(41.4, 41.8, tt)) * (1.0 - tl::smooth(tl::inv(41.9, 42.1, tt)));
        lean += 0.35 * tl::smooth(tl::inv(43.7, 44.2, tt)) * (1.0 - tl::smooth(tl::inv(44.35, 44.7, tt)));
        lean -= 0.15 * tl::smooth(tl::inv(44.4, 44.7, tt)) * (1.0 - tl::smooth(tl::inv(44.8, 44.95, tt)));
        let crouch = tl::smooth(tl::inv(44.75, t::JUMP, tt));
        sz *= 1.0 - 0.25 * crouch;
        let shiver = (tt * 70.0).sin() * 0.015 * tl::inv(43.5, 43.6, tt) * (1.0 - tl::inv(44.0, 44.2, tt));
        let r = up(Vec3::Y) * Mat3::from_rotation_x(-lean) * Mat3::from_rotation_z(shiver);
        return pose(pos, r, Vec3::new(sx, sx, sz), 1.0, 0.13);
    }
    // ---- flying
    let fl = flight();
    if tt < 68.95 {
        let p = fl.pos(tt);
        let v = fl.vel(tt);
        let sp = v.length();
        let a = (fl.vel(tt + 1.0 / 60.0) - fl.vel(tt - 1.0 / 60.0)) * 30.0;
        let fw = if sp > 0.05 { v.normalize() } else { Vec3::Y };
        let mut right = fw.cross(Vec3::Z);
        if right.length() < 1e-4 {
            right = Vec3::X;
        }
        let right = right.normalize();
        let bank = (-a.dot(right) * 0.02).clamp(-0.8, 0.8);
        let mut r = Mat3::from_axis_angle(fw, bank) * up(fw);
        let st = 1.0 + (sp / 18.0).clamp(0.0, 1.2) * 0.6;
        let mut sc = Vec3::new(1.0 / st.sqrt(), st, 1.0 / st.sqrt());
        // the hover at dawn: facing the sunrise (+y)
        let hov = tl::smooth(tl::inv(60.3, 61.0, tt)) * (1.0 - tl::smooth(tl::inv(62.6, 63.0, tt)));
        r = slerp(r, up(Vec3::new(0.2, 1.0, 0.0)), hov);
        let bob = Vec3::Z * ((tt * 2.0).sin() * 0.05 * hov);
        let mut g = 1.0;
        for tb in [61.4, 62.2] {
            if tb < tt && tt < tb + 0.25 {
                g = 1.0 - 0.9 * (PI * (tt - tb) / 0.25).sin();
            }
        }
        let energy = 0.13 + 1.5 * tl::inv(t::JUMP, 46.0, tt) * (1.0 - tl::inv(66.9, 67.4, tt));
        if tt < 45.9 {
            sc = Vec3::ONE;
        }
        if t::GAP - 0.12 < tt && tt < t::GAP + 0.12 {
            sc.z *= 0.78;
        }
        return pose(p + bob, r, sc, g, energy);
    }
    // ---- turning to face out, backing into the screen
    let u = tl::inv(68.95, t::DIVE + 0.12, tt);
    let dive_to = cell_world(f, HOME.0 as f32 + 5.0, HOME.1 as f32, 0.0);
    let mut p = fl.pos(68.95).lerp(dive_to + n * 0.001, tl::smooth(u));
    let v0 = fl.vel(68.94);
    let q0 = if v0.length() > 0.01 { up(v0.normalize()) } else { orient(n, up_s) };
    let r = slerp(q0, orient(n, up_s), tl::smooth(tl::inv(68.95, 69.08, tt)));
    let flat = tl::smooth(tl::inv(t::DIVE - 0.08, t::DIVE + 0.12, tt));
    let s = Vec3::new(tl::lerp(1.0, CHAR_W / w, flat), tl::lerp(1.0, 0.05, flat), tl::lerp(1.0, LINE_H / h, flat));
    p -= up_s * h * 0.5 * s.z;
    pose(p, r, s, 1.0, 0.13 * (1.0 - flat))
}

/// The keyboard deck's height (laptop top), where the cursor lands back.
const POS_TOP_Z: f32 = crate::set::POS.z + crate::set::BASE[2];

fn climb_pivot(f: &TermFrame, zl: f32) -> Vec3 {
    lid(f, Vec3::new(0.10, -0.0008, zl)) + f.ez * (CUR[1] * 0.5 + 0.0006)
}

/// The middle of the cursor, for cameras to look at and focus on.
pub fn cursor_centre(tt: f32, f: &TermFrame, k: &Keys) -> Vec3 {
    let c = cursor_state(tt, f, k);
    c.p + c.r * Vec3::new(0.0, 0.0, CUR[2] * 0.5 * c.s.z)
}

/// The pencil: (centre, Blender XYZ Euler angles). It rolls off the desk
/// when the cursor backs into it, and tumbles to the floor.
pub fn pen_state(tt: f32) -> (Vec3, Vec3) {
    let p0 = PEN_POS;
    let rz = 8f32.to_radians();
    if tt < t::BUMP + 0.02 {
        return (p0, Vec3::new(0.0, 0.0, rz));
    }
    let r = 0.0046;
    let tr = tt - (t::BUMP + 0.02);
    let (v0, acc) = (0.16, 0.012);
    let edge_y = -0.30 + r * 0.5;
    let dist_edge = p0.y - edge_y;
    let mut s = if tt < t::EDGE { dist_edge.min(v0 * tr - 0.5 * acc * tr * tr) } else { dist_edge };
    if tt < t::FALL {
        if tt >= t::EDGE {
            s = dist_edge + 0.004 * tl::smooth(tl::inv(t::EDGE, t::FALL, tt));
        }
        return (Vec3::new(p0.x, p0.y - s, p0.z), Vec3::new(-s / r, 0.0, rz));
    }
    // falling to the floor, tumbling
    let tf = tt - t::FALL;
    let z = (p0.z - 0.5 * 9.81 * tf * tf).max(0.006);
    let y = p0.y - dist_edge - 0.03 * tf - 0.004;
    (Vec3::new(p0.x, y, z), Vec3::new(-(dist_edge / r) - tf * 25.0, tf * 6.0, rz + tf * 2.0))
}
