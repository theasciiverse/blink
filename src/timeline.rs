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
    // the film's push output and next prompt; the cut's longer push replaces them
    #[allow(dead_code)]
    pub const OUT2: f32 = 4.15;
    #[allow(dead_code)]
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
    pub const MUG_PEEK: f32 = 24.0;
    pub const STARTLE: f32 = 25.0;
    pub const TAP: f32 = 26.1;
    pub const BACKUP: f32 = 27.0;
    pub const BUMP: f32 = 27.6;
    pub const EDGE: f32 = 28.72;
    pub const FALL: f32 = 28.95;
    pub const CLATTER: f32 = 29.35;
    pub const CLIMB: f32 = 31.6;
    pub const TOP: f32 = 35.9;
    pub const LEAP: f32 = 39.4;
    pub const SILL: f32 = 40.55;
    pub const OUT: f32 = 43.3;
    pub const JUMP: f32 = 45.0;
    pub const GAP: f32 = 67.45;
    pub const INSIDE: f32 = 67.6;
    pub const DIVE: f32 = 69.2;
    pub const DOOR_OPEN: f32 = 69.8;
    pub const SIT: f32 = 72.0;
    pub const TYPE3: f32 = 73.0;
    pub const ENTER3: f32 = 74.3;
    pub const OUT3: f32 = 74.45;
    pub const PROMPT4: f32 = 74.6;
    pub const WINK: f32 = 77.4;
    pub const TITLE: f32 = 78.6;
}

/// The film's shots: (name, start, end).
pub const SHOTS: &[(&str, f32, f32)] = &[
    ("S01_desk", 0.0, 7.8),
    ("S02_screen", 7.8, 10.5),
    ("S03_macro", 10.5, 14.75),
    ("S04_landing", 14.75, 18.4),
    ("S05_hops", 18.4, 20.25),
    ("S05b_text", 20.25, 21.45),
    ("S05c_off", 21.45, 22.0),
    ("S06_mug", 22.0, 27.05),
    ("S07_pen", 27.05, 31.6),
    ("S08_climb", 31.6, 35.9),
    ("S09_top", 35.9, 40.55),
    ("S10_gap", 40.55, 43.4),
    ("S11_ledge", 43.4, 50.0),
    ("S12_roofs", 50.0, 58.8),
    ("S13_dawn", 58.8, 63.0),
    ("S14_race", 63.0, 67.55),
    ("S15_home", 67.55, 69.95),
    ("S16_return", 69.95, 75.6),
    ("S17_wink", 75.6, 78.6),
    ("S18_title", 78.6, 84.0),
];

/// The film's end, in its own time.
pub const END: f32 = 84.0;

// ---------------------------------------------------------------- the cut

/// blink as played here departs from the film (DESIGN.md, "The opening,
/// second take"): it starts on the viewer's terminal, pulls back to the
/// laptop's screen alone on black, lights the room around it, and holds
/// on the screen while the build reports in. That time is inserted into
/// the film's clock: (film time it is inserted at, seconds inserted).
/// Everything ported from the film runs on film time; the session on the
/// laptop's screen and the new camera run on the cut's time. The last
/// holds on `git status` at 1:1, so its untracked `world/` (the film's
/// punchline) is there long enough to read: the film gives it a second.
pub const INSERTS: [(f32, f32); 3] = [(4.3, 12.9), (10.4, 4.0), (75.2, 3.0)];

/// The cut's own beats, in its seconds.
pub mod cut {
    /// The pull back from 1:1, slow: the screen shrinks, on black, to
    /// where it sits in S01.
    pub const ZOOM0: f32 = 8.2;
    pub const ZOOM1: f32 = 13.7;
    /// The room comes up around the screen; then the film's S01 resumes at
    /// 4.3 s (INSERTS).
    pub const FADE0: f32 = 14.2;
    pub const FADE1: f32 = 17.2;
    /// gh leaves the alternate screen: the run is done (in the hold on the
    /// screen at 1:1, film 10.4 = cut 23.3 to 27.3).
    pub const ALT_OFF: f32 = 25.5;
}

