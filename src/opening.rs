//! The opening, on the viewer's own terminal (a departure from the film,
//! DESIGN.md: "The opening, second take"). Until the pull back begins, the
//! laptop's session is printed into the viewer's terminal as plain
//! characters on their own background, from the top-left as their shell
//! would: the history, `git commit` and `git push` typed in real time, the
//! push's output, `gh run watch` and its alternate screen, the film's block
//! cursor at the prompt. The rendered film takes over at exactly 1:1 with
//! the same cells (`shots::camera_at`), and pulls back from there. The
//! terminal's own background (asked for with OSC 11) stays: the film is
//! drawn on it (`on_own_bg`) until halfway through the pull back, and only
//! then fades into the film's own colours. Before the take-over, the
//! session's colours ease into the film's, so the switch has no seam.

use crate::timeline::Term;
use cine::resolve::{Cell, Kind};

/// How long the session's colours take to ease into the film's, ending at
/// the take-over.
pub const BG_FADE: f32 = 2.0;

/// Where the session's colours are going: the first rendered frame, on the
/// terminal's own background (`on_own_bg` at 0).
pub struct Fade<'a> {
    pub to: &'a [Cell],
    pub own: Own,
    /// 0 to 1.
    pub k: f32,
}

/// The terminal's own background, and the screen's background as the film
/// renders it.
#[derive(Clone, Copy)]
pub struct Own {
    pub bg: [u8; 3],
    pub screen: [u8; 3],
}

/// A film colour drawn on the terminal's own background, `k` of the way to
/// the film's own: the black around the screen and the screen's background
/// both become the terminal's background, and brighter colours keep their
/// place above it (on a light background, as they are).
pub fn on_own_bg(c: [u8; 3], own: Own, k: f32) -> [u8; 3] {
    let mut g = [0u8; 3];
    for i in 0..3 {
        let (u, sc, x) = (own.bg[i] as f32, own.screen[i] as f32, c[i] as f32);
        g[i] = if x <= sc {
            u
        } else if u <= 128.0 {
            u + (x - sc) * (255.0 - u) / (255.0 - sc).max(1.0)
        } else {
            x
        }
        .round() as u8;
    }
    mix(g, c, k)
}

/// The screen's background in a rendered frame: its commonest background
/// colour that is not black.
pub fn screen_bg(cells: &[Cell]) -> [u8; 3] {
    let mut n = std::collections::HashMap::new();
    for c in cells.iter().filter(|c| c.bg != [0; 3]) {
        *n.entry(c.bg).or_insert(0) += 1;
    }
    n.into_iter().max_by_key(|e| e.1).map_or([0; 3], |e| e.0)
}

/// The terminal's background colour, from its answer to OSC 11, or None if
/// it does not answer within a fifth of a second. Raw mode must be on.
#[cfg(unix)]
pub fn query_bg() -> Option<[u8; 3]> {
    use std::io::Write;
    let mut out = std::io::stdout();
    out.write_all(b"\x1b]11;?\x1b\\").ok()?;
    out.flush().ok()?;
    let start = std::time::Instant::now();
    let mut got = Vec::new();
    while start.elapsed().as_millis() < 200 {
        let mut fds = libc::pollfd { fd: 0, events: libc::POLLIN, revents: 0 };
        // SAFETY: one valid pollfd for stdin, and a buffer we own
        if unsafe { libc::poll(&mut fds, 1, 20) } > 0 {
            let mut b = [0u8; 64];
            let n = unsafe { libc::read(0, b.as_mut_ptr() as *mut libc::c_void, b.len()) };
            if n > 0 {
                got.extend_from_slice(&b[..n as usize]);
                if got.ends_with(b"\x07") || got.ends_with(b"\x1b\\") {
                    break;
                }
            }
        }
    }
    // "\e]11;rgb:RRRR/GGGG/BBBB" with 1 to 4 hex digits a channel
    let s = String::from_utf8_lossy(&got);
    let rgb = s.split("rgb:").nth(1)?;
    let mut c = [0u8; 3];
    for (i, part) in rgb.split('/').take(3).enumerate() {
        let hex: String = part.chars().take_while(|ch| ch.is_ascii_hexdigit()).collect();
        let v = u32::from_str_radix(&hex, 16).ok()?;
        c[i] = (v * 255 / ((1u32 << (4 * hex.len())) - 1)) as u8;
    }
    Some(c)
}

