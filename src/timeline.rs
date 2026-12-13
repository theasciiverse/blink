//! blink's clock, ported from the film's `scene/anim.py` and `scene/util.py`
//! (Apoorv Darshan, MIT): every moving thing is a function of time t in
//! seconds, so any frame can be rendered on its own.

pub const FPS: f32 = 24.0;

pub mod t {
    pub const TYPE1: f32 = 1.2;
    pub const ENTER1: f32 = 2.55;
    pub const OUT1: f32 = 2.65;
    pub const PROMPT2: f32 = 2.75;
    pub const TYPE2: f32 = 3.05;
    pub const ENTER2: f32 = 3.75;
    pub const OUT2: f32 = 4.15;
    pub const PROMPT3: f32 = 4.25;
    pub const STAND: f32 = 5.0;
    pub const WALK: f32 = 5.9;
    pub const DOOR: f32 = 7.6;
    pub const WAKE: f32 = 11.0;
    pub const LOOK1: f32 = 11.35;
    pub const LOOK2: f32 = 11.75;
    pub const PRESS1: f32 = 12.5;
    pub const PRESS2: f32 = 13.35;
    pub const POP: f32 = 14.4;
    pub const LAND: f32 = 14.85;
    pub const HOP_H: f32 = 18.6;
    pub const HOP_E: f32 = 19.3;
    pub const HOP_L1: f32 = 19.95;
    pub const HOP_L2: f32 = 20.6;
    pub const HOP_O: f32 = 21.05;
    pub const HOP_OFF: f32 = 21.75;
    pub const LAND_DESK: f32 = 22.25;
    pub const DIVE: f32 = 69.2;
    pub const TYPE3: f32 = 73.0;
    pub const ENTER3: f32 = 74.3;
    pub const OUT3: f32 = 74.45;
    pub const PROMPT4: f32 = 74.6;
    pub const WINK: f32 = 77.4;
}

/// The shots this port covers so far: (name, start, end).
pub const SHOTS: &[(&str, f32, f32)] = &[
    ("S01_desk", 0.0, 7.8),
    ("S02_screen", 7.8, 10.5),
    ("S03_macro", 10.5, 14.75),
    ("S04_landing", 14.75, 18.4),
    ("S05_hops", 18.4, 20.25),
    ("S05b_text", 20.25, 21.45),
    ("S05c_off", 21.45, 22.0),
];

/// Where this port ends for now.
pub const END: f32 = 22.0;

pub fn shot_at(tt: f32) -> &'static str {
    SHOTS.iter().find(|s| tt >= s.1 && tt < s.2).map_or(SHOTS[SHOTS.len() - 1].0, |s| s.0)
}

// ---------------------------------------------------------------- util.py

pub fn clamp01(x: f32) -> f32 {
    x.clamp(0.0, 1.0)
}
pub fn inv(a: f32, b: f32, x: f32) -> f32 {
    if b != a {
        clamp01((x - a) / (b - a))
    } else if x >= b {
        1.0
    } else {
        0.0
    }
}
pub fn smooth(t: f32) -> f32 {
    let t = clamp01(t);
    t * t * (3.0 - 2.0 * t)
}
pub fn lerp(a: f32, b: f32, t: f32) -> f32 {
    a + (b - a) * t
}
pub fn ease_out_back(t: f32, s: f32) -> f32 {
    let t = clamp01(t) - 1.0;
    t * t * ((s + 1.0) * t + s) + 1.0
}
pub fn wobble(t: f32, freq: f32, damp: f32) -> f32 {
    if t <= 0.0 {
        0.0
    } else {
        (-damp * t).exp() * (std::f32::consts::TAU * freq * t).sin()
    }
}
/// util.hash1, bit for bit (Python ints masked to 32 bits).
pub fn hash1(n: i64) -> f32 {
    let mut n = n as u32;
    n = (n ^ 61) ^ (n >> 16);
    n = n.wrapping_add(n << 3);
    n ^= n >> 4;
    n = n.wrapping_mul(0x27D4EB2D);
    n ^= n >> 15;
    n as f32 / 4294967296.0
}
fn noise1(x: f32, seed: i64) -> f32 {
    let i = x.floor();
    let f = x - i;
    let i = i as i64;
    let a = hash1(i * 7919 + seed * 104729);
    let b = hash1((i + 1) * 7919 + seed * 104729);
    let u = f * f * (3.0 - 2.0 * f);
    (a + (b - a) * u) * 2.0 - 1.0
}
pub fn smoother(t: f32) -> f32 {
    let t = clamp01(t);
    t * t * t * (t * (t * 6.0 - 15.0) + 10.0)
}

