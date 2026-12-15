//! blink, rendered natively for the terminal: the whole film (S01 to S18,
//! 84 s) traced live from its own geometry and timeline, in a cut that
//! begins on the viewer's terminal (timeline.rs, "the cut"). Times here are
//! the cut's, in seconds.
//!
//!   blink --t=3.0,9.5,12.6 --out=DIR      frames to DIR/fNNNNN.{ans,cells}
//!   blink [--play] [--from=0] [--to=END]  play in this terminal, at its size
//!                                         as it changes; q quits. Until the
//!                                         pull back, the session is plain
//!                                         characters on the terminal's own
//!                                         background (opening.rs);
//!                                         --no-opening renders it instead;
//!                                         with sound (sound.rs) unless --mute
//!   blink --mix=FILE.wav [--from] [--to]  the soundtrack alone, as played
//!   options: --ss=3 (samples per dot, each way; when playing, 2 on big
//!   terminals) --cols=100 --rows=30 (when playing, a fixed size instead)
//!   --cpu (trace on the CPU, not the graphics card) --tol=0.1 (adaptive
//!   sampling, CPU only)
//!
//! Previews: python3 -I tools/preview.py DIR/fNNNNN.cells OUT.png

mod choreo;
mod city;
mod opening;
mod set;
mod shots;
mod sound;
mod timeline;
mod title;

use cine::focus::{focus, Lens};
use cine::font::{Atlas, JETBRAINS_MONO};
use cine::resolve::{resolve, Base, Cell, Level, Style};
use cine::trace::{render, render_adaptive, Camera};
use std::io::Write;
use std::sync::Arc;
use std::time::{Duration, Instant};

/// Brightness of the whole film, on top of each shot's own exposure.
pub const BASE_EXPOSURE: f32 = 2.0;

/// The fastest `--play` goes.
const MAX_FPS: f32 = 30.0;

struct Film {
    frame: set::TermFrame,
    keys: set::Keys,
    term: Arc<timeline::Term>,
    font: Arc<Atlas>,
    cols: usize,
    rows: usize,
    ss: usize,
    /// Adaptive sampling's tolerance, or 0 to trace every sample.
    tol: f32,
    /// The graphics card, if there is one and it is wanted.
    gpu: Option<std::cell::RefCell<cine::gpu::Gpu>>,
}

impl Film {
    /// The frame at cut time `s`.
    fn frame_at(&self, s: f32) -> (Vec<Cell>, Vec<Level>, String) {
        let (dw, dh) = (self.cols * 2, self.rows * 4);
        let tt = timeline::film(s);
        let shot = shots::camera_at(s, &self.frame, &self.keys, self.cols as f32, self.rows as f32);
        let cam = Camera::look(shot.pos, shot.target, shot.lens);
        let c0 = Instant::now();
        let world = set::world(tt, s, &self.frame, &self.keys, &self.term, &self.font, self.cols as f32, self.rows as f32);
        let c1 = Instant::now();
        // depth of field from the shot's own lens: the circle of confusion
        // of something infinitely far, in dots
        let focus_d = (shot.focus - shot.pos).dot(cam.fwd).max(0.003);
        let lens_radius = shot.lens / 1000.0 / (2.0 * shot.fstop);
        let aperture = lens_radius / focus_d * dw as f32 / (2.0 * cam.tan_half());
        // blur and glow limits were set at 200 dots wide; keep their size in the frame
        let res = dw as f32 / 200.0;
        let lens = Lens { focus: focus_d, aperture, max_coc: 12.0 * res, glow_radius: 2.0 * res, glow_threshold: 1.2 };
        // on the card, tracing and focus in one go (timed as the trace)
        let (dots, dw, dh, c2) = if let Some(g) = &self.gpu {
            let r = g.borrow_mut().render_dots(&world, &cam, dw, dh, self.ss, &lens);
            (r.0, r.1, r.2, Instant::now())
        } else {
            let scene = if self.tol > 0.0 { render_adaptive(&world, &cam, dw, dh, self.ss, self.tol) } else { render(&world, &cam, dw, dh, self.ss) };
            let c2 = Instant::now();
            let r = focus(&scene, &lens);
            (r.0, r.1, r.2, c2)
        };
        let c3 = Instant::now();

        // does the laptop's text meet our grid at 1:1 in this frame?
        let aspect = dw as f32 / dh as f32;
        let a = cam.project(set::cell_world(&self.frame, 39.0, 6.0, 0.0), aspect);
        let b = cam.project(set::cell_world(&self.frame, 40.0, 6.0, 0.0), aspect);
        let scale = match (a, b) {
            (Some(a), Some(b)) => ((b.0 - a.0).powi(2) + (b.1 - a.1).powi(2)).sqrt() * self.cols as f32,
            _ => 0.0,
        };
        let square = cam.fwd.dot(-self.frame.ez) > 0.9995;
        // (the end title's set is laid out on our grid, so it is always 1:1)
        let text = (square && (scale - 1.0).abs() < 0.005) || timeline::shot_at(tt) == "S18_title";

        let st = Style {
            base: Base::Octant,
            exposure: BASE_EXPOSURE * 2f32.powf(shot.exposure),
            sharp_below: 1.0,
            flat_above: 3.0,
            edge: 28.0,
            glint: 4.0,
            text,
        };
        let (cells, levels) = resolve(&dots, dw, dh, &st);
        let ms = |a: Instant, b: Instant| (b - a).as_secs_f64() * 1000.0;
        let stages = format!("world {:.1} trace {:.1} focus {:.1} resolve {:.1}", ms(c0, c1), ms(c1, c2), ms(c2, c3), ms(c3, Instant::now()));
        let note = format!("s {s:.2} film {tt:.2} {} text-scale {scale:.3}{} [{stages}]", shots::name_at(s), if text { " TEXT" } else { "" });
        (cells, levels, note)
    }
}

