# Render blink frames for terminal tests, on this machine's GPU (HIP), at a size of our choosing.
#   blender -b ../compilm/films/blink/blink.blend -P render_lab.py -- --frames=1,2 --w=800 --out=frames
import os
import sys
import time
import bpy

argv = sys.argv[sys.argv.index('--') + 1:] if '--' in sys.argv else []
args = dict(a.lstrip('-').split('=', 1) for a in argv)

prefs = bpy.context.preferences.addons['cycles'].preferences
for kind in ('HIP', 'NONE'):
    try:
        prefs.compute_device_type = kind
        break
    except TypeError:
        continue
prefs.get_devices()
gpu = False
for d in prefs.devices:
    d.use = d.type == prefs.compute_device_type and d.type != 'CPU'
    gpu |= d.use
sc = bpy.context.scene
sc.cycles.device = 'GPU' if gpu else 'CPU'
sc.cycles.denoising_use_gpu = gpu
sc.render.compositor_device = 'GPU' if gpu else 'CPU'
print('DEVICE', prefs.compute_device_type, [d.name for d in prefs.devices if d.use], flush=True)

w = int(args.get('w', 800))
sc.render.resolution_percentage = 100
sc.render.resolution_x = w
sc.render.resolution_y = round(w * 818 / 1920)
sc.cycles.samples = int(args.get('samples', 32))
out = os.path.abspath(args.get('out', 'frames'))
os.makedirs(out, exist_ok=True)
for f in [int(x) for x in args['frames'].split(',')]:
    sc.frame_set(f)
    sc.render.filepath = os.path.join(out, f'f{f:05d}.png')
    t = time.time()
    bpy.ops.render.render(write_still=True)
    print(f'FRAME {f} {time.time() - t:.1f}s', flush=True)
