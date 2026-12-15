//! The opening, on the viewer's own terminal (a departure from the film,
//! DESIGN.md: "The opening, second take"). Until the pull back begins, the
//! laptop's session is printed into the viewer's terminal as plain
//! characters on their own background, from the top-left as their shell
//! would: the history, `git commit` and `git push` typed in real time, the
//! push's output, `gh run watch` and its alternate screen, the film's block
//! cursor at the prompt. The rendered film takes over at exactly 1:1 with
//! the same cells (`shots::camera_at`), and pulls back from there.

use crate::timeline::Term;

/// The film's block cursor.
const MINT: [f32; 3] = [0.85, 1.0, 0.94];

fn rgb(c: [f32; 3]) -> [u8; 3] {
    [(c[0] * 255.0).min(255.0) as u8, (c[1] * 255.0).min(255.0) as u8, (c[2] * 255.0).min(255.0) as u8]
}

/// One full screen, `cols` x `rows`: the session at cut time `s`, in
/// characters only, on the terminal's own background.
pub fn frame(term: &Term, s: f32, cols: usize, rows: usize) -> String {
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
        out.push_str(&format!("\x1b[{};1H\x1b[49m", r + 1));
        let mut last: Option<[u8; 3]> = None;
        for c in 0..cols {
            match grid[r * cols + c] {
                Some((ch, col)) => {
                    if last != Some(col) {
                        out.push_str(&format!("\x1b[38;2;{};{};{}m", col[0], col[1], col[2]));
                        last = Some(col);
                    }
                    out.push(ch);
                }
                None => out.push(' '),
            }
        }
    }
    out.push_str("\x1b[0m");
    out
}