fn main() {
    let mut a: Vec<String> = std::env::args().collect();
    // `blink` plays the film, unless asked for frames or a probe
    if !a.iter().any(|s| ["--t=", "--out=", "--probe="].iter().any(|p| s.starts_with(p))) {
        a.push("--play".into());
    }
    let opt = |k: &str| a.iter().find_map(|s| s.strip_prefix(&format!("--{k}="))).map(|s| s.to_string());
    let num = |k: &str, d: f32| opt(k).map_or(d, |s| s.parse().unwrap());
    if let Some(path) = opt("mix") {
        sound::Mixer::new().write_wav(&path, num("from", 0.0), num("to", timeline::end())).unwrap();
        return;
    }
    let mut film = Film {
        frame: set::TermFrame::new(),
        keys: set::keys(),
        term: Arc::new(timeline::Term::new()),
        font: Arc::new(Atlas::new(JETBRAINS_MONO, 64, 128, 0.8)),
        cols: num("cols", 100.0) as usize,
        rows: num("rows", 30.0) as usize,
        ss: num("ss", 3.0) as usize,
        tol: num("tol", 0.0),
        gpu: None,
    };
    // the graphics card unless told otherwise; the CPU when there is none
    // (or adaptive sampling is asked for, which only the CPU tracer does)
    if !a.iter().any(|s| s == "--cpu") && film.tol == 0.0 {
        film.gpu = cine::gpu::Gpu::new(include_str!("textures.wgsl"), &film.font).map(std::cell::RefCell::new);
        match &film.gpu {
            Some(g) => eprintln!("tracing on {}", g.borrow().name),
            None => eprintln!("no graphics adapter; tracing on the CPU"),
        }
    }
    if a.iter().any(|s| s == "--play") {
        // the terminal's own size, unless asked for another
        let fixed = opt("cols").is_some() || opt("rows").is_some();
        let with_opening = !a.iter().any(|s| s == "--no-opening");
        let mixer = (!a.iter().any(|s| s == "--mute")).then(|| Arc::new(sound::Mixer::new()));
        play(&mut film, fixed, opt("ss").is_none(), with_opening, mixer, num("from", 0.0), num("to", timeline::end())).unwrap();
        return;
    }
    // --probe=T,X,Y: what the ray through image point (X, Y) in [0, 1] hits at time T
    if let Some(pr) = opt("probe") {
        let v: Vec<f32> = pr.split(',').map(|s| s.parse().unwrap()).collect();
        let shot = shots::camera_at(v[0], &film.frame, &film.keys, film.cols as f32, film.rows as f32);
        let cam = Camera::look(shot.pos, shot.target, shot.lens);
        let world = set::world(timeline::film(v[0]), v[0], &film.frame, &film.keys, &film.term, &film.font, film.cols as f32, film.rows as f32);
        let d = cam.ray(v[1], v[2], (film.cols * 2) as f32 / (film.rows * 4) as f32);
        match world.trace(cam.pos, d) {
            Some(h) => {
                let (rgb, spec, emit, _, tag, glyph) = world.shade(cam.pos, d, [0.5, 0.5]);
                println!("obj {} mat {} tag {tag} t {:.4} rgb {rgb:?} spec {spec:?} emit {emit:?} glyph {glyph}", h.obj, world.objs[h.obj].mat, h.t);
            }
            None => println!("nothing"),
        }
        return;
    }
    let out = opt("out").unwrap_or_else(|| ".".into());
    std::fs::create_dir_all(&out).unwrap();
    let times: Vec<f32> = opt("t").unwrap_or_else(|| "3.0".into()).split(',').map(|s| s.parse().unwrap()).collect();
    for tt in times {
        let t0 = Instant::now();
        let (cells, levels, note) = film.frame_at(tt);
        let f = 1 + (tt * timeline::FPS).round() as usize;
        let stem = format!("{out}/f{f:05}");
        std::fs::write(format!("{stem}.ans"), cine::out::ansi(&cells, film.cols)).unwrap();
        std::fs::write(format!("{stem}.cells"), cine::out::cells(&cells, &levels, film.cols, film.rows, [0, 0, 0])).unwrap();
        let mut count = std::collections::BTreeMap::new();
        for l in &levels {
            *count.entry(format!("{l:?}")).or_insert(0) += 1;
        }
        eprintln!("{stem}: {note}, {:.0} ms, {count:?}", t0.elapsed().as_secs_f64() * 1000.0);
    }
}

