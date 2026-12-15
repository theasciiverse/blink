"""Make blink's score: one piece across the whole cut, in the film's sections.

  python3 -I sound/score.py [--takes=N] [--pick=NAME [--why=TEXT]]

Apoorv's score was one ElevenLabs composition planned section by section,
with a length for each (compilm/films/blink/audio/make_audio.py,
score_takes.py). The local models compose one continuous piece and take
the sections only as an order, so, as he did, several takes are made and
the one whose loudness over time best follows the plan is kept: his
sections and target loudness, laid on the cut's clock (our opening, pull
back and holds fall inside Intro and Home). Takes go to lab/sound/
(score-MODEL-N.flac); the chosen one is levelled to -16 LUFS and written as
sound/score.ogg, which the build embeds, after riding each section's level
towards the plan (ride()). --pick=NAME chooses a take by ear
instead (e.g. --pick=score-ace-3), and is recorded in sound/picks.txt.
"""
import math
import os
import subprocess
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
import gen  # noqa: E402
import pick  # noqa: E402

# the cut's clock (src/timeline.rs: INSERTS, cut_of, end)
INSERTS = [(4.3, 12.9), (10.4, 4.0), (75.2, 3.0)]
END = 84.0 + 3.0


def cut_of(t):
    return t + sum(d for a, d in INSERTS if a < t)


CUT = cut_of(END)

# (section, film start, styles, target loudness dB): score_takes.py's PLAN
PLAN = [
    ('Intro', 0.0, 'very quiet, solo felt piano, lonely late night, sparse notes, intimate', -36),
    ('Awakening', 10.5, 'quiet, curious, tiptoeing pizzicato strings, celesta sparkles, playful wonder', -33),
    ('Mischief', 18.4, 'medium volume, bouncy pizzicato, glockenspiel, light clarinet, playful and cute', -29),
    ('Uh-oh', 27.0, 'near silence, one soft held note, comedic pause, very quiet', -46),
    ('Climb', 31.6, 'strings building from quiet to strong, rising hopeful melody, gentle timpani', -27),
    ('Threshold', 40.5, 'quiet, suspense, held high strings, breath before a leap', -36),
    ('Flight', 45.0, 'loud, soaring full orchestra, sweeping strings, french horns, joyful, triumphant', -18),
    ('Dawn', 60.0, 'sudden quiet, shimmering strings, awe, sunrise', -32),
    ('Race home', 63.0, 'loud, urgent, fast string ostinato, ticking clock, driving', -20),
    ('Home', 69.2, 'very quiet, solo piano, reprise of the opening theme, tender, warm, resolution', -34),
    ('Title', 78.6, 'very quiet, soft final piano chord with celesta, fade out to silence', -42),
]
SECTIONS = [(n, cut_of(t), (cut_of(PLAN[i + 1][1]) if i + 1 < len(PLAN) else CUT), st, db)
            for i, (n, t, st, db) in enumerate(PLAN)]

STYLE = ('cinematic orchestral score for an animated short film, instrumental, whimsical, heartfelt, felt piano, '
         'celesta, pizzicato strings, great production quality, no vocals, no drums kit, no electronic beat')


def ace_lyrics():
    # ACE-Step reads section tags from the lyrics; an instrumental has no words
    return '\n\n'.join(f'[{n}: {st}]\n[instrumental]' for n, _, _, st, _ in SECTIONS)


def sa3_prompt():
    order = '; then '.join(f'{n.lower()}: {st}' for n, _, _, st, _ in SECTIONS)
    return f'{STYLE}. In order: {order}.'


def fit(path):
    """How far the take's loudness per section is from the plan, in dB,
    after removing the take's overall level (only the shape counts)."""
    x = pick.pcm(path)
    vals = []
    for _, a, b, _, db in SECTIONS:
        seg = x[int(a * 8000):int(b * 8000)]
        r = math.sqrt(sum(v * v for v in seg) / max(1, len(seg))) + 1e-9
        vals.append((20 * math.log10(r), db, b - a))
    off = sum((m - t) * d for m, t, d in vals) / sum(d for _, _, d in vals)
    return math.sqrt(sum((m - off - t) ** 2 * d for m, t, d in vals) / sum(d for _, _, d in vals))


RIDE = (-10.0, 6.0)   # how far a section may be turned down or up, dB
RAMP = 1.5            # seconds between one section's level and the next


