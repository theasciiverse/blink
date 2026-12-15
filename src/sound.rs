//! blink's sound: the film's own cue sheet (Apoorv Darshan's
//! `audio/cues.json`, with his mix's levels from `audio/mix.py`), played on
//! the cut's clock. The sounds are ours, made on beast (`sound/gen.py`,
//! chosen and levelled by `sound/pick.py`) and embedded in the binary.
//!
//! One mixer serves both the live stream (`start`) and an offline render
//! (`--mix=FILE.wav`), so what is measured is what plays.

use crate::timeline;

/// A cue in the film's own time: when, which sound, for how long (a sound
/// with a length is trimmed and faded to it, as mix.py does), and how many
/// times at what spacing.
struct Cue {
    t: f32,
    name: &'static str,
    dur: Option<f32>,
    repeat: (u32, f32),
}

/// The film's cue sheet, as its Blender build wrote it.
const CUES: &[Cue] = &[
    Cue { t: 0.0, name: "rain_room", dur: Some(43.400), repeat: (1, 0.0) },
    Cue { t: 1.2, name: "typing_a", dur: Some(1.245), repeat: (1, 0.0) },
    Cue { t: 2.55, name: "enter", dur: None, repeat: (1, 0.0) },
    Cue { t: 3.05, name: "typing_b", dur: Some(0.587), repeat: (1, 0.0) },
    Cue { t: 3.75, name: "enter", dur: None, repeat: (1, 0.0) },
    Cue { t: 5.0, name: "chair_stand", dur: None, repeat: (1, 0.0) },
    Cue { t: 5.7, name: "footsteps_away", dur: Some(1.900), repeat: (1, 0.0) },
    Cue { t: 7.6, name: "door_close", dur: None, repeat: (1, 0.0) },
    Cue { t: 11.0, name: "chirp_curious", dur: None, repeat: (1, 0.0) },
    Cue { t: 12.5, name: "lcd_press", dur: None, repeat: (1, 0.0) },
    Cue { t: 13.35, name: "lcd_press_hard", dur: None, repeat: (1, 0.0) },
    Cue { t: 14.4, name: "pop", dur: None, repeat: (1, 0.0) },
    Cue { t: 14.85, name: "tiny_land", dur: None, repeat: (1, 0.0) },
    Cue { t: 16.2, name: "chirp_dazed", dur: None, repeat: (1, 0.0) },
    Cue { t: 17.95, name: "chirp_wow", dur: None, repeat: (1, 0.0) },
    Cue { t: 19.0, name: "key_click", dur: None, repeat: (1, 0.0) },
    Cue { t: 19.68, name: "key_click", dur: None, repeat: (1, 0.0) },
    Cue { t: 20.35, name: "key_click", dur: None, repeat: (1, 0.0) },
    Cue { t: 20.85, name: "key_click", dur: None, repeat: (1, 0.0) },
    Cue { t: 21.3, name: "key_click", dur: None, repeat: (1, 0.0) },
    Cue { t: 21.35, name: "chirp_happy", dur: None, repeat: (1, 0.0) },
    Cue { t: 21.75, name: "tiny_whoosh", dur: None, repeat: (1, 0.0) },
    Cue { t: 22.25, name: "tiny_land_wood", dur: None, repeat: (1, 0.0) },
    Cue { t: 25.0, name: "chirp_startle", dur: None, repeat: (1, 0.0) },
    Cue { t: 26.1, name: "mug_ding", dur: None, repeat: (1, 0.0) },
    Cue { t: 26.6, name: "chirp_giggle", dur: None, repeat: (1, 0.0) },
    Cue { t: 27.6, name: "pen_bump", dur: None, repeat: (1, 0.0) },
    Cue { t: 27.65, name: "pen_roll", dur: Some(1.300), repeat: (1, 0.0) },
    Cue { t: 28.95, name: "chirp_uhoh", dur: None, repeat: (1, 0.0) },
    Cue { t: 29.35, name: "pen_clatter", dur: None, repeat: (1, 0.0) },
    Cue { t: 30.25, name: "chirp_worried", dur: None, repeat: (1, 0.0) },
    Cue { t: 31.0, name: "chirp_sigh", dur: None, repeat: (1, 0.0) },
    Cue { t: 32.2, name: "climb_scramble", dur: Some(3.500), repeat: (1, 0.0) },
    Cue { t: 36.4, name: "chirp_awe", dur: None, repeat: (1, 0.0) },
    Cue { t: 39.4, name: "leap_whoosh", dur: None, repeat: (1, 0.0) },
    Cue { t: 40.55, name: "tiny_land_wood", dur: None, repeat: (1, 0.0) },
    Cue { t: 41.0, name: "window_draft", dur: Some(2.500), repeat: (1, 0.0) },
    Cue { t: 42.3, name: "squeeze", dur: None, repeat: (1, 0.0) },
    Cue { t: 42.92, name: "pop_small", dur: None, repeat: (1, 0.0) },
    Cue { t: 43.3, name: "tiny_land", dur: None, repeat: (1, 0.0) },
    Cue { t: 43.4, name: "city_ambience", dur: Some(24.000), repeat: (1, 0.0) },
    Cue { t: 44.0, name: "chirp_gulp", dur: None, repeat: (1, 0.0) },
    Cue { t: 45.0, name: "leap_whoosh", dur: None, repeat: (1, 0.0) },
    Cue { t: 46.1, name: "fly_whoosh", dur: None, repeat: (1, 0.0) },
    Cue { t: 47.4, name: "car_pass", dur: None, repeat: (1, 0.0) },
    Cue { t: 50.4, name: "fly_whoosh", dur: None, repeat: (1, 0.0) },
    Cue { t: 54.0, name: "fly_whoosh", dur: None, repeat: (1, 0.0) },
    Cue { t: 57.6, name: "fly_whoosh", dur: None, repeat: (1, 0.0) },
    Cue { t: 60.8, name: "birds_dawn", dur: Some(6.000), repeat: (1, 0.0) },
    Cue { t: 61.6, name: "chirp_alarm", dur: None, repeat: (1, 0.0) },
    Cue { t: 63.0, name: "fly_whoosh", dur: None, repeat: (1, 0.0) },
    Cue { t: 65.6, name: "fly_whoosh", dur: None, repeat: (1, 0.0) },
    Cue { t: 67.2, name: "squeeze_fast", dur: None, repeat: (1, 0.0) },
    Cue { t: 67.6, name: "rain_room", dur: Some(11.000), repeat: (1, 0.0) },
    Cue { t: 69.2, name: "screen_dive", dur: None, repeat: (1, 0.0) },
    Cue { t: 69.36, name: "backspace", dur: None, repeat: (5, 0.11) },
    Cue { t: 69.8, name: "door_open", dur: None, repeat: (1, 0.0) },
    Cue { t: 70.3, name: "footsteps_return", dur: Some(1.600), repeat: (1, 0.0) },
    Cue { t: 72.0, name: "chair_sit", dur: None, repeat: (1, 0.0) },
    Cue { t: 73.0, name: "typing_c", dur: Some(1.012), repeat: (1, 0.0) },
    Cue { t: 74.3, name: "enter", dur: None, repeat: (1, 0.0) },
    Cue { t: 77.4, name: "chirp_wink", dur: None, repeat: (1, 0.0) },
    Cue { t: 79.35, name: "title_key", dur: None, repeat: (1, 0.0) },
    Cue { t: 79.52, name: "title_key", dur: None, repeat: (1, 0.0) },
    Cue { t: 79.67, name: "title_key", dur: None, repeat: (1, 0.0) },
    Cue { t: 79.86, name: "title_key", dur: None, repeat: (1, 0.0) },
    Cue { t: 80.02, name: "title_key", dur: None, repeat: (1, 0.0) },
];