/// util.track: keyframes eased with `smoother` between them.
pub fn track<const N: usize>(keys: &[(f32, [f32; N])], tt: f32) -> [f32; N] {
    if tt <= keys[0].0 {
        return keys[0].1;
    }
    for w in keys.windows(2) {
        let ((t0, v0), (t1, v1)) = (w[0], w[1]);
        if tt <= t1 {
            let u = smoother((tt - t0) / (t1 - t0));
            return std::array::from_fn(|i| v0[i] + (v1[i] - v0[i]) * u);
        }
    }
    keys[keys.len() - 1].1
}

pub fn fbm(x: f32, seed: i64) -> f32 {
    let (mut v, mut amp, mut freq, mut tot) = (0.0, 1.0, 1.0, 0.0);
    for o in 0..3 {
        v += noise1(x * freq, seed + o * 17) * amp;
        tot += amp;
        amp *= 0.5;
        freq *= 2.1;
    }
    v / tot
}

// ---------------------------------------------------------------- the terminal

/// Text colours (linear) and emission strengths, from `materials.py`.
pub const TYPED: ([f32; 3], f32) = ([0.86, 0.89, 0.96], 3.0);
pub const OUT: ([f32; 3], f32) = ([0.36, 0.45, 0.78], 2.6);
pub const DIM: ([f32; 3], f32) = ([0.25, 0.30, 0.45], 2.0);
pub const TILDE: ([f32; 3], f32) = ([0.25, 0.75, 1.0], 3.0);
pub const DOLLAR: ([f32; 3], f32) = ([0.35, 0.95, 0.55], 3.0);
pub const RED: ([f32; 3], f32) = ([1.0, 0.22, 0.26], 4.5);

pub const HOME: (i32, i32) = (4, 12);

pub struct Ch {
    pub col: i32,
    pub row: i32,
    pub ch: char,
    pub colour: ([f32; 3], f32),
    pub on: f32,
    pub off: f32,
}

pub struct Term {
    pub chars: Vec<Ch>,
    pub keystrokes: Vec<f32>,
    pub hello_del: [f32; 5],
}