#[cfg(not(unix))]
pub fn query_bg() -> Option<[u8; 3]> {
    None
}

/// The film's block cursor.
const MINT: [f32; 3] = [0.85, 1.0, 0.94];

fn rgb(c: [f32; 3]) -> [u8; 3] {
    [(c[0] * 255.0).min(255.0) as u8, (c[1] * 255.0).min(255.0) as u8, (c[2] * 255.0).min(255.0) as u8]
}

fn mix(a: [u8; 3], b: [u8; 3], t: f32) -> [u8; 3] {
    let f = |x: u8, y: u8| (x as f32 + (y as f32 - x as f32) * t.clamp(0.0, 1.0)).round() as u8;
    [f(a[0], b[0]), f(a[1], b[1]), f(a[2], b[2])]
}

/// One full screen, `cols` x `rows`: the session at cut time `s`, in
/// characters only, on the terminal's own background; or, with `fade`, on
/// its way to the first rendered frame (which must be `cols` x `rows`).
pub fn frame(term: &Term, s: f32, cols: usize, rows: usize, fade: Option<&Fade>) -> String {
    let mut grid: Vec<Option<(char, [u8; 3])>> = vec![None; cols * rows];
    let mut put = |c: i32, r: i32, cell: (char, [u8; 3])| {
        if c >= 0 && r >= 0 && (c as usize) < cols && (r as usize) < rows {
            grid[r as usize * cols + c as usize] = Some(cell);
        }
    };
    for c in term.visible(s) {
        put(c.col, c.row, (c.ch, rgb(c.colour.0)));
    }
    let (bc, br) = term.insertion(s);
    if term.block_glow(s) > 0.5 {
        put(bc, br, ('\u{2588}', rgb(MINT)));
    }

    let mut out = String::with_capacity(cols * rows * 4);
    for r in 0..rows {
        out.push_str(&format!("\x1b[{};1H", r + 1));
        let mut last: Option<([u8; 3], Option<[u8; 3]>)> = None;
        for c in 0..cols {
            let k = r * cols + c;
            let plain = grid[k];
            let (ch, fg, bg) = match fade {
                None => (plain.map_or(' ', |p| p.0), plain.map_or([0; 3], |p| p.1), None),
                Some(f) => {
                    let t = &f.to[k];
                    let bg = mix(f.own.bg, on_own_bg(t.bg, f.own, 0.0), f.k);
                    let tfg = on_own_bg(t.fg, f.own, 0.0);
                    match plain {
                        // the session's characters, taking on the frame's colour
                        Some((ch, fg)) => (ch, if t.ch == ch { mix(fg, tfg, f.k) } else { fg }, Some(bg)),
                        // anything around the screen (never the frame's
                        // text, which may not be typed yet)
                        None if !matches!(t.kind, Kind::Text) && t.ch != ' ' => (t.ch, mix(bg, tfg, f.k), Some(bg)),
                        None => (' ', [0; 3], Some(bg)),
                    }
                }
            };
            if last != Some((fg, bg)) {
                match bg {
                    Some(b) => out.push_str(&format!("\x1b[38;2;{};{};{};48;2;{};{};{}m", fg[0], fg[1], fg[2], b[0], b[1], b[2])),
                    None => out.push_str(&format!("\x1b[49;38;2;{};{};{}m", fg[0], fg[1], fg[2])),
                }
                last = Some((fg, bg));
            }
            out.push(ch);
        }
    }
    out.push_str("\x1b[0m");
    out
}