/// The sounds, one take of each (sound/picks.txt).
const FX: &[(&str, &[u8])] = &[
    ("birds_dawn", include_bytes!("../sound/fx/birds_dawn.ogg")),
    ("car_pass", include_bytes!("../sound/fx/car_pass.ogg")),
    ("chair_sit", include_bytes!("../sound/fx/chair_sit.ogg")),
    ("chair_stand", include_bytes!("../sound/fx/chair_stand.ogg")),
    ("chirp_alarm", include_bytes!("../sound/fx/chirp_alarm.ogg")),
    ("chirp_awe", include_bytes!("../sound/fx/chirp_awe.ogg")),
    ("chirp_curious", include_bytes!("../sound/fx/chirp_curious.ogg")),
    ("chirp_dazed", include_bytes!("../sound/fx/chirp_dazed.ogg")),
    ("chirp_giggle", include_bytes!("../sound/fx/chirp_giggle.ogg")),
    ("chirp_gulp", include_bytes!("../sound/fx/chirp_gulp.ogg")),
    ("chirp_happy", include_bytes!("../sound/fx/chirp_happy.ogg")),
    ("chirp_sigh", include_bytes!("../sound/fx/chirp_sigh.ogg")),
    ("chirp_startle", include_bytes!("../sound/fx/chirp_startle.ogg")),
    ("chirp_uhoh", include_bytes!("../sound/fx/chirp_uhoh.ogg")),
    ("chirp_wink", include_bytes!("../sound/fx/chirp_wink.ogg")),
    ("chirp_worried", include_bytes!("../sound/fx/chirp_worried.ogg")),
    ("chirp_wow", include_bytes!("../sound/fx/chirp_wow.ogg")),
    ("city_ambience", include_bytes!("../sound/fx/city_ambience.ogg")),
    ("climb_scramble", include_bytes!("../sound/fx/climb_scramble.ogg")),
    ("door_close", include_bytes!("../sound/fx/door_close.ogg")),
    ("door_open", include_bytes!("../sound/fx/door_open.ogg")),
    ("enter", include_bytes!("../sound/fx/enter.ogg")),
    ("fly_whoosh", include_bytes!("../sound/fx/fly_whoosh.ogg")),
    ("footsteps_away", include_bytes!("../sound/fx/footsteps_away.ogg")),
    ("footsteps_return", include_bytes!("../sound/fx/footsteps_return.ogg")),
    ("key_click", include_bytes!("../sound/fx/key_click.ogg")),
    ("lcd_press", include_bytes!("../sound/fx/lcd_press.ogg")),
    ("lcd_press_hard", include_bytes!("../sound/fx/lcd_press_hard.ogg")),
    ("leap_whoosh", include_bytes!("../sound/fx/leap_whoosh.ogg")),
    ("mug_ding", include_bytes!("../sound/fx/mug_ding.ogg")),
    ("pen_bump", include_bytes!("../sound/fx/pen_bump.ogg")),
    ("pen_clatter", include_bytes!("../sound/fx/pen_clatter.ogg")),
    ("pen_roll", include_bytes!("../sound/fx/pen_roll.ogg")),
    ("pop", include_bytes!("../sound/fx/pop.ogg")),
    ("pop_small", include_bytes!("../sound/fx/pop_small.ogg")),
    ("rain_room", include_bytes!("../sound/fx/rain_room.ogg")),
    ("screen_dive", include_bytes!("../sound/fx/screen_dive.ogg")),
    ("squeeze", include_bytes!("../sound/fx/squeeze.ogg")),
    ("squeeze_fast", include_bytes!("../sound/fx/squeeze_fast.ogg")),
    ("tiny_land", include_bytes!("../sound/fx/tiny_land.ogg")),
    ("tiny_land_wood", include_bytes!("../sound/fx/tiny_land_wood.ogg")),
    ("tiny_whoosh", include_bytes!("../sound/fx/tiny_whoosh.ogg")),
    ("typing_a", include_bytes!("../sound/fx/typing_a.ogg")),
    ("typing_b", include_bytes!("../sound/fx/typing_b.ogg")),
    ("typing_c", include_bytes!("../sound/fx/typing_c.ogg")),
    ("window_draft", include_bytes!("../sound/fx/window_draft.ogg")),
];

