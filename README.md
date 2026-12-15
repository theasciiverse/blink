# blink, for the terminal

Apoorv Darshan's short film *blink* (a [Compilm](https://github.com/apoorvdarshan/compilm) film, 84 s), made again
for the terminal as an Asciiverse cinema title. A terminal cursor waits for its programmer to go to bed, then
escapes the laptop and explores the city at night.

The original is Python that builds every frame in Blender. This version keeps its story, timing and cameras and
renders them natively in character cells: a small ray tracer feeds samples (colour, depth, what each one is, the
glyph under it) to cine's resolver, which decides per part of the picture how it is drawn. The laptop's terminal
meets the viewer's grid at 1:1 as real characters; the design is in `../cine/DESIGN.md`.

## Running it

Needs `../cine` beside this folder: the renderer, private repo theasciiverse/cine, a path dependency.

```sh
cargo run --release -- --play              # play the opening in this terminal; q quits
cargo run --release -- --t=3,9.9 --out=DIR # frames as .ans and .cells
python3 -I ../cine/tools/preview.py DIR/f00239.cells f00239.png
```

So far: shots S01 to S05c (0 to 22 s of the film), opening on your own terminal as the programmer pushes and watches the build start, then from the desk to the cursor popping out of the screen, landing on the keyboard, hopping `hello` and jumping off the laptop.

## Where things are

| Path | What it is |
| --- | --- |
| `src/timeline.rs` | The film's clock, ported from `scene/anim.py`: keystrokes, the 2D cursor, the programmer, the cursor's emergence |
| `src/set.rs` | The room, the laptop and its live terminal, the city, the cursor |
| `src/shots.rs` | One camera per shot, from `scene/shots.py`; S01 and S02 restaged square on to the laptop |
| `src/main.rs` | Frames to files, live play, `--probe` for what a ray hits |
| `lab/` | The first experiments: the finished film through six blitters (`blit/`), Blender render passes for the resolver |

`compilm/` (ignored) is a checkout of the original repository for reference.

## Credits

*blink* is by Apoorv Darshan and Claude Opus 5.5, MIT licensed
([apoorvdarshan/compilm](https://github.com/apoorvdarshan/compilm), `films/blink`). `src/timeline.rs`,
`src/set.rs` and `src/shots.rs` port its timeline, set dimensions, colours and cameras; its copyright notice is in
`LICENSE`.