/// Film time at cut time `s` (held still through each insert).
pub fn film(s: f32) -> f32 {
    let mut off = 0.0;
    for (at, d) in INSERTS {
        if s < at + off {
            return s - off;
        }
        if s < at + off + d {
            return at;
        }
        off += d;
    }
    s - off
}

/// Cut time of film time `tt` (the start of a hold, at an insert).
pub fn cut_of(tt: f32) -> f32 {
    tt + INSERTS.iter().filter(|i| i.0 < tt).map(|i| i.1).sum::<f32>()
}

/// Ours after the film's end, on the title: Asciiverse's line (title.rs).
pub const TAIL: f32 = 3.0;

/// Where the cut ends.
pub fn end() -> f32 {
    cut_of(END + TAIL)
}

/// The light in the room at cut time `s`: (the screen's light on the room,
/// everything else), each 0 to 1. Dark through the pull back; the screen's
/// own glow finds the programmer's hands and face first, then the room.
pub fn lit(s: f32) -> (f32, f32) {
    (smooth(inv(cut::FADE0, cut::FADE0 + 1.4, s)), smooth(inv(cut::FADE0 + 0.7, cut::FADE1, s)))
}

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

/// gh's colours (bold is the typed white).
pub const YELLOW: ([f32; 3], f32) = ([1.0, 0.78, 0.22], 3.0);
pub const GREEN: ([f32; 3], f32) = DOLLAR;
pub const CYAN: ([f32; 3], f32) = TILDE;

/// The laptop's terminal: 80 columns by 24 rows.
pub const ROWS: i32 = 24;

/// Where the prompt is when the cursor wakes, on the screen: the bottom
/// row, since the build's report scrolled the session up. (The film has
/// it at row 12 of a session that never scrolls.)
pub const HOME: (i32, i32) = (4, ROWS - 1);

/// The prompt's row in the whole session, scrolled-off rows included.
const HOME_ROW: i32 = 37;

#[derive(Clone, Copy)]
pub struct Ch {
    pub col: i32,
    /// The row in the session (the main screen counts every row ever
    /// printed; the alternate screen counts from its own top).
    pub row: i32,
    pub ch: char,
    pub colour: ([f32; 3], f32),
    pub on: f32,
    pub off: f32,
    /// On gh's alternate screen rather than the main one.
    pub alt: bool,
}

/// The laptop's session, in the cut's time (`film`): the film's own
/// session up to `git push`, then the end of the programmer's day, which is
/// new: the push itself, `gh run watch` on the alternate screen with the
/// build's steps ticking over, and its report when the run is done. The
/// programmer leaves while it builds; the report scrolls the session up
/// and leaves the prompt on the bottom row, where the cursor wakes.
pub struct Term {
    pub chars: Vec<Ch>,
    /// Keystrokes: `git commit`, `git push`, `gh run watch`, `git status`.
    keys: [Vec<f32>; 4],
    /// Enter after each of those.
    enter: [f32; 4],
    /// When each new prompt appeared.
    prompts: Vec<f32>,
    /// gh's alternate screen: from, to.
    pub alt: (f32, f32),
    /// The hops' "hello", deleted when the cursor comes home.
    hello_del: [f32; 5],
}

