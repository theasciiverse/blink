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

# name: (prompt, seconds)
SFX = {
    'rain_room': ('gentle steady rain against a window, heard from inside a quiet room at night', 30.0),
    'typing_a': ('fast typing on a quiet laptop keyboard, short burst, close microphone, quiet room at night', 2.0),
    'enter': ('single laptop keyboard enter key press, crisp click, close up', 1.0),
    'mug_ding': ('light tap on a ceramic coffee mug, gentle ringing ding', 2.0),
    'car_pass': ('a car passing on a wet street at night, tire hiss', 4.0),
    'chirp_curious': (f'{VOICE}: short curious rising chirp, two soft electronic beeps going up', 1.0),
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
                prompt, secs = SFX[name]
                g = stable_audio('stable_audio_3_small_sfx.safetensors', prompt, secs, seed)
            else:
                kind, tags = MUSIC[name]
                g = ace_step(tags, SCORE_SECONDS, seed) if kind == 'ace' else \
                    stable_audio('stable_audio_3_small_music.safetensors', tags, SCORE_SECONDS, seed)
            out = os.path.join(OUT, f'{name}-{take}.flac')
            secs = run(g, out)
            print(f'{name} take {take}: {secs:.1f} s -> {os.path.relpath(out)}', flush=True)


if __name__ == '__main__':
    main()