/// Samples per dot, each way, for a grid: 3 at 100x30, fewer on big grids,
/// where each dot is small and the cost grows with every cell.
fn auto_ss(cols: usize, rows: usize) -> usize {
    (3.0 * (3000.0 / (cols * rows) as f32).sqrt()).round().clamp(2.0, 3.0) as usize
}

/// Plays from `from` to `to` in real time, following the terminal's size as
/// it changes unless `fixed`.
fn play(film: &mut Film, fixed: bool, adapt_ss: bool, with_opening: bool, mixer: Option<Arc<sound::Mixer>>, from: f32, to: f32) -> std::io::Result<()> {
    use crossterm::{cursor, event, execute, terminal};
    let mut out = std::io::stdout();
    terminal::enable_raw_mode()?;
    execute!(out, terminal::EnterAlternateScreen, cursor::Hide)?;
    // the terminal's own background, to fade from
    // (black if it does not say)
    let own_bg = if with_opening { opening::query_bg().unwrap_or([0; 3]) } else { [0; 3] };
    let own_from = (timeline::cut::ZOOM0 + timeline::cut::ZOOM1) / 2.0;
    let mut screen: Option<(usize, usize, [u8; 3])> = None;
    let mut target: Option<(usize, usize, Vec<Cell>)> = None;
    let tl_fade = |s: f32| timeline::smooth(timeline::inv(timeline::cut::ZOOM0 - opening::BG_FADE, timeline::cut::ZOOM0, s));
    // the sound counts its own frames from here, as the picture counts time
    let _sound = mixer.and_then(|m| sound::start(m, from));
    let start = Instant::now();
    let mut frames = 0u32;
    let (mut render_t, mut write_t, mut bytes) = (0f64, 0f64, 0usize);
    let quit = || -> std::io::Result<bool> {
        while event::poll(Duration::from_millis(0))? {
            if let event::Event::Key(k) = event::read()? {
                if matches!(k.code, event::KeyCode::Char('q') | event::KeyCode::Esc) {
                    return Ok(true);
                }
            }
        }
        Ok(false)
    };
    let result = (|| -> std::io::Result<()> {
        let mut next = Instant::now();
        loop {
            // at most MAX_FPS: smooth enough, and leaves the machine and the
            // terminal room to breathe
            let now = Instant::now();
            if next > now {
                std::thread::sleep(next - now);
            }
            next = Instant::now() + Duration::from_secs_f32(1.0 / MAX_FPS);
            let tt = from + start.elapsed().as_secs_f32();
            if tt > to {
                break;
            }
            if with_opening && tt < timeline::cut::ZOOM0 {
                // the session as plain characters on the viewer's terminal,
                // fading at the end into the first rendered frame
                let (c, r) = terminal::size()?;
                let (c, r) = (c as usize, r as usize);
                let k = tl_fade(tt);
                if k > 0.0 && target.as_ref().is_none_or(|t: &(usize, usize, Vec<Cell>)| (t.0, t.1) != (c, r)) {
                    (film.cols, film.rows) = (c.max(20), r.max(8));
                    if adapt_ss {
                        film.ss = auto_ss(film.cols, film.rows);
                    }
                    target = Some((c, r, film.frame_at(timeline::cut::ZOOM0).0));
                }
                let fade = match &target {
                    Some((tc, tr, cells)) if k > 0.0 && (*tc, *tr) == (film.cols, film.rows) => {
                        Some(opening::Fade { to: cells, own: opening::Own { bg: own_bg, screen: opening::screen_bg(cells) }, k })
                    }
                    _ => None,
                };
                let mut s = String::from("\x1b[?2026h");
                s.push_str(&opening::frame(&film.term, tt, c, r, fade.as_ref()));
                s.push_str("\x1b[?2026l");
                out.write_all(s.as_bytes())?;
                out.flush()?;
                if quit()? {
                    return Ok(());
                }
                continue;
            }
            let mut s = String::from("\x1b[?2026h\x1b[H");
            if !fixed {
                let (c, r) = terminal::size()?;
                let (c, r) = ((c as usize).max(20), (r as usize).max(8));
                if (c, r) != (film.cols, film.rows) {
                    (film.cols, film.rows) = (c, r);
                    if adapt_ss {
                        film.ss = auto_ss(c, r);
                    }
                    s.push_str("\x1b[2J");
                }
            }
            let t0 = Instant::now();
            let (mut cells, _, _) = film.frame_at(tt);
            // on the terminal's own background until halfway through the
            // pull back, then into the film's colours as the screen settles
            let k = timeline::smooth(timeline::inv(own_from, timeline::cut::ZOOM1, tt));
            if with_opening && k < 1.0 {
                let screen = match screen {
                    Some((c, r, sc)) if (c, r) == (film.cols, film.rows) => sc,
                    _ => {
                        let sc = opening::screen_bg(&film.frame_at(timeline::cut::ZOOM0).0);
                        screen = Some((film.cols, film.rows, sc));
                        sc
                    }
                };
                let own = opening::Own { bg: own_bg, screen };
                for c in cells.iter_mut() {
                    c.fg = opening::on_own_bg(c.fg, own, k);
                    c.bg = opening::on_own_bg(c.bg, own, k);
                }
            }
            render_t += t0.elapsed().as_secs_f64();
            // no newline after the last row: on a full terminal it would scroll
            s.push_str(&cine::out::ansi(&cells, film.cols).trim_end_matches('\n').replace('\n', "\r\n"));
            s.push_str("\x1b[?2026l");
            let t1 = Instant::now();
            out.write_all(s.as_bytes())?;
            out.flush()?;
            write_t += t1.elapsed().as_secs_f64();
            bytes += s.len();
            frames += 1;
            if quit()? {
                return Ok(());
            }
        }
        Ok(())
    })();
    execute!(out, cursor::Show, terminal::LeaveAlternateScreen)?;
    terminal::disable_raw_mode()?;
    let secs = start.elapsed().as_secs_f32();
    let n = frames.max(1) as f64;
    eprintln!(
        "{frames} frames in {secs:.1} s ({:.1} fps) at {}x{}, ss {}: render {:.0} ms, write {:.0} ms, {:.0} KB a frame",
        frames as f32 / secs,
        film.cols,
        film.rows,
        film.ss,
        render_t / n * 1000.0,
        write_t / n * 1000.0,
        bytes as f64 / n / 1024.0
    );
    result
}