/// Two cues reuse the key click (mix.py's ALIAS).
fn clip_name(cue: &str) -> &str {
    match cue {
        "title_key" | "backspace" => "key_click",
        n => n,
    }
}

/// mix.py's levels, matched by the start of a sound's name.
fn gain_db(name: &str) -> f32 {
    const GAIN_DB: &[(&str, f32)] = &[
        ("chirp", -1.0), ("typing", -7.0), ("enter", -6.0), ("key_click", -9.0), ("chair", -7.0), ("footsteps", -8.0),
        ("door", -7.0), ("lcd", -6.0), ("pop", -4.0), ("tiny", -6.0), ("mug_ding", -4.0), ("pen", -4.0), ("climb", -9.0),
        ("leap", -7.0), ("window_draft", -12.0), ("squeeze", -6.0), ("fly_whoosh", -5.0), ("car_pass", -11.0),
        ("birds_dawn", -13.0), ("screen_dive", -5.0), ("rain_room", -17.0), ("city_ambience", -11.0),
    ];
    GAIN_DB.iter().find(|g| name.starts_with(g.0)).map_or(-6.0, |g| g.1)
}

/// Looped to fill their cue (mix.py's LOOPS), crossfaded over this long.
const LOOPS: &[&str] = &["rain_room"];
const LOOP_XFADE: f64 = 1.0;