impl Term {
    pub fn new() -> Term {
        let mut chars = Vec::new();
        let line = |chars: &mut Vec<Ch>, row: i32, col: i32, s: &str, colour, on: f32, off: f32| {
            for (i, ch) in s.chars().enumerate() {
                if ch != ' ' {
                    chars.push(Ch { col: col + i as i32, row, ch, colour, on, off });
                }
            }
        };
        line(&mut chars, 0, 0, "Last login: Wed Dec  9 23:41:07 on ttys001", DIM, -1.0, 1e9);
        for (row, body) in [(2, "> blink@2.0.0 test"), (3, "> node --test"), (4, "# pass 42"), (5, "# fail 0")] {
            line(&mut chars, row, 0, body, OUT, -1.0, 1e9);
        }
        let prompt = |chars: &mut Vec<Ch>, row: i32, on: f32| {
            chars.push(Ch { col: 0, row, ch: '~', colour: TILDE, on, off: 1e9 });
            chars.push(Ch { col: 2, row, ch: '$', colour: DOLLAR, on, off: 1e9 });
        };
        for (row, cmd) in [(1, "npm test"), (6, "git add .")] {
            prompt(&mut chars, row, -1.0);
            line(&mut chars, row, 4, cmd, TYPED, -1.0, 1e9);
        }
        let typed = |chars: &mut Vec<Ch>, row: i32, col0: i32, s: &str, t0: f32, cps: f32, seed: i64| -> Vec<f32> {
            let mut tt = t0;
            let mut times = Vec::new();
            for (i, ch) in s.chars().enumerate() {
                if ch != ' ' {
                    chars.push(Ch { col: col0 + i as i32, row, ch, colour: TYPED, on: tt, off: 1e9 });
                }
                times.push(tt);
                tt += (1.0 / cps) * (0.55 + 0.9 * hash1(seed * 977 + i as i64 * 31));
            }
            times
        };
        prompt(&mut chars, 7, -1.0);
        let k1 = typed(&mut chars, 7, 4, "git commit -m \"fix\"", t::TYPE1, 15.5, 1);
        line(&mut chars, 8, 0, "[main 3f9c2a1] fix", OUT, t::OUT1, 1e9);
        line(&mut chars, 9, 0, " 1 file changed, 1 insertion(+)", OUT, t::OUT1, 1e9);
        prompt(&mut chars, 10, t::PROMPT2);
        let k2 = typed(&mut chars, 10, 4, "git push", t::TYPE2, 13.0, 2);
        line(&mut chars, 11, 0, "   3f9c2a1..8b1e4d0  main -> main", OUT, t::OUT2, 1e9);
        prompt(&mut chars, 12, t::PROMPT3);
        // the cursor's hops type "hello"; it deletes them when it comes home
        let hello_times = [19.0, 19.68, 20.35, 20.85, 21.3];
        let hello_del = [69.36, 69.47, 69.58, 69.69, 69.8];
        for (i, ch) in "hello".chars().enumerate() {
            chars.push(Ch { col: 4 + i as i32, row: 12, ch, colour: TYPED, on: hello_times[i], off: hello_del[4 - i] });
        }
        let k3 = typed(&mut chars, 12, 4, "git status", t::TYPE3, 9.5, 3);
        line(&mut chars, 13, 0, "On branch main", OUT, t::OUT3, 1e9);
        line(&mut chars, 14, 0, "Untracked files:", OUT, t::OUT3, 1e9);
        line(&mut chars, 15, 0, "        world/", RED, t::OUT3, 1e9);
        prompt(&mut chars, 17, t::PROMPT4);
        let mut keystrokes = k1;
        keystrokes.push(t::ENTER1);
        keystrokes.extend(k2);
        keystrokes.push(t::ENTER2);
        keystrokes.extend(k3);
        keystrokes.push(t::ENTER3);
        Term { chars, keystrokes, hello_del }
    }

    /// The visible characters at time t.
    pub fn visible(&self, tt: f32) -> impl Iterator<Item = &Ch> {
        self.chars.iter().filter(move |c| tt >= c.on && tt < c.off)
    }

    /// (col, row) of the insertion point.
    pub fn insertion(&self, tt: f32) -> (i32, i32) {
        let k = &self.keystrokes;
        let count = |a: usize, b: usize| k[a..b].iter().filter(|&&x| x <= tt).count() as i32;
        if tt < t::TYPE1 {
            (4, 7)
        } else if tt < t::ENTER1 {
            (4 + count(0, 19), 7)
        } else if tt < t::PROMPT2 {
            (0, 8)
        } else if tt < t::TYPE2 {
            (4, 10)
        } else if tt < t::ENTER2 {
            (4 + count(20, 28), 10)
        } else if tt < t::PROMPT3 {
            (0, 11)
        } else if tt < t::DIVE {
            HOME
        } else if tt < self.hello_del[0] {
            (9, 12)
        } else if tt < t::TYPE3 {
            (9 - self.hello_del.iter().filter(|&&d| d <= tt).count() as i32, 12)
        } else if tt < t::ENTER3 {
            (4 + count(29, 39), 12)
        } else if tt < t::PROMPT4 {
            (0, 13)
        } else {
            (4, 17)
        }
    }

    fn last_key(&self, tt: f32) -> f32 {
        self.keystrokes
            .iter()
            .chain([t::PROMPT2, t::PROMPT3, t::PROMPT4, t::DIVE].iter())
            .chain(self.hello_del.iter())
            .copied()
            .filter(|&k| k <= tt)
            .fold(-10.0, f32::max)
    }

    /// The 2D block cursor: on or off, blinking after each keystroke.
    pub fn block_glow(&self, tt: f32) -> f32 {
        if (t::POP..t::DIVE).contains(&tt) {
            return 0.0;
        }
        if (t::WAKE..t::POP).contains(&tt) {
            return 1.0;
        }
        let since = tt - self.last_key(tt);
        let mut g = if since < 0.53 { 1.0 } else if (since - 0.53) % 1.06 < 0.53 { 0.0 } else { 1.0 };
        for tw in [t::WINK, t::WINK + 0.26] {
            if tw <= tt && tt < tw + 0.12 {
                g = 0.0;
            }
        }
        g
    }
}

