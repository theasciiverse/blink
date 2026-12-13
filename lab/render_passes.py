# Render blink as data for the cell resolver: a multilayer EXR per frame with colour, depth,
# object index, emission and the specular (glossy) light kept apart, so highlights can be drawn
# in their own style. Depth of field and motion blur are off: the resolver does focus itself.
#   blender -b ../compilm/films/blink/blink.blend -P render_passes.py -- --frames=683 --w=800 --h=480 --out=passes
import os
import sys
import bpy

argv = sys.argv[sys.argv.index('--') + 1:] if '--' in sys.argv else []
args = dict(a.lstrip('-').split('=', 1) for a in argv)

prefs = bpy.context.preferences.addons['cycles'].preferences
prefs.compute_device_type = 'HIP'
prefs.get_devices()
for d in prefs.devices:
    d.use = d.type == 'HIP'
sc = bpy.context.scene
sc.cycles.device = 'GPU'
sc.render.compositor_device = 'GPU'

# Tags the resolver reads from the object index pass.
TAGS = {'cursor': 1, 'title_cursor': 1}
for o in bpy.data.objects:
    n = o.name
    if n in TAGS:
        o.pass_index = TAGS[n]
    elif n.startswith(('ch_', 'hello_', 'hist_', 'title_')) and o.type in ('FONT', 'MESH', 'CURVE'):
        o.pass_index = 2            # terminal text: to be drawn as real characters
    elif n.startswith('screen'):
        o.pass_index = 3

vl = sc.view_layers[0]
vl.use_pass_z = True
vl.use_pass_object_index = True
vl.use_pass_emit = True
vl.use_pass_glossy_direct = True
vl.use_pass_glossy_indirect = True
vl.use_pass_glossy_color = True

r = sc.render
r.use_motion_blur = False
r.use_compositing = False          # no bloom: glow is the resolver's job
r.resolution_percentage = 100
r.resolution_x = int(args.get('w', 800))
r.resolution_y = int(args.get('h', 480))
r.image_settings.media_type = 'MULTI_LAYER_IMAGE'
r.image_settings.file_format = 'OPEN_EXR_MULTILAYER'
r.image_settings.color_depth = '16'
r.image_settings.exr_codec = 'ZIP'
sc.cycles.samples = int(args.get('samples', 48))
sc.cycles.use_denoising = True
for cam in bpy.data.cameras:
    cam.dof.use_dof = False

out = os.path.abspath(args.get('out', 'passes'))
os.makedirs(out, exist_ok=True)
for f in [int(x) for x in args['frames'].split(',')]:
    sc.frame_set(f)
    r.filepath = os.path.join(out, f'f{f:05d}.exr')
    bpy.ops.render.render(write_still=True)
    print(f'PASSES {f}', flush=True)