/// The whole mix, on top of mix.py's levels (every sound is levelled to
/// -16 LUFS by pick.py): the effects alone at about -19.6 LUFS, peaks near
/// -1 dBFS, room left for a score. Measured on the render (`--mix`).
const MASTER_DB: f32 = 3.0;

/// The score: one piece across the cut (sound/score.py: Stable Audio 3
/// Small Music, in the film's sections, ridden towards their loudness, at
/// -16 LUFS like the effects).
const SCORE: &[u8] = include_bytes!("../sound/score.ogg");

/// The score sits well under the effects (David: the effects are to be
/// heard clearly): measured, the score alone is about 12 dB under the
/// effects alone (-31.6 against -19.6 LUFS, ducking included), stepping
/// 6 dB further aside under each sharp effect.
const SCORE_DB: f32 = -13.0;

/// Under an effect the score steps aside by up to this much, following the
/// effects' peaks: not at all below DUCK_FROM (the rain and the city peak
/// around -27 dB, so the beds leave it be), fully from DUCK_FULL (the
/// chirps, clicks and dings peak at -5 to 0 dB).
const DUCK_DB: f32 = 6.0;
const DUCK_FROM: f32 = -22.0;
const DUCK_FULL: f32 = -10.0;
/// The duck's envelope: per 10 ms, rising in 20 ms, falling in 400 ms.
const DUCK_STEP: f64 = 0.01;

/// mix.py's own moves on the score, in film time: it halves as the
/// programmer comes back (over 1.2 s from 68.6), and blooms again for
/// world/ (over 1.6 s from 73.2).
fn score_move(cut: f64) -> f32 {
    let (a, b) = (timeline::cut_of(68.6) as f64, timeline::cut_of(73.2) as f64);
    let ramp = |t: f64, d: f64| ((cut - t) / d).clamp(0.0, 1.0) as f32;
    1.0 - 0.5 * ramp(a, 1.2) + 0.5 * ramp(b, 1.6)
}

/// The rate the sounds are stored at.
pub const RATE: u32 = 48000;

struct Clip {
    /// stereo, interleaved, at RATE
    data: Vec<f32>,
}

impl Clip {
    fn frames(&self) -> usize {
        self.data.len() / 2
    }

    fn at(&self, i: usize) -> [f32; 2] {
        [self.data[2 * i], self.data[2 * i + 1]]
    }
}

struct Event {
    /// cut seconds
    start: f64,
    clip: usize,
    gain: f32,
    /// (window, fade in, fade out), in cut seconds, for a cue with a length
    window: Option<(f64, f64, f64)>,
    looped: bool,
}

pub struct Mixer {
    clips: Vec<Clip>,
    events: Vec<Event>,
    score: Clip,
    /// the score's duck, as a gain per DUCK_STEP of cut time
    duck: Vec<f32>,
}

fn decode(bytes: &[u8]) -> Clip {
    let mut r = lewton::inside_ogg::OggStreamReader::new(std::io::Cursor::new(bytes)).expect("an Ogg Vorbis sound");
    assert_eq!(r.ident_hdr.audio_sample_rate, RATE, "sounds are stored at {RATE} Hz");
    let ch = r.ident_hdr.audio_channels as usize;
    let mut data = Vec::new();
    while let Some(p) = r.read_dec_packet_itl().expect("a readable sound") {
        for f in p.chunks(ch) {
            data.push(f[0] as f32 / 32768.0);
            data.push(f[ch.min(2) - 1] as f32 / 32768.0);
        }
    }
    Clip { data }
}