def ride(wav, name):
    """The take turned section by section towards the plan's loudness, as a
    mixer rides the fader: the models compose one piece and take the
    sections only as an order, so the shape comes from here."""
    import numpy as np
    raw = subprocess.run(['ffmpeg', '-v', 'error', '-i', wav, '-f', 'f32le', '-'], capture_output=True, check=True).stdout
    x = np.frombuffer(raw, dtype=np.float32).reshape(-1, 2).copy()
    mono = x.mean(axis=1)
    r = pick.RATE
    meas = []
    for _, a, b, _, db in SECTIONS:
        seg = mono[int(a * r):int(b * r)]
        meas.append((20 * np.log10(np.sqrt(np.mean(seg ** 2)) + 1e-9), db, b - a))
    off = sum((m - t) * d for m, t, d in meas) / sum(d for _, _, d in meas)
    gains = [float(np.clip(t - (m - off), *RIDE)) for m, t, _ in meas]
    t = np.arange(len(x)) / r
    g = np.full(len(x), gains[0])
    for (sec, a, _, _, _), gi, gp in zip(SECTIONS[1:], gains[1:], gains[:-1]):
        k = np.clip((t - (a - RAMP / 2)) / RAMP, 0, 1)
        g = g + (gi - gp) * k
    x *= (10 ** (g / 20))[:, None]
    print(name, 'ridden by', ' '.join(f'{n} {gi:+.0f}' for (n, *_), gi in zip(SECTIONS, gains)), 'dB')
    out = wav[:-4] + '-ridden.wav'
    subprocess.run(['ffmpeg', '-v', 'error', '-y', '-f', 'f32le', '-ar', str(r), '-ac', '2', '-i', '-', out],
                   input=x.astype(np.float32).tobytes(), check=True)
    return out


def main():
    takes = next((int(a.split('=')[1]) for a in sys.argv[1:] if a.startswith('--takes=')), 6)
    chosen = next((a.split('=')[1] for a in sys.argv[1:] if a.startswith('--pick=')), None)
    os.makedirs(gen.OUT, exist_ok=True)
    secs = round(CUT, 2)
    if not chosen:
        gen.call('/free', {'unload_models': True, 'free_memory': True})
        for k in range(1, takes + 1):
            for model in ('ace', 'sa3'):
                out = os.path.join(gen.OUT, f'score-{model}-{k}.flac')
                if os.path.exists(out):
                    continue
                if model == 'ace':
                    g = gen.ace_step(STYLE, secs, 2000 + k)
                    g['4']['inputs']['lyrics'] = ace_lyrics()
                else:
                    g = gen.stable_audio('stable_audio_3_small_music.safetensors', sa3_prompt(), secs, 2000 + k)
                t = gen.run(g, out)
                print(f'{os.path.basename(out)}: {t:.1f} s', flush=True)
    scores = {}
    for f in sorted(os.listdir(gen.OUT)):
        if f.startswith('score-') and f.endswith('.flac'):
            scores[f[:-5]] = fit(os.path.join(gen.OUT, f))
    for n, e in sorted(scores.items(), key=lambda s: s[1]):
        print(f'{n}: off the plan by {e:.1f} dB')
    name = chosen or min(scores, key=scores.get)
    src = os.path.join(gen.OUT, name + '.flac')
    tmp = os.path.join(gen.OUT, '.score.wav')
    subprocess.run(['ffmpeg', '-v', 'error', '-y', '-i', src, '-ar', str(pick.RATE), '-ac', '2', tmp], check=True)
    shaped = ride(tmp, name)
    i, p = pick.loudness(shaped)
    gain = min(pick.LOUDNESS - i, pick.PEAK - p)
    out = os.path.join(HERE, 'score.ogg')
    subprocess.run(['ffmpeg', '-v', 'error', '-y', '-i', shaped, '-af', f'volume={gain:.2f}dB,afade=t=out:st={CUT - 4:.2f}:d=4',
                    '-c:a', 'libvorbis', '-q:a', '5', out], check=True)
    os.remove(tmp)
    os.remove(shaped)
    lines = [ln for ln in open(pick.PICKS)] if os.path.exists(pick.PICKS) else []
    lines = [ln for ln in lines if not ln.startswith('score ')]
    why = next((a.split('=', 1)[1] for a in sys.argv[1:] if a.startswith('--why=')), 'chosen by ear')
    note = why if chosen else f'auto; off the plan by {scores[name]:.1f} dB'
    lines.append(f'score {name}  # {note}\n')
    open(pick.PICKS, 'w').write(''.join(lines))
    print(f'score: {name} ({note}), gain {gain:+.1f} dB -> sound/score.ogg')


if __name__ == '__main__':
    main()
