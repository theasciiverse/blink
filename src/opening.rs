//! The opening, on the viewer's own terminal (a departure from the film,
//! DESIGN.md: "The handover is a wave"). The laptop's session is typed into
//! the viewer's terminal as plain characters on their own background, as if
//! it were their shell: the history, then `git commit` and `git push` typed
//! in real time, the film's block cursor blinking at the prompt. Then a wave
//! crosses the screen, every cell settling back onto exactly what it had,
//! and the film cuts to over the shoulder: the same session on the laptop,
//! seen from behind, as the programmer gets up and leaves.

use crate::timeline::{hash1, Term};

/// Film time of the cut to over the shoulder: the session is typed and
/// the prompt is back, just before the programmer stands.
pub const CUT: f32 = 4.6;
/// How long the wave takes to cross and settle, in seconds.
pub const WAVE: f32 = 3.6;
/// A breath after the wave, before the cut.
pub const HOLD: f32 = 0.5;

/// pelican-ride's glitch glyphs.
const GL: &[u8] = b"#$%?!*+=/\\|01{}[]~^";

/// The film's block cursor, and the colour the wave flickers in.
const MINT: [f32; 3] = [0.85, 1.0, 0.94];
const WAVE_C: [f32; 3] = [0.45, 1.0, 0.78];

fn rgb(c: [f32; 3], k: f32) -> [u8; 3] {
    [(c[0] * k * 255.0).min(255.0) as u8, (c[1] * k * 255.0).min(255.0) as u8, (c[2] * k * 255.0).min(255.0) as u8]
}

fn mix(a: [u8; 3], b: [u8; 3], t: f32) -> [u8; 3] {
    let f = |x: u8, y: u8| (x as f32 + (y as f32 - x as f32) * t.clamp(0.0, 1.0)) as u8;
    [f(a[0], b[0]), f(a[1], b[1]), f(a[2], b[2])]
}

/// One full screen, `cols` x `rows`: the session at film time `ft`, and the
/// wave at `wt` seconds into it (None before it starts). Characters only,
/// on the terminal's own background.
pub fn frame(term: &Term, ft: f32, wt: Option<f32>, cols: usize, rows: usize) -> String {
    // the session, as the laptop shows it, from the top-left like a shell
    let mut grid: Vec<Option<(char, [u8; 3])>> = vec![None; cols * rows];
    for c in term.visible(ft) {
        if c.col >= 0 && c.row >= 0 && (c.col as usize) < cols && (c.row as usize) < rows {
            grid[c.row as usize * cols + c.col as usize] = Some((c.ch, rgb(c.colour.0, 1.0)));
        }
    }
    let (bc, br) = term.insertion(ft);
    if term.block_glow(ft) > 0.5 && bc >= 0 && br >= 0 && (bc as usize) < cols && (br as usize) < rows {
        grid[br as usize * cols + bc as usize] = Some(('\u{2588}', rgb(MINT, 1.0)));
    }

    let mut s = String::with_capacity(cols * rows * 4);
    for r in 0..rows {
        s.push_str(&format!("\x1b[{};1H\x1b[49m", r + 1));
        let mut last: Option<[u8; 3]> = None;
        for c in 0..cols {
            let k = r * cols + c;
            let mut cell = grid[k];
            if let Some(wt) = wt {
                // pelican-ride's front: left to right, a little bottom to top,
                // with a jitter per cell
                let rv = 0.25 + 2.4 * ((c as f32 / cols as f32) * 0.72 + (1.0 - r as f32 / rows as f32) * 0.28) + 0.45 * hash1(k as i64 * 7 + 3);
                if wt >= rv - 0.35 && wt < rv {
                    let g = GL[(hash1(k as i64 + (wt * 30.0).floor() as i64 * 977) * GL.len() as f32) as usize % GL.len()] as char;
                    cell = Some((g, rgb(WAVE_C, 0.6 + 0.4 * hash1(k as i64 + 3))));
                } else if wt >= rv && wt < rv + 0.6 {
                    // back onto what it had, from a bright flash
                    if let Some((ch, col)) = cell {
                        cell = Some((ch, mix(rgb(MINT, 1.0), col, (wt - rv) / 0.6)));
                    }
                }
            }
            match cell {
                Some((ch, col)) => {
                    if last != Some(col) {
                        s.push_str(&format!("\x1b[38;2;{};{};{}m", col[0], col[1], col[2]));
                        last = Some(col);
                    }
                    s.push(ch);
                }
                None => s.push(' '),
            }
        }
    }
    s.push_str("\x1b[0m");
    s
}