impl Mixer {
    pub fn new() -> Mixer {
        let clips: Vec<Clip> = FX.iter().map(|f| decode(f.1)).collect();
        let mut events = Vec::new();
        for c in CUES {
            let name = clip_name(c.name);
            let clip = FX.iter().position(|f| f.0 == name).unwrap_or_else(|| panic!("no sound for cue {}", c.name));
            let looped = LOOPS.contains(&name);
            for k in 0..c.repeat.0 {
                let t = c.t + k as f32 * c.repeat.1;
                let start = timeline::cut_of(t) as f64;
                // a length runs on the cut's clock, so a bed lasts through the
                // cut's inserts (the rain under the opening's pull back)
                let window = c.dur.map(|d| {
                    let d = timeline::cut_of(t + d) as f64 - start;
                    let fade = if looped || name.contains("ambience") { (d * 0.25).min(1.5) } else { 0.12 };
                    (d + 0.15, fade.min(0.6), fade)
                });
                let gain = 10f32.powf((gain_db(c.name) + MASTER_DB) / 20.0);
                events.push(Event { start, clip, gain, window, looped });
            }
        }
        let mut m = Mixer { clips, events, score: decode(SCORE), duck: Vec::new() };
        m.duck = m.duck_envelope();
        m
    }

    /// How far the score steps aside, per DUCK_STEP: the effects alone,
    /// rendered once at a low rate, through a peak follower.
    fn duck_envelope(&self) -> Vec<f32> {
        let rate = 4800;
        let end = timeline::end() as f64 + 1.0;
        let mut fx = vec![0f32; 2 * (end * rate as f64) as usize];
        self.render_fx(0.0, rate, &mut fx);
        let per = (DUCK_STEP * rate as f64) as usize;
        let (up, down) = ((-DUCK_STEP / 0.02).exp() as f32, (-DUCK_STEP / 0.4).exp() as f32);
        let mut env = 0f32;
        fx.chunks(2 * per)
            .map(|c| {
                let peak = c.iter().fold(0f32, |a, x| a.max(x.abs()));
                let k = if peak > env { up } else { down };
                env = peak + (env - peak) * k;
                let db = 20.0 * (env + 1e-9).log10();
                10f32.powf(-DUCK_DB * ((db - DUCK_FROM) / (DUCK_FULL - DUCK_FROM)).clamp(0.0, 1.0) / 20.0)
            })
            .collect()
    }

    fn duck_at(&self, t: f64) -> f32 {
        let x = (t / DUCK_STEP).max(0.0);
        let i = x.floor() as usize;
        match (self.duck.get(i), self.duck.get(i + 1)) {
            (Some(a), Some(b)) => a + (b - a) * (x - i as f64) as f32,
            (Some(a), None) => *a,
            _ => 1.0,
        }
    }

    /// Stereo frames at `rate` for cut time `t0` on, written into `out`:
    /// the effects, the score under them, rounded off at the top.
    pub fn render(&self, t0: f64, rate: u32, out: &mut [f32]) {
        self.render_fx(t0, rate, out);
        let dt = 1.0 / rate as f64;
        let base = 10f32.powf((SCORE_DB + MASTER_DB) / 20.0);
        for i in 0..out.len() / 2 {
            let t = t0 + i as f64 * dt;
            let v = sample(&self.score, t * RATE as f64);
            let g = base * score_move(t) * self.duck_at(t);
            out[2 * i] += v[0] * g;
            out[2 * i + 1] += v[1] * g;
        }
        for x in out.iter_mut() {
            *x = soft_clip(*x);
        }
    }

