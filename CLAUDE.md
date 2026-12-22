# blink (Asciiverse cinema)

Apoorv Darshan's Compilm short *blink* (MIT), re-rendered natively for the terminal. Public repo
theasciiverse/blink (1.0.0 released 2026-12-15, the first film in the catalog). The renderer is `../cine` (its own repo, theasciiverse/cine; path dependency); its `DESIGN.md` holds the
design, the decisions and what each take taught. Update that, not this file, with renderer lessons.

- `compilm/` is the original repository (github.com/apoorvdarshan/compilm), ignored here; the film is in
  `compilm/films/blink/scene/` (`anim.py` timeline, `shots.py` cameras, `laptop.py`, `room.py`, `materials.py`)
- The whole film is ported (S01 to S18). The cursor's choreography is in `src/choreo.rs`, the city and sky in
  `src/city.rs`, the end title in `src/title.rs`; the film's own Cycles frames to compare against are in `lab/frames`
  (frame f is film time (f-1)/24)
- Ports keep Blender's coordinates and the film's names and numbers, so a value can be checked against the source;
  deliberate restaging is marked as such in the code
- Traces on the graphics card (cine's `gpu.rs`) when there is a real one, else on the CPU (`--cpu` forces it);
  textures exist twice, as closures (`set.rs`, `city.rs`, `title.rs`) and as WGSL in `src/textures.wgsl`: change both, then compare
  frames against `--cpu`
- Run: `cargo run --release -- --play`; frames with `--t=...,... --out=DIR`, previews with
  `../cine/tools/preview.py`; `--probe=T,X,Y` says what a ray hits
- Lab output (renders, passes, videos) stays out of git; scripts go in
- Sound: the film's cue sheet and mix levels are in `src/sound.rs`, played live from the cut's clock (`--mute` to
  silence, `--mix=FILE.wav` renders the soundtrack). Effects are made locally with Stable Audio 3 through ComfyUI
  (`sound/gen.py`, takes in `lab/sound/`), chosen, trimmed and levelled into `sound/fx/*.ogg` by `sound/pick.py`;
  `sound/picks.txt` says which take, and is where a take is chosen by ear. The score (`sound/score.py`, Stable Audio 3
  Small Music) follows the film's sections on the cut's clock, ridden towards their loudness; it sits 12 dB under the
  effects (David wants them heard clearly) and ducks 6 dB under each sharp effect
- The cut departs from the film: it opens on the viewer's real terminal (`src/opening.rs`), pulls back to the
  screen on black, lights the room, and holds on the build's output. Film time and the cut's time are mapped in
  `src/timeline.rs` (`INSERTS`, `film`, `cut_of`); `--t`, `--from` and `--to` are the cut's. Designed in
  `../cine/DESIGN.md` ("The opening, second take"); `--no-opening` renders the session instead of plain characters
- Release: `./release.sh` builds the Linux (x86_64, aarch64, glibc 2.31, not musl: wgpu and ALSA load at runtime) and
  Windows archives with SHA256SUMS into `dist/`, attached to a `v*` GitHub release; macOS is built by cine's
  `blink-macos` workflow (cine is private and the org has deploy keys off; there it reads both), and its artifacts
  are added to the release with their lines in SHA256SUMS; Windows ARM64 (aarch64-pc-windows-msvc, Rust 1.93.1,
  crt-static) likewise by cine's `blink-windows-arm64` workflow (added to v1.0.0 on 2026-12-22). The catalog preview is `asciiverse/blink.cast` (castrec, trimmed, recast to
  stay under Pages' 25 MiB), copied to hub's `site/casts/`
