"""Choose a take of each effect, and make it ready to ship.

  python3 -I sound/pick.py [--force]

For every effect in gen.py's SFX list it measures the takes in lab/sound
(how soon the sound starts, whether it is cut off at the end rather than
dying away, whether there is anything in it at all) and keeps the best,
unless sound/picks.txt already names a take for it: that file is the
record, and the place to choose by ear (one "name take" a line). The
chosen take is trimmed to its first sound, so it starts on its cue,
levelled to one loudness, so the mix's gains (in src/sound.rs) mean the
same for every sound, given a short fade at the end, and written as
sound/fx/NAME.ogg (Vorbis, 48 kHz stereo), which the build embeds.
"""
import math
import os
import struct
import subprocess
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
import gen  # noqa: E402

LAB = os.path.join(HERE, '..', 'lab', 'sound')
FX = os.path.join(HERE, 'fx')
PICKS = os.path.join(HERE, 'picks.txt')
RATE = 48000
# every sound levelled to this (EBU R128, integrated), peaks kept under -1 dBFS;
# beds (rain, the city) sit at it too and the mix's gains put them back
LOUDNESS = -16.0
PEAK = -1.0
BEDS = {'rain_room', 'city_ambience', 'birds_dawn', 'window_draft', 'climb_scramble'}


def pcm(path):
    """Mono samples at 8 kHz, for measuring."""
    raw = subprocess.run(['ffmpeg', '-v', 'error', '-i', path, '-ac', '1', '-ar', '8000', '-f', 's16le', '-'],
                         capture_output=True, check=True).stdout
    return [v / 32768 for v in struct.unpack('<%dh' % (len(raw) // 2), raw)]


def frames(x, n=80):
    """RMS in dB per 10 ms."""
    out = []
    for i in range(0, len(x) - n + 1, n):
        s = sum(v * v for v in x[i:i + n]) / n
        out.append(10 * math.log10(s + 1e-12))
    return out


def measure(path, cue):
    f = frames(pcm(path))
    top = max(f)
    on = next(i for i, v in enumerate(f) if v > top - 30) * 0.01
    tail = sum(f[-5:]) / 5 - top            # the last 50 ms against the loudest moment
    return {'top': top, 'onset': on, 'tail': tail, 'len': len(f) * 0.01}


def score(m, name):
    """Lower is better."""
    if m['top'] < -60:
        return 1e9                          # nothing there
    s = 0.0
    if name not in BEDS:
        s += 10 * max(0.0, m['onset'] - 0.05)   # starts late: off its cue
        s += max(0.0, m['tail'] + 30) * 0.5     # still sounding at the end: cut off
    return s


def loudness(path):
    """Integrated loudness and true peak, from ffmpeg's ebur128."""
    err = subprocess.run(['ffmpeg', '-hide_banner', '-nostats', '-i', path, '-af', 'ebur128=peak=true', '-f', 'null', '-'],
                         capture_output=True, text=True).stderr
    summary = err[err.rindex('Summary:'):]
    i = float(summary.split('I:')[1].split('LUFS')[0])
    p = float(summary.split('Peak:')[1].split('dBFS')[0])
    return i, p


def main():
    picks = {}
    if os.path.exists(PICKS) and '--force' not in sys.argv:
        for ln in open(PICKS):
            p = ln.split('#')[0].split()
            # a line still marked auto was the script's own choice: measure again
            if len(p) == 2 and '# auto' not in ln:
                picks[p[0]] = int(p[1])
    os.makedirs(FX, exist_ok=True)
    lines = []
    for name, spec in gen.SFX.items():
        cue = spec[1]
        takes = sorted(int(f.rsplit('-', 1)[1][:-5]) for f in os.listdir(LAB) if f.startswith(name + '-') and f.endswith('.flac')
                       and f[len(name) + 1:-5].isdigit())
        ms = {t: measure(os.path.join(LAB, f'{name}-{t}.flac'), cue) for t in takes}
        auto = min(takes, key=lambda t: score(ms[t], name))
        take = picks.get(name, auto)
        m = ms[take]
        src = os.path.join(LAB, f'{name}-{take}.flac')
        start = 0.0 if name in BEDS else max(0.0, m['onset'] - 0.01)
        tmp = os.path.join(LAB, f'.{name}.wav')
        subprocess.run(['ffmpeg', '-v', 'error', '-y', '-ss', f'{start:.3f}', '-i', src, '-ar', str(RATE), '-ac', '2', tmp], check=True)
        i, p = loudness(tmp)
        gain = min(LOUDNESS - i, PEAK - p)
        d = m['len'] - start
        fade = 1.0 if name in BEDS else min(0.08, d * 0.2)
        out = os.path.join(FX, f'{name}.ogg')
        subprocess.run(['ffmpeg', '-v', 'error', '-y', '-i', tmp, '-af', f'volume={gain:.2f}dB,afade=t=out:st={d - fade:.3f}:d={fade:.3f}',
                        '-c:a', 'libvorbis', '-q:a', '5', out], check=True)
        os.remove(tmp)
        note = 'chosen by ear' if name in picks else f'auto; onset {m["onset"]:.2f} s, tail {m["tail"]:.0f} dB'
        lines.append(f'{name} {take}  # {note}')
        print(f'{name:16s} take {take}  onset {m["onset"]:.2f}  tail {m["tail"]:5.1f}  gain {gain:+5.1f} dB  {d:5.2f} s')
    # the score's line belongs to score.py: keep it
    if os.path.exists(PICKS):
        lines += [ln.rstrip('\n') for ln in open(PICKS) if ln.startswith('score ')]
    with open(PICKS, 'w') as f:
        f.write('# take of each effect in sound/fx (python3 -I sound/pick.py); to choose by ear, change the number\n'
                '# and delete the line\'s "auto" note\n')
        f.write('\n'.join(lines) + '\n')


if __name__ == '__main__':
    main()