    /// The effects alone, unclipped.
    fn render_fx(&self, t0: f64, rate: u32, out: &mut [f32]) {
        out.fill(0.0);
        let n = out.len() / 2;
        let dt = 1.0 / rate as f64;
        let t1 = t0 + n as f64 * dt;
        let xf = LOOP_XFADE * RATE as f64;
        for e in &self.events {
            let clip = &self.clips[e.clip];
            let len = clip.frames() as f64 / RATE as f64;
            let end = e.start + e.window.map_or(len, |w| w.0);
            if end <= t0 || e.start >= t1 {
                continue;
            }
            let i0 = ((e.start - t0) / dt).ceil().max(0.0) as usize;
            let i1 = ((end - t0) / dt).ceil().min(n as f64) as usize;
            let period = clip.frames() as f64 - xf;
            for i in i0..i1 {
                let s = t0 + i as f64 * dt - e.start;
                let pos = s * RATE as f64;
                let v = if e.looped {
                    // segment m plays the clip from its start, overlapping the
                    // last one's tail by LOOP_XFADE, equal power
                    let m = (pos / period).floor();
                    let k = pos - m * period;
                    let head = sample(clip, k);
                    if m > 0.0 && k < xf {
                        let (si, co) = ((k / xf * std::f64::consts::FRAC_PI_2) as f32).sin_cos();
                        let tail = sample(clip, period + k);
                        [head[0] * si + tail[0] * co, head[1] * si + tail[1] * co]
                    } else {
                        head
                    }
                } else {
                    sample(clip, pos)
                };
                let mut g = e.gain;
                if let Some((w, fi, fo)) = e.window {
                    if s < fi {
                        g *= (s / fi) as f32;
                    }
                    if s > w - fo {
                        g *= ((w - s) / fo).clamp(0.0, 1.0) as f32;
                    }
                }
                out[2 * i] += v[0] * g;
                out[2 * i + 1] += v[1] * g;
            }
        }
    }

    /// The cut from `from` to `to` as 16-bit stereo WAV at RATE.
    pub fn write_wav(&self, path: &str, from: f32, to: f32) -> std::io::Result<()> {
        let n = ((to - from) as f64 * RATE as f64) as usize;
        let mut buf = vec![0f32; 2 * n];
        self.render(from as f64, RATE, &mut buf);
        let data = (4 * n) as u32;
        let mut b = Vec::with_capacity(44 + 4 * n);
        b.extend_from_slice(b"RIFF");
        b.extend_from_slice(&(36 + data).to_le_bytes());
        b.extend_from_slice(b"WAVEfmt ");
        b.extend_from_slice(&16u32.to_le_bytes());
        b.extend_from_slice(&1u16.to_le_bytes()); // PCM
        b.extend_from_slice(&2u16.to_le_bytes()); // stereo
        b.extend_from_slice(&RATE.to_le_bytes());
        b.extend_from_slice(&(RATE * 4).to_le_bytes());
        b.extend_from_slice(&4u16.to_le_bytes());
        b.extend_from_slice(&16u16.to_le_bytes());
        b.extend_from_slice(b"data");
        b.extend_from_slice(&data.to_le_bytes());
        for x in buf {
            b.extend_from_slice(&((x.clamp(-1.0, 1.0) * 32767.0) as i16).to_le_bytes());
        }
        std::fs::write(path, b)
    }
}

/// Linear between stored frames; silence past either end.
fn sample(c: &Clip, pos: f64) -> [f32; 2] {
    if pos < 0.0 {
        return [0.0; 2];
    }
    let i = pos.floor() as usize;
    if i + 1 >= c.frames() {
        return if i < c.frames() { c.at(i) } else { [0.0; 2] };
    }
    let f = (pos - i as f64) as f32;
    let (a, b) = (c.at(i), c.at(i + 1));
    [a[0] + (b[0] - a[0]) * f, a[1] + (b[1] - a[1]) * f]
}

/// Untouched below 0.8, then rounded off towards 1, so a pile-up never
/// clips harshly.
fn soft_clip(x: f32) -> f32 {
    let a = x.abs();
    if a <= 0.8 {
        x
    } else {
        x.signum() * (0.8 + 0.2 * ((a - 0.8) / 0.2).tanh())
    }
}

/// The live stream. It plays the mix from cut time `from`, counting its
/// own frames from the moment it starts, which is when the picture's clock
/// starts. None when there is no sound: the film plays silent.
pub use backend::start;