/// How hard the block is pushing against the glass (0 to 1).
pub fn press(tt: f32) -> f32 {
    let mut p: f32 = 0.0;
    for (tp, amp) in [(t::PRESS1, 0.6), (t::PRESS2, 1.0)] {
        if tp <= tt && tt < tp + 0.45 {
            p = p.max(amp * (std::f32::consts::PI * (tt - tp) / 0.45).sin());
        }
    }
    p
}

/// The LCD pressure ripple: (strength, scale).
pub fn ripple(tt: f32) -> (f32, f32) {
    let (mut rg, mut rs): (f32, f32) = (0.0, 0.2);
    for (tp, amp) in [(t::PRESS1, 0.7), (t::PRESS2, 1.0), (t::POP, 1.4), (t::DIVE, 1.1)] {
        if tp <= tt && tt < tp + 0.9 {
            let k = (tt - tp) / 0.9;
            rg = rg.max(amp * (1.0 - k).powf(1.5));
            rs = rs.max(0.25 + 1.6 * k);
        }
    }
    (rg, rs)
}

/// The block's sideways glance while it wakes (in cells).
pub fn glance(tt: f32) -> f32 {
    if (t::WAKE..t::POP).contains(&tt) && (t::LOOK1..t::LOOK2).contains(&tt) {
        1.0
    } else {
        0.0
    }
}

/// The programmer's position (the silhouette's origin) and whether present.
pub fn person(tt: f32) -> ([f32; 3], bool) {
    let seat = [-0.05, -0.50, 0.70];
    let away = [-1.4, -0.9, 0.95];
    let up = [seat[0], seat[1] - 0.15, seat[2] + 0.32];
    let mix = |a: [f32; 3], b: [f32; 3], u: f32| [lerp(a[0], b[0], u), lerp(a[1], b[1], u), lerp(a[2], b[2], u)];
    if tt < t::STAND {
        return ([seat[0], seat[1], seat[2] + 0.004 * (tt * 2.2).sin()], true);
    }
    if tt < t::WALK {
        return (mix(seat, up, smooth(inv(t::STAND, t::WALK, tt))), true);
    }
    if tt < 7.0 {
        return (mix(up, away, smooth(inv(t::WALK, 7.0, tt))), true);
    }
    ([away[0], away[1], away[2] - 3.0], false)
}

/// The hallway light: on until the door closes behind the programmer.
pub fn hallway(tt: f32) -> f32 {
    clamp01(1.0 - smooth(inv(t::DOOR - 0.15, t::DOOR + 0.05, tt)))
}

/// The hops that type "hello": (start, landing, from key, to key, height).
pub const HOPS: [(f32, f32, &str, &str, f32); 5] = [
    (t::HOP_H, 19.0, "A", "H", 0.022),
    (t::HOP_E, 19.68, "H", "E", 0.02),
    (t::HOP_L1, 20.35, "E", "L", 0.03),
    (t::HOP_L2, 20.85, "L", "L", 0.012),
    (t::HOP_O, 21.3, "L", "O", 0.012),
];

/// A key the cursor lands on: how far it is pushed down (m) and how much
/// its backlight glows, from anim.bake's key events.
pub fn key_press(label: &str, tt: f32) -> (f32, f32) {
    let mut events = vec![("A", t::LAND)];
    events.extend(HOPS.iter().map(|h| (h.3, h.1)));
    const KEYS: [(f32, f32, f32); 5] = [(-0.05, 0.0, 0.0), (0.0, -0.0008, 1.0), (0.18, -0.0006, 1.0), (0.45, 0.0, 0.7), (2.0, 0.0, 0.0)];
    let mut out = (0.0f32, 0.0f32);
    for (lab, tl) in events {
        if lab != label || tt < tl - 0.05 || tt > tl + 2.0 {
            continue;
        }
        let dt = tt - tl;
        for w in KEYS.windows(2) {
            if dt >= w[0].0 && dt <= w[1].0 {
                let u = (dt - w[0].0) / (w[1].0 - w[0].0);
                out = (lerp(w[0].1, w[1].1, u), lerp(w[0].2, w[1].2, u));
            }
        }
    }
    out
}