impl Term {
    pub fn new() -> Term {
        let mut chars = Vec::new();
        let line = |chars: &mut Vec<Ch>, row: i32, col: i32, s: &str, colour, on: f32, off: f32| {
            for (i, ch) in s.chars().enumerate() {
                if ch != ' ' {
                    chars.push(Ch { col: col + i as i32, row, ch, colour, on, off, alt: false });
                }
            }
        };
        let prompt = |chars: &mut Vec<Ch>, row: i32, on: f32| {
            chars.push(Ch { col: 0, row, ch: '~', colour: TILDE, on, off: 1e9, alt: false });
            chars.push(Ch { col: 2, row, ch: '$', colour: DOLLAR, on, off: 1e9, alt: false });
        };
        let typed = |chars: &mut Vec<Ch>, row: i32, col0: i32, s: &str, t0: f32, cps: f32, seed: i64| -> Vec<f32> {
            let mut tt = t0;
            let mut times = Vec::new();
            for (i, ch) in s.chars().enumerate() {
                if ch != ' ' {
                    chars.push(Ch { col: col0 + i as i32, row, ch, colour: TYPED, on: tt, off: 1e9, alt: false });
                }
                times.push(tt);
                tt += (1.0 / cps) * (0.55 + 0.9 * hash1(seed * 977 + i as i64 * 31));
            }
            times
        };

        // the film's session, as it is
        line(&mut chars, 0, 0, "Last login: Wed Dec  9 23:41:07 on ttys001", DIM, -1.0, 1e9);
        for (row, body) in [(2, "> blink@2.0.0 test"), (3, "> node --test"), (4, "# pass 42"), (5, "# fail 0")] {
            line(&mut chars, row, 0, body, OUT, -1.0, 1e9);
        }
        for (row, cmd) in [(1, "npm test"), (6, "git add .")] {
            prompt(&mut chars, row, -1.0);
            line(&mut chars, row, 4, cmd, TYPED, -1.0, 1e9);
        }
        prompt(&mut chars, 7, -1.0);
        let k1 = typed(&mut chars, 7, 4, "git commit -m \"fix\"", t::TYPE1, 15.5, 1);
        line(&mut chars, 8, 0, "[main 3f9c2a1] fix", OUT, t::OUT1, 1e9);
        line(&mut chars, 9, 0, " 1 file changed, 1 insertion(+)", OUT, t::OUT1, 1e9);
        prompt(&mut chars, 10, t::PROMPT2);
        let k2 = typed(&mut chars, 10, 4, "git push", t::TYPE2, 13.0, 2);

        // the push, as git prints it (progress counts rewrite their line)
        let progress = |chars: &mut Vec<Ch>, row: i32, label: &str, n: usize, t0: f32, t1: f32, done: &str| {
            for i in 1..=n {
                let a = t0 + (t1 - t0) * (i - 1) as f32 / n as f32;
                let b = t0 + (t1 - t0) * i as f32 / n as f32;
                line(chars, row, 0, &format!("{label}: {:3}% ({i}/{n})", 100 * i / n), OUT, a, b);
            }
            line(chars, row, 0, &format!("{label}: 100% ({n}/{n}), {done}"), OUT, t1, 1e9);
        };
        let p0 = t::ENTER2 + 0.12;
        line(&mut chars, 11, 0, "Enumerating objects: 5, done.", OUT, p0, 1e9);
        progress(&mut chars, 12, "Counting objects", 5, p0 + 0.06, p0 + 0.3, "done.");
        line(&mut chars, 13, 0, "Delta compression using up to 8 threads", OUT, p0 + 0.34, 1e9);
        progress(&mut chars, 14, "Compressing objects", 3, p0 + 0.36, p0 + 0.5, "done.");
        progress(&mut chars, 15, "Writing objects", 3, p0 + 0.52, p0 + 0.95, "328 bytes | 328.00 KiB/s, done.");
        line(&mut chars, 16, 0, "Total 3 (delta 2), reused 0 (delta 0), pack-reused 0", OUT, p0 + 0.97, 1e9);
        line(&mut chars, 17, 0, "remote: Resolving deltas: 100% (2/2), completed with 2 local objects.", OUT, p0 + 1.45, 1e9);
        line(&mut chars, 18, 0, "To github.com:dev/blink.git", OUT, p0 + 1.7, 1e9);
        line(&mut chars, 19, 0, "   3f9c2a1..8b1e4d0  main -> main", OUT, p0 + 1.7, 1e9);
        let pg = p0 + 1.8;
        prompt(&mut chars, 20, pg);
        let kg = typed(&mut chars, 20, 4, "gh run watch", pg + 0.45, 11.0, 4);
        let enter_g = kg[kg.len() - 1] + 0.22;

        // gh run watch (cli/cli pkg/cmd/run/watch): the alternate screen,
        // redrawn at each refresh until the run is done, then its last
        // state printed on the main screen
        let alt = (enter_g + 0.35, cut::ALT_OFF);
        let steps = [
            "Set up job",
            "Run actions/checkout@v4",
            "Run actions/setup-node@v4",
            "Run npm ci",
            "Run npm run build",
            "Run npm test",
            "Post Run actions/setup-node@v4",
            "Post Run actions/checkout@v4",
            "Complete job",
        ];
        let jobs_at = alt.0 + 2.3;
        let steps_at = jobs_at + 1.0;
        // each step's tick, in the cut's time: the first four through the
        // pull back and the room coming up; the programmer goes once the
        // build is under way, and the rest come in after
        let done = [steps_at + 0.6, steps_at + 1.9, steps_at + 3.1, 15.4, cut_of(7.1), cut_of(9.2), 23.8, 24.3, 24.8];
        let gl = |chars: &mut Vec<Ch>, row: i32, col: i32, s: &str, colour, on: f32, off: f32| {
            for (i, ch) in s.chars().enumerate() {
                if ch != ' ' {
                    chars.push(Ch { col: col + i as i32, row, ch, colour, on, off, alt: true });
                }
            }
        };
        let (a0, a1) = alt;
        gl(&mut chars, 0, 0, "Refreshing run status every 3 seconds. Press Ctrl+C to quit.", TYPED, a0, a1);
        gl(&mut chars, 2, 0, "*", YELLOW, a0, a1);
        gl(&mut chars, 2, 2, "main", TYPED, a0, a1);
        gl(&mut chars, 2, 7, "CI \u{b7}", OUT, a0, a1);
        gl(&mut chars, 2, 12, "12838390117", CYAN, a0, a1);
        gl(&mut chars, 3, 0, "Triggered via push less than a minute ago", OUT, a0, a1);
        gl(&mut chars, 5, 0, "JOBS", TYPED, jobs_at, a1);
        gl(&mut chars, 6, 0, "*", YELLOW, jobs_at, a1);
        gl(&mut chars, 6, 2, "build", TYPED, jobs_at, a1);
        gl(&mut chars, 6, 8, "(ID", OUT, jobs_at, a1);
        gl(&mut chars, 6, 12, "35791626354", CYAN, jobs_at, a1);
        gl(&mut chars, 6, 23, ")", OUT, jobs_at, a1);
        for (i, (s, d)) in steps.iter().zip(done).enumerate() {
            let row = 7 + i as i32;
            gl(&mut chars, row, 2, "*", YELLOW, steps_at, d);
            gl(&mut chars, row, 2, "\u{2713}", GREEN, d, a1);
            gl(&mut chars, row, 4, s, OUT, steps_at, a1);
        }

        // the report on the main screen: the last state, then the verdict
        let r = 21;
        let at = cut::ALT_OFF;
        line(&mut chars, r, 0, "\u{2713}", GREEN, at, 1e9);
        line(&mut chars, r, 2, "main", TYPED, at, 1e9);
        line(&mut chars, r, 7, "CI \u{b7}", OUT, at, 1e9);
        line(&mut chars, r, 12, "12838390117", CYAN, at, 1e9);
        line(&mut chars, r + 1, 0, "Triggered via push about 1 minute ago", OUT, at, 1e9);
        line(&mut chars, r + 3, 0, "JOBS", TYPED, at, 1e9);
        line(&mut chars, r + 4, 0, "\u{2713}", GREEN, at, 1e9);
        line(&mut chars, r + 4, 2, "build in 1m12s", TYPED, at, 1e9);
        line(&mut chars, r + 4, 17, "(ID", OUT, at, 1e9);
        line(&mut chars, r + 4, 21, "35791626354", CYAN, at, 1e9);
        line(&mut chars, r + 4, 32, ")", OUT, at, 1e9);
        for (i, s) in steps.iter().enumerate() {
            line(&mut chars, r + 5 + i as i32, 2, "\u{2713}", GREEN, at, 1e9);
            line(&mut chars, r + 5 + i as i32, 4, s, OUT, at, 1e9);
        }
        let v = r + 5 + steps.len() as i32 + 1;
        line(&mut chars, v, 0, "\u{2713}", GREEN, at, 1e9);
        line(&mut chars, v, 2, "Run", OUT, at, 1e9);
        line(&mut chars, v, 6, "CI", TYPED, at, 1e9);
        line(&mut chars, v, 9, "(", OUT, at, 1e9);
        line(&mut chars, v, 10, "12838390117", CYAN, at, 1e9);
        line(&mut chars, v, 21, ") completed with 'success'", OUT, at, 1e9);
        assert_eq!(v + 1, HOME_ROW);
        let pr = cut::ALT_OFF + 0.05;
        prompt(&mut chars, HOME_ROW, pr);

        // the film again, on the prompt where the cursor wakes
        let hello_times = [19.0, 19.68, 20.35, 20.85, 21.3].map(cut_of);
        let hello_del = [69.36, 69.47, 69.58, 69.69, 69.8].map(cut_of);
        for (i, ch) in "hello".chars().enumerate() {
            chars.push(Ch { col: 4 + i as i32, row: HOME_ROW, ch, colour: TYPED, on: hello_times[i], off: hello_del[4 - i], alt: false });
        }
        let k3 = typed(&mut chars, HOME_ROW, 4, "git status", cut_of(t::TYPE3), 9.5, 3);
        let (out3, prompt4) = (cut_of(t::OUT3), cut_of(t::PROMPT4));
        line(&mut chars, HOME_ROW + 1, 0, "On branch main", OUT, out3, 1e9);
        line(&mut chars, HOME_ROW + 2, 0, "Untracked files:", OUT, out3, 1e9);
        line(&mut chars, HOME_ROW + 3, 0, "        world/", RED, out3, 1e9);
        prompt(&mut chars, HOME_ROW + 5, prompt4);
        Term {
            chars,
            keys: [k1, k2, kg, k3],
            enter: [t::ENTER1, t::ENTER2, enter_g, cut_of(t::ENTER3)],
            prompts: vec![t::PROMPT2, pg, pr, prompt4],
            alt,
            hello_del,
        }
    }