/// Linux: ALSA, opened only when sound starts (dlopen of libasound.so.2),
/// so the binary does not need it to run: a machine without it, a minimal
/// server or container, plays the film silent instead of refusing to start.
/// Five calls of the ALSA API; PipeWire and PulseAudio answer through it.
#[cfg(target_os = "linux")]
mod backend {
    use super::{Mixer, RATE};
    use std::ffi::{c_char, c_int, c_long, c_uint, c_ulong, c_void};
    use std::sync::atomic::{AtomicBool, Ordering};
    use std::sync::Arc;

    type Pcm = *mut c_void;
    // from alsa/pcm.h
    const STREAM_PLAYBACK: c_int = 0;
    const ACCESS_RW_INTERLEAVED: c_int = 3;
    const FORMAT_S16_LE: c_int = 2;
    /// how far ahead of the speaker the mix is written, microseconds
    const LATENCY_US: c_uint = 50_000;
    const BLOCK: usize = 512;

    struct Alsa {
        open: unsafe extern "C" fn(*mut Pcm, *const c_char, c_int, c_int) -> c_int,
        set_params: unsafe extern "C" fn(Pcm, c_int, c_int, c_uint, c_uint, c_int, c_uint) -> c_int,
        writei: unsafe extern "C" fn(Pcm, *const c_void, c_ulong) -> c_long,
        recover: unsafe extern "C" fn(Pcm, c_int, c_int) -> c_int,
        close: unsafe extern "C" fn(Pcm) -> c_int,
    }

    fn load(lib: &str) -> Option<Alsa> {
        let name = std::ffi::CString::new(lib).ok()?;
        // SAFETY: dlopen and dlsym with valid C strings; each symbol is cast to
        // its signature in alsa/pcm.h
        unsafe {
            let h = libc::dlopen(name.as_ptr(), libc::RTLD_NOW | libc::RTLD_LOCAL);
            if h.is_null() {
                return None;
            }
            let sym = |n: &str| {
                let n = std::ffi::CString::new(n).unwrap();
                let p = libc::dlsym(h, n.as_ptr());
                (!p.is_null()).then_some(p)
            };
            Some(Alsa {
                open: std::mem::transmute::<*mut c_void, _>(sym("snd_pcm_open")?),
                set_params: std::mem::transmute::<*mut c_void, _>(sym("snd_pcm_set_params")?),
                writei: std::mem::transmute::<*mut c_void, _>(sym("snd_pcm_writei")?),
                recover: std::mem::transmute::<*mut c_void, _>(sym("snd_pcm_recover")?),
                close: std::mem::transmute::<*mut c_void, _>(sym("snd_pcm_close")?),
            })
        }
    }

    /// Stops the writer when dropped.
    pub struct Player {
        stop: Arc<AtomicBool>,
        thread: Option<std::thread::JoinHandle<()>>,
    }

    impl Drop for Player {
        fn drop(&mut self) {
            self.stop.store(true, Ordering::Relaxed);
            if let Some(t) = self.thread.take() {
                let _ = t.join();
            }
        }
    }

    pub fn start(mixer: Arc<Mixer>, from: f32) -> Option<Player> {
        start_with("libasound.so.2", mixer, from)
    }

    pub(super) fn start_with(lib: &str, mixer: Arc<Mixer>, from: f32) -> Option<Player> {
        let alsa = load(lib)?;
        let mut pcm: Pcm = std::ptr::null_mut();
        // SAFETY: the calls as alsa/pcm.h declares them, on a handle open() gave
        unsafe {
            if (alsa.open)(&mut pcm, c"default".as_ptr(), STREAM_PLAYBACK, 0) < 0 {
                return None;
            }
            if (alsa.set_params)(pcm, FORMAT_S16_LE, ACCESS_RW_INTERLEAVED, 2, RATE, 1, LATENCY_US) < 0 {
                (alsa.close)(pcm);
                return None;
            }
        }
        struct Handle(Pcm);
        // SAFETY: the handle is used by the writer thread alone from here on
        unsafe impl Send for Handle {}
        let handle = Handle(pcm);
        let stop = Arc::new(AtomicBool::new(false));
        let quit = stop.clone();
        let thread = std::thread::spawn(move || {
            let pcm = handle;
            let mut f = vec![0f32; 2 * BLOCK];
            let mut s = vec![0i16; 2 * BLOCK];
            let mut n = 0u64;
            while !quit.load(Ordering::Relaxed) {
                mixer.render(from as f64 + n as f64 / RATE as f64, RATE, &mut f);
                for (o, x) in s.iter_mut().zip(&f) {
                    *o = (x.clamp(-1.0, 1.0) * 32767.0) as i16;
                }
                let mut done = 0usize;
                while done < BLOCK && !quit.load(Ordering::Relaxed) {
                    // SAFETY: writes frames from our buffer; blocks until the
                    // device has room, which paces this loop to the speaker
                    let r = unsafe { (alsa.writei)(pcm.0, s[2 * done..].as_ptr() as *const c_void, (BLOCK - done) as c_ulong) };
                    if r >= 0 {
                        done += r as usize;
                    } else if unsafe { (alsa.recover)(pcm.0, r as c_int, 1) } < 0 {
                        return;
                    }
                }
                n += BLOCK as u64;
            }
            // SAFETY: the handle open() gave, closed once
            unsafe {
                (alsa.close)(pcm.0);
            }
        });
        Some(Player { stop, thread: Some(thread) })
    }
}

