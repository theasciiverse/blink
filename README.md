<p align="center"><a href="https://asciiverse.sh"><img src="https://asciiverse.sh/img/logo.png" alt="Asciiverse: where text comes alive" width="396"></a></p>

> Part of [Asciiverse](https://asciiverse.sh), a free collection of over 400 terminal games and programs, old and new, installed and launched by one small client, [av](https://asciiverse.sh/get-av.html). To watch this one: `av install blink`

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
cargo run --release                        # play the film in this terminal, with sound; q quits (also --play)
cargo run --release -- --play --mute       # without sound
cargo run --release -- --mix=mix.wav       # the soundtrack alone, as it plays
cargo run --release -- --t=3,9.9 --out=DIR # frames as .ans and .cells
python3 -I ../cine/tools/preview.py DIR/f00239.cells f00239.png
```

So far: the whole film, 0 to 84 s, with its sound: the effects and a score, opening on your own terminal as the programmer pushes and watches the build start, then the cursor's night: out of the screen, across the keyboard and the desk, up the screen, out under the window and over the city to dawn, home again before the programmer comes back, the title, and a last line from Asciiverse.

## Where things are

| Path | What it is |
| --- | --- |
| `src/timeline.rs` | The film's clock, ported from `scene/anim.py`: its beats and shots, keystrokes, the session, the programmer; the cut's own time |
| `src/choreo.rs` | The cursor's journey, the pen and the flight path, from `scene/anim.py` |
| `src/set.rs` | The room, the laptop and its live terminal, the cursor |
| `src/city.rs` | The city outside and the sky, from `scene/city.py` |
| `src/title.rs` | The end title, laid out on the viewer's grid |
| `src/shots.rs` | One camera per shot, from `scene/shots.py`; the terminal shots restaged square on to the laptop |
| `src/opening.rs` | The opening's plain characters on the viewer's own background |
| `src/textures.wgsl` | The textures again, for the graphics card |
| `src/sound.rs` | The film's cue sheet and mix levels (`audio/cues.json`, `audio/mix.py`), and the mixer that plays them live |
| `sound/` | Making the sounds: `gen.py` generates takes, `pick.py` chooses, trims and levels them into `fx/`, `score.py` makes the score in the film's sections; `picks.txt` records which take, to choose by ear |
| `src/main.rs` | Frames to files, live play, `--probe` for what a ray hits |
| `lab/` | The first experiments: the finished film through six blitters (`blit/`), Blender render passes for the resolver |

`compilm/` (ignored) is a checkout of the original repository for reference.

## Credits

*blink* is by Apoorv Darshan and Claude Opus 5.5, MIT licensed
([apoorvdarshan/compilm](https://github.com/apoorvdarshan/compilm), `films/blink`). `src/timeline.rs`,
`src/choreo.rs`, `src/set.rs`, `src/city.rs`, `src/title.rs` and `src/shots.rs` port its timeline, animation, set
dimensions, colours and cameras; `src/sound.rs` its cue sheet and mix levels, and `sound/gen.py` its sound prompts;
its copyright notice is in `LICENSE`.

The sound effects and the score were generated for this version on our own machine with Stable Audio 3 Small SFX and
Small Music by Stability AI
(Stability AI Community License; the outputs are ours). Sounds are decoded with the lewton crate
(MIT/Apache-2.0); on Linux they play through the system's ALSA library, opened at runtime, so a machine without it
plays the film silent; on macOS and Windows through the cpal crate (Apache-2.0).