    fn on_alt(&self, s: f32) -> bool {
        (self.alt.0..self.alt.1).contains(&s)
    }

    /// The cursor's (col, row) in the session.
    fn insertion_raw(&self, s: f32) -> (i32, i32) {
        let n = |k: usize| self.keys[k].iter().filter(|&&x| x <= s).count() as i32;
        let e = &self.enter;
        if self.on_alt(s) {
            let last = self.chars.iter().filter(|c| c.alt && s >= c.on && s < c.off).map(|c| c.row).max().unwrap_or(0);
            return (0, last + 1);
        }
        let (pg, pr, p4) = (self.prompts[1], self.prompts[2], self.prompts[3]);
        if s < t::TYPE1 {
            (4, 7)
        } else if s < e[0] {
            (4 + n(0), 7)
        } else if s < t::PROMPT2 {
            (0, 8)
        } else if s < e[1] {
            (4 + n(1), 10)
        } else if s < pg {
            let last = self.chars.iter().filter(|c| !c.alt && c.row > 10 && s >= c.on && s < c.off).map(|c| c.row).max().unwrap_or(10);
            (0, last + 1)
        } else if s < e[2] {
            (4 + n(2), 20)
        } else if s < pr {
            (0, 21)
        } else if s < cut_of(t::DIVE) {
            (HOME.0, HOME_ROW)
        } else if s < self.hello_del[0] {
            (9, HOME_ROW)
        } else if s < self.keys[3][0] {
            (9 - self.hello_del.iter().filter(|&&d| d <= s).count() as i32, HOME_ROW)
        } else if s < e[3] {
            (4 + n(3), HOME_ROW)
        } else if s < p4 {
            (0, HOME_ROW + 1)
        } else {
            (4, HOME_ROW + 5)
        }
    }