/// macOS and Windows: cpal, on audio the system always has.
#[cfg(not(target_os = "linux"))]
mod backend {
    use super::Mixer;
    use std::sync::Arc;

    pub struct Player {
        _stream: cpal::Stream,
    }

    pub fn start(mixer: Arc<Mixer>, from: f32) -> Option<Player> {
        use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
        let device = cpal::default_host().default_output_device()?;
        let config = device.default_output_config().ok()?;
        let rate = config.sample_rate().0;
        let ch = config.channels() as usize;
        let mut n = 0u64;
        let mut tmp: Vec<f32> = Vec::new();
        // the next block, as interleaved floats in the device's channel count
        let mut fill = move |len: usize, out: &mut dyn FnMut(usize, f32)| {
            let frames = len / ch;
            tmp.resize(2 * frames, 0.0);
            mixer.render(from as f64 + n as f64 / rate as f64, rate, &mut tmp);
            n += frames as u64;
            for f in 0..frames {
                for c in 0..ch {
                    let v = match (ch, c) {
                        (1, _) => 0.5 * (tmp[2 * f] + tmp[2 * f + 1]),
                        (_, 0 | 1) => tmp[2 * f + c],
                        _ => 0.0,
                    };
                    out(f * ch + c, v);
                }
            }
        };
        let err = |_| {};
        let stream = match config.sample_format() {
            cpal::SampleFormat::F32 => device
                .build_output_stream(&config.into(), move |d: &mut [f32], _: &_| fill(d.len(), &mut |i, v| d[i] = v), err, None)
                .ok()?,
            cpal::SampleFormat::I16 => device
                .build_output_stream(
                    &config.into(),
                    move |d: &mut [i16], _: &_| fill(d.len(), &mut |i, v| d[i] = (v.clamp(-1.0, 1.0) * 32767.0) as i16),
                    err,
                    None,
                )
                .ok()?,
            _ => return None,
        };
        stream.play().ok()?;
        Some(Player { _stream: stream })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::Arc;

    #[test]
    fn every_cue_has_its_sound_and_the_mix_renders() {
        let m = Mixer::new();
        assert_eq!(m.events.len(), CUES.iter().map(|c| c.repeat.0 as usize).sum::<usize>());
        let mut buf = vec![0f32; 2 * RATE as usize];
        m.render(1.0, RATE, &mut buf);
        assert!(buf.iter().any(|x| x.abs() > 1e-4), "the opening's typing is heard");
    }

    #[cfg(target_os = "linux")]
    #[test]
    fn without_alsa_the_film_plays_silent() {
        let m = Arc::new(Mixer::new());
        assert!(backend::start_with("libasound-not-here.so.2", m, 0.0).is_none());
    }
}

#[cfg(test)]
mod duck_probe {
    #[test]
    #[ignore]
    fn print_duck() {
        let m = super::Mixer::new();
        for (n, t) in [("quiet room", 12.0), ("chirp_curious", 27.95), ("mug_ding", 43.05), ("chirp_alarm", 78.55), ("rain only", 23.0), ("flight", 70.0)] {
            println!("{n:14} {t:6.2}: duck {:+.1} dB", 20.0 * m.duck_at(t).log10());
        }
    }
}
