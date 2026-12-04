"""The prototype's models as glTF binaries for the game to load: each colour scheme's Vanguard figure at low ready,
and first person's arms and carbine as the eye sees them at the hip, with where they go down the sight. What it makes
is generated, so it goes outside git (generated/ by default). Each scheme is made in a Blender of its own, side by
side, and a scheme whose models were made from the same code and the same Blender is kept (keys.json beside them;
FORGE_CACHE=off makes them all again).

Run in Blender's Python (bpy as a module) from anywhere:

    python tools/prototype/export.py [--out generated/models] [--schemes navy,slate,desert] [--procs 3]
"""
import argparse
import hashlib
import json
import os
import subprocess
import sys
from concurrent.futures import ThreadPoolExecutor

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path[:0] = [os.path.join(os.path.dirname(HERE), 'forge'), HERE]

import bpy  # noqa: E402  (Blender first: the forge's modules read its mathutils)

import first_person  # noqa: E402
import hands  # noqa: E402
import layers  # noqa: E402
import render  # noqa: E402
import stage  # noqa: E402
import vanguard  # noqa: E402

ROOT = os.path.dirname(os.path.dirname(HERE))


# Bevy reads a glTF material's emissive strength as nits; Blender's strength 1 shows the same at the exposure both use
# (Bevy's Exposure::BLENDER, ev100 9.7, about 1000 nits to white)
NITS_PER_STRENGTH = 1.2 * 2.0 ** 9.7


def _for_bevy(objects):
    """`objects`' materials as Bevy should draw them. glTF keeps a material's own colours but not the forge's patterns,
    which read the mesh's `rest` points: a pattern's material keeps its base colour, rather than glTF's white. Its
    emission is put in nits."""
    for m in {m for ob in objects for m in ob.data.materials if m}:
        bsdf = m.node_tree.nodes['Principled BSDF']
        for link in list(bsdf.inputs['Base Color'].links):
            m.node_tree.links.remove(link)
        strength = bsdf.inputs['Emission Strength']
        if not m.get('in_nits'):
            strength.default_value *= NITS_PER_STRENGTH
            m['in_nits'] = True


def _export(path, objects):
    """`objects` into the glTF binary at `path`, Y up, their modifiers applied, as they stand: no rig, no animation."""
    bpy.ops.object.select_all(action='DESELECT')
    for ob in objects:
        ob.select_set(True)
    bpy.ops.export_scene.gltf(filepath=path, export_format='GLB', use_selection=True, export_apply=True,
                              export_yup=True, export_cameras=False, export_lights=False, export_animations=False,
                              export_skins=False, export_morph=False)
    print(f'wrote {os.path.relpath(path, ROOT)}', flush=True)


def files(out, scheme):
    """The figure's and the viewmodel's files for `scheme`, as the game loads them."""
    return os.path.join(out, f'vanguard-{scheme}.glb'), os.path.join(out, f'viewmodel-{scheme}.glb')


def figure(A, mat, out, scheme):
    """The figure dressed in the set, the carbine at low ready, its feet on the origin and facing glTF's +Z."""
    p, gear = layers.pose('lowready', 0, 0, layers.PER)
    A.place(p, gear)
    hands.build(gear['axe'], hands.materials_of(mat))
    shown = [ob for ob in bpy.data.objects if ob.type == 'MESH' and not ob.hide_render]
    _for_bevy(shown)
    _export(files(out, scheme)[0], shown)
    print(f'eye {first_person.eye_of(A, p).z:.3f} m over the ground', flush=True)


def viewmodel(A, mat, out, scheme):
    """First person's arms and carbine at the hip, in the eye's frame (glTF's camera: ahead -Z, up +Y), and the empty
    `sight`, whose transform moves them from the hip to down the sight."""
    held = first_person.holds()
    arms = hands.viewmodel(vanguard.SET)
    for ob in A.axe:
        ob.matrix_world = held['hip']
    shown = [*A.axe, *hands.objects((('arm_R', arms[0]), ('arm_L', arms[1])), held['hip'], hands.materials_of(mat))]
    _for_bevy(shown)
    sight = bpy.data.objects.new('sight', None)
    bpy.context.scene.collection.objects.link(sight)
    sight.matrix_world = held['sight'] @ held['hip'].inverted()
    _export(files(out, scheme)[1], [*shown, sight])


def made_from():
    """A digest of what the models are made from: Blender's version and every file of the forge and the prototype."""
    digest = hashlib.sha256(bpy.app.version_string.encode())
    for top in (os.path.join(ROOT, 'tools', 'forge'), HERE):
        for folder, inner, names in os.walk(top):
            inner[:] = sorted(name for name in inner if name != '__pycache__')
            for name in sorted(names):
                path = os.path.join(folder, name)
                digest.update(os.path.relpath(path, ROOT).encode())
                with open(path, 'rb') as file:
                    digest.update(file.read())
    return digest.hexdigest()


def make(scheme, out):
    """One scheme's figure and viewmodel, in this Blender."""
    vanguard.use(scheme)
    bpy.ops.wm.read_factory_settings(use_empty=True)
    stage.setup(16)
    A, mat, _ = render.dress()
    hands.setup(vanguard.SET)
    hands.install()
    figure(A, mat, out, scheme)
    viewmodel(A, mat, out, scheme)


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument('--out', default=os.path.join(ROOT, 'generated', 'models'))
    ap.add_argument('--schemes', default=','.join(vanguard.SCHEMES),
                    help='a comma-separated list of ' + ', '.join(vanguard.SCHEMES))
    ap.add_argument('--procs', type=int, default=os.cpu_count() or 1, help='schemes made at once')
    ap.add_argument('--one', help=argparse.SUPPRESS)
    args = ap.parse_args()
    os.makedirs(args.out, exist_ok=True)
    if args.one:
        make(args.one, args.out)
        return
    schemes = args.schemes.split(',')
    unknown = sorted(set(schemes) - set(vanguard.SCHEMES))
    if unknown:
        ap.error('no scheme ' + ', '.join(unknown))
    key, keys_path = made_from(), os.path.join(args.out, 'keys.json')
    keys = {}
    if os.path.exists(keys_path):
        with open(keys_path) as file:
            keys = json.load(file)
    fresh = os.environ.get('FORGE_CACHE') == 'off'
    left = [s for s in schemes if fresh or keys.get(s) != key or not all(map(os.path.exists, files(args.out, s)))]
    print(f'{len(schemes) - len(left)} of {len(schemes)} schemes unchanged; making {", ".join(left) or "none"}',
          flush=True)

    # one Blender each: the forge keeps its objects in module state a fresh scene would orphan
    def run(scheme):
        return subprocess.run([sys.executable, __file__, '--out', args.out, '--one', scheme]).returncode

    with ThreadPoolExecutor(max(1, args.procs)) as pool:
        codes = dict(zip(left, pool.map(run, left)))
    keys.update({scheme: key for scheme, code in codes.items() if code == 0})
    with open(keys_path, 'w') as file:
        json.dump(keys, file, indent=1, sort_keys=True)
    failed = [scheme for scheme, code in codes.items() if code]
    if failed:
        sys.exit('failed: ' + ', '.join(failed))


if __name__ == '__main__':
    main()