    /// How far the main screen has scrolled: the lowest row printed so
    /// far, or the cursor's, kept on screen.
    fn scroll(&self, s: f32) -> i32 {
        let printed = self.chars.iter().filter(|c| !c.alt && c.on <= s).map(|c| c.row).max().unwrap_or(0);
        let cur = if self.on_alt(s) { 0 } else { self.insertion_raw(s).1 };
        (printed.max(cur) - (ROWS - 1)).max(0)
    }

    /// The characters on screen at cut time `s`, in screen rows.
    pub fn visible(&self, s: f32) -> Vec<Ch> {
        let alt = self.on_alt(s);
        let sc = if alt { 0 } else { self.scroll(s) };
        self.chars
            .iter()
            .filter(|c| c.alt == alt && s >= c.on && s < c.off)
            .map(|c| Ch { row: c.row - sc, ..*c })
            .filter(|c| (0..ROWS).contains(&c.row))
            .collect()
    }

    /// (col, row) of the insertion point, on screen.
    pub fn insertion(&self, s: f32) -> (i32, i32) {
        let (c, r) = self.insertion_raw(s);
        (c, if self.on_alt(s) { r } else { r - self.scroll(s) })
    }

    fn last_key(&self, s: f32) -> f32 {
        self.keys
            .iter()
            .flatten()
            .chain(self.enter.iter())
            .chain(self.prompts.iter())
            .chain([self.alt.0, cut_of(t::DIVE)].iter())
            .chain(self.hello_del.iter())
            .copied()
            .filter(|&k| k <= s)
            .fold(-10.0, f32::max)
    }

