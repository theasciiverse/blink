"""Generate blink's sounds locally, through ComfyUI on beast's card.

  python3 -I sound/gen.py [NAME ...] [--takes=N] [--list]

Effects come from Stable Audio 3 Small SFX, the score from ACE-Step 1.5
turbo and, to compare, Stable Audio 3 Small Music. Each take is saved as
lab/sound/NAME-TAKE.flac (lab output stays out of git). The effect prompts
start from Apoorv Darshan's own (compilm/films/blink/audio/make_audio.py),
so the first comparison is with what the film used.
"""
import json
import os
import sys
import time
import urllib.parse
import urllib.request

COMFY = os.environ.get('COMFY', 'http://127.0.0.1:8188')
HERE = os.path.dirname(os.path.abspath(__file__))
OUT = os.path.join(HERE, '..', 'lab', 'sound')

VOICE = 'a tiny cute robot creature, clean close-up sound, no music, no background noise'

# name: (prompt, cue seconds, prompt influence, loop): Apoorv's list as he wrote
# it (ElevenLabs' prompt influence and loop flag are unused here). Each is
# generated a little longer than its cue, so it can fade instead of stop.
SFX = {
    'chirp_curious': (f'{VOICE}: short curious rising chirp, two soft electronic beeps going up', 0.8, 0.6, False),
    'chirp_dazed': (f'{VOICE}: dizzy wobbly descending warble beep', 1.0, 0.6, False),
    'chirp_wow': (f'{VOICE}: amazed soft "ooh" chirp, warm rising electronic tone', 1.0, 0.6, False),
    'chirp_happy': (f'{VOICE}: happy bubbly trill, quick cheerful beeps', 0.8, 0.6, False),
    'chirp_startle': (f'{VOICE}: startled squeak, quick high electronic yelp', 0.6, 0.6, False),
    'chirp_giggle': (f'{VOICE}: giggling, bubbly electronic chirps', 1.0, 0.6, False),
    'chirp_uhoh': (f'{VOICE}: "uh-oh", two-note descending worried electronic beep', 0.9, 0.6, False),
    'chirp_worried': (f'{VOICE}: nervous quiet whimper beep', 0.8, 0.6, False),
    'chirp_sigh': (f'{VOICE}: relieved sigh, soft descending electronic tone', 1.1, 0.6, False),
    'chirp_awe': (f'{VOICE}: soft amazed hum, gentle rising electronic tone full of wonder', 1.6, 0.6, False),
    'chirp_gulp': (f'{VOICE}: nervous gulp, small electronic bloop', 0.6, 0.6, False),
    'chirp_alarm': (f'{VOICE}: alarmed quick beeps, realizing it is late', 0.9, 0.6, False),
    'chirp_wink': (f'{VOICE}: single soft playful blip', 0.5, 0.6, False),
    'typing_a': ('fast typing on a quiet laptop keyboard, short burst, close microphone, quiet room at night', 1.6, 0.5, False),
    'typing_b': ('quick typing of a short word on a laptop keyboard, close microphone, quiet room', 1.0, 0.5, False),
    'typing_c': ('steady typing on a laptop keyboard, short command, close microphone, quiet room', 1.6, 0.5, False),
    'enter': ('single laptop keyboard enter key press, crisp click, close up', 0.5, 0.6, False),
    'key_click': ('single soft laptop key press, small click, close up', 0.5, 0.6, False),
    'chair_stand': ('office chair creaks as someone stands up, quiet room at night', 1.6, 0.5, False),
    'footsteps_away': ('soft footsteps walking away on a wooden floor, receding', 2.2, 0.5, False),
    'door_close': ('bedroom door closing softly with a latch click, heard from inside the room', 1.6, 0.5, False),
    'door_open': ('bedroom door opening with a latch click and a soft creak', 1.6, 0.5, False),
    'footsteps_return': ('soft footsteps approaching on a wooden floor', 1.8, 0.5, False),
    'chair_sit': ('office chair creaks as someone sits down', 1.4, 0.5, False),
    'lcd_press': ('soft plastic creak of a laptop screen pressed gently, subtle', 0.7, 0.5, False),
    'lcd_press_hard': ('laptop screen pressed harder, plastic creak with a faint electronic buzz', 0.9, 0.5, False),
    'pop': ('magical soft pop with a sparkly shimmer, like a bubble bursting into light', 1.2, 0.5, False),
    'pop_small': ('small soft cork-like pop', 0.5, 0.5, False),
    'tiny_land': ('tiny plastic object lands softly on a laptop keyboard, small click', 0.5, 0.6, False),
    'tiny_land_wood': ('tiny object lands on a wooden desk, soft tap', 0.5, 0.6, False),
    'tiny_whoosh': ('tiny quick whoosh of a small object jumping', 0.6, 0.5, False),
    'mug_ding': ('light tap on a ceramic coffee mug, gentle ringing ding', 1.6, 0.6, False),
    'pen_bump': ('light knock against a wooden pencil on a desk', 0.5, 0.5, False),
    'pen_roll': ('wooden pencil rolling across a wooden desk', 1.5, 0.6, False),
    'pen_clatter': ('a pencil falls onto a wooden floor and bounces, clattering', 1.6, 0.6, False),
    'climb_scramble': ('tiny quick soft taps on a glass screen, a small creature climbing', 3.6, 0.5, False),
    'leap_whoosh': ('soft airy whoosh of a small leap', 0.9, 0.5, False),
    'window_draft': ('cold wind blowing through a narrow open window gap, soft whistle', 3.0, 0.5, False),
    'squeeze': ('small rubbery squeeze squeak', 0.8, 0.5, False),
    'squeeze_fast': ('quick rubbery squeak and whoosh', 0.6, 0.5, False),
    'fly_whoosh': ('fast whoosh of a small object flying past the camera', 1.3, 0.5, False),
    'car_pass': ('a car passing on a wet street at night, tire hiss', 3.5, 0.5, False),
    'birds_dawn': ('a few early morning birds chirping at dawn in a city, sparse and gentle', 6.5, 0.5, False),
    'screen_dive': ('quick magical zip with a soft digital shimmer, diving into a screen', 1.0, 0.5, False),
    'rain_room': ('gentle steady rain against a window, heard from inside a quiet room at night', 30.0, 0.4, True),
    'city_ambience': ('night city ambience heard from a sixth floor ledge after rain, wet streets, distant traffic, light wind, no music', 26.0, 0.4, False),
}