    /// The 2D block cursor: on or off, blinking after each keystroke.
    pub fn block_glow(&self, s: f32) -> f32 {
        if (cut_of(t::POP)..cut_of(t::DIVE)).contains(&s) {
            return 0.0;
        }
        if (cut_of(t::WAKE)..cut_of(t::POP)).contains(&s) {
            return 1.0;
        }
        let since = s - self.last_key(s);
        let mut g = if since < 0.53 { 1.0 } else if (since - 0.53) % 1.06 < 0.53 { 0.0 } else { 1.0 };
        for tw in [t::WINK, t::WINK + 0.26].map(cut_of) {
            if tw <= s && s < tw + 0.12 {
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
/// They breathe on the cut's clock `s`, so they go on breathing while the
/// film's clock holds.
pub fn person(tt: f32, s: f32) -> ([f32; 3], bool) {
    let seat = [-0.05, -0.50, 0.70];
    let away = [-1.4, -0.9, 0.95];
    let up = [seat[0], seat[1] - 0.15, seat[2] + 0.32];
    let mix = |a: [f32; 3], b: [f32; 3], u: f32| [lerp(a[0], b[0], u), lerp(a[1], b[1], u), lerp(a[2], b[2], u)];
    if tt < t::STAND {
        return ([seat[0], seat[1], seat[2] + 0.004 * (s * 2.2).sin()], true);
    }
    if tt < t::WALK {
        return (mix(seat, up, smooth(inv(t::STAND, t::WALK, tt))), true);
    }
    if tt < 7.0 {
        return (mix(up, away, smooth(inv(t::WALK, 7.0, tt))), true);
    }
    if tt < 70.2 {
        return ([away[0], away[1], away[2] - 3.0], false);
    }
    // back from the door at the end, and sits down again
    if tt < t::SIT {
        return (mix(mix(away, up, smooth(inv(70.2, 71.4, tt))), seat, smooth(inv(71.4, t::SIT, tt))), true);
    }
    ([seat[0], seat[1], seat[2] + 0.004 * (s * 2.2).sin()], true)
}

/// The hallway light: on until the door closes behind the programmer, and
/// again when they come back.
pub fn hallway(tt: f32) -> f32 {
    clamp01(1.0 - smooth(inv(t::DOOR - 0.15, t::DOOR + 0.05, tt)) + smooth(inv(t::DOOR_OPEN, t::DOOR_OPEN + 0.5, tt)))
}

/// How far the dawn has come (anim.bake's dawn_mix): 0 at night, 0.75 at most.
pub fn dawn(tt: f32) -> f32 {
    0.75 * smooth(inv(59.5, 66.5, tt))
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