# The film's first two score sections (Intro 10.5 s, Awakening 7.9 s), as one brief.
SCORE_TAGS = ('cinematic orchestral score for an animated short film, instrumental, whimsical, heartfelt, '
              'felt piano, celesta, pizzicato strings, lonely late night mood, sparse soft piano notes, quiet, '
              'intimate, then curious tiptoeing pizzicato strings, celesta sparkles, playful wonder')
SCORE_SECONDS = 18.4
MUSIC = {
    'score_ace': ('ace', SCORE_TAGS),
    'score_sa3': ('sa3', SCORE_TAGS + ', no vocals, no drums'),
}


def stable_audio(ckpt, prompt, seconds, seed):
    return {
        '1': {'class_type': 'CheckpointLoaderSimple', 'inputs': {'ckpt_name': ckpt}},
        '2': {'class_type': 'CLIPLoader', 'inputs': {'clip_name': 't5gemma_b_b_ul2.safetensors', 'type': 'stable_audio'}},
        '3': {'class_type': 'CLIPTextEncode', 'inputs': {'text': prompt, 'clip': ['2', 0]}},
        '4': {'class_type': 'CLIPTextEncode', 'inputs': {'text': '', 'clip': ['2', 0]}},
        '5': {'class_type': 'EmptyLatentAudio', 'inputs': {'seconds': seconds, 'batch_size': 1}},
        # the distilled models: 8 steps, cfg 1, lcm (as ComfyUI's Stable Audio 3 template)
        '6': {'class_type': 'KSampler', 'inputs': {'model': ['1', 0], 'seed': seed, 'steps': 8, 'cfg': 1.0, 'sampler_name': 'lcm',
                                                   'scheduler': 'simple', 'positive': ['3', 0], 'negative': ['4', 0],
                                                   'latent_image': ['5', 0], 'denoise': 1.0}},
        '7': {'class_type': 'VAEDecodeAudio', 'inputs': {'samples': ['6', 0], 'vae': ['1', 2]}},
        '8': {'class_type': 'SaveAudio', 'inputs': {'audio': ['7', 0], 'filename_prefix': 'audio/blink'}},
    }


def ace_step(tags, seconds, seed):
    # as ComfyUI's ACE-Step 1.5 split template: turbo, 8 steps, cfg 1, shift 3
    return {
        '1': {'class_type': 'UNETLoader', 'inputs': {'unet_name': 'acestep_v1.5_turbo.safetensors', 'weight_dtype': 'default'}},
        '2': {'class_type': 'DualCLIPLoader', 'inputs': {'clip_name1': 'qwen_0.6b_ace15.safetensors', 'clip_name2': 'qwen_1.7b_ace15.safetensors', 'type': 'ace'}},
        '3': {'class_type': 'VAELoader', 'inputs': {'vae_name': 'ace_1.5_vae.safetensors'}},
        '4': {'class_type': 'TextEncodeAceStepAudio1.5', 'inputs': {
            'clip': ['2', 0], 'tags': tags, 'lyrics': '[Instrumental]', 'seed': seed, 'bpm': 84, 'duration': seconds,
            'timesignature': '4', 'language': 'en', 'keyscale': 'D major', 'generate_audio_codes': True,
            'cfg_scale': 2.0, 'temperature': 0.85, 'top_p': 0.9, 'top_k': 0, 'min_p': 0.0}},
        '5': {'class_type': 'ConditioningZeroOut', 'inputs': {'conditioning': ['4', 0]}},
        '6': {'class_type': 'EmptyAceStep1.5LatentAudio', 'inputs': {'seconds': seconds, 'batch_size': 1}},
        '7': {'class_type': 'ModelSamplingAuraFlow', 'inputs': {'model': ['1', 0], 'shift': 3.0}},
        '8': {'class_type': 'KSampler', 'inputs': {'model': ['7', 0], 'seed': seed, 'steps': 8, 'cfg': 1.0, 'sampler_name': 'euler',
                                                   'scheduler': 'simple', 'positive': ['4', 0], 'negative': ['5', 0],
                                                   'latent_image': ['6', 0], 'denoise': 1.0}},
        '9': {'class_type': 'VAEDecodeAudio', 'inputs': {'samples': ['8', 0], 'vae': ['3', 0]}},
        '10': {'class_type': 'SaveAudio', 'inputs': {'audio': ['9', 0], 'filename_prefix': 'audio/blink'}},
    }


def gen_seconds(cue):
    """Length to generate for a cue: room to ring out, at least a second."""
    return round(max(1.0, cue * 1.3 + 0.4), 2)


def call(path, body=None):
    req = urllib.request.Request(COMFY + path, data=None if body is None else json.dumps(body).encode(),
                                 headers={'Content-Type': 'application/json'})
    with urllib.request.urlopen(req, timeout=60) as r:
        return r.read()


def run(graph, out_file):
    pid = json.loads(call('/prompt', {'prompt': graph}))['prompt_id']
    t0 = time.time()
    while True:
        h = json.loads(call(f'/history/{pid}'))
        if pid in h:
            st = h[pid].get('status', {})
            if st.get('status_str') == 'error':
                msgs = [m for m in st.get('messages', []) if m[0] == 'execution_error']
                raise RuntimeError(json.dumps(msgs)[:2000])
            outs = [a for o in h[pid]['outputs'].values() for a in o.get('audio', [])]
            if outs:
                a = outs[0]
                q = urllib.parse.urlencode({'filename': a['filename'], 'subfolder': a['subfolder'], 'type': a['type']})
                with open(out_file, 'wb') as f:
                    f.write(call('/view?' + q))
                return time.time() - t0
        time.sleep(0.5)


def main():
    args = [a for a in sys.argv[1:] if not a.startswith('--')]
    takes = next((int(a.split('=')[1]) for a in sys.argv[1:] if a.startswith('--takes=')), 2)
    every = list(SFX) + list(MUSIC)
    if '--list' in sys.argv:
        print('\n'.join(every))
        return
    os.makedirs(OUT, exist_ok=True)
    call('/free', {'unload_models': True, 'free_memory': True})
    for name in args or every:
        for take in range(1, takes + 1):
            seed = 1000 + take
            if name in SFX:
                prompt, cue = SFX[name][0], SFX[name][1]
                g = stable_audio('stable_audio_3_small_sfx.safetensors', prompt, gen_seconds(cue), seed)
            else:
                kind, tags = MUSIC[name]
                g = ace_step(tags, SCORE_SECONDS, seed) if kind == 'ace' else \
                    stable_audio('stable_audio_3_small_music.safetensors', tags, SCORE_SECONDS, seed)
            out = os.path.join(OUT, f'{name}-{take}.flac')
            secs = run(g, out)
            print(f'{name} take {take}: {secs:.1f} s -> {os.path.relpath(out)}', flush=True)


if __name__ == '__main__':
    main()
