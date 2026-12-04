"""The prototype's models as glTF binaries for the game to load: each colour scheme's Vanguard figure at low ready,
and first person's arms and carbine as the eye sees them at the hip, with where they go down the sight. What it makes
is generated, so it goes outside git (generated/ by default).

Run in Blender's Python (bpy as a module) from anywhere:

    python tools/prototype/export.py [--out generated/models] [--schemes navy,slate,desert]
"""
import argparse
import os
import subprocess
import sys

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


def figure(A, mat, out, scheme):
    """The figure dressed in the set, the carbine at low ready, its feet on the origin and facing glTF's +Z."""
    p, gear = layers.pose('lowready', 0, 0, layers.PER)
    A.place(p, gear)
    hands.build(gear['axe'], hands.materials_of(mat))
    shown = [ob for ob in bpy.data.objects if ob.type == 'MESH' and not ob.hide_render]
    _for_bevy(shown)
    _export(os.path.join(out, f'vanguard-{scheme}.glb'), shown)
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
    _export(os.path.join(out, f'viewmodel-{scheme}.glb'), [*shown, sight])


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument('--out', default=os.path.join(ROOT, 'generated', 'models'))
    ap.add_argument('--schemes', default=','.join(vanguard.SCHEMES),
                    help='a comma-separated list of ' + ', '.join(vanguard.SCHEMES))
    args = ap.parse_args()
    schemes = args.schemes.split(',')
    if len(schemes) > 1:   # one Blender each: the forge keeps its objects in module state a fresh scene would orphan
        for scheme in schemes:
            subprocess.run([sys.executable, __file__, '--out', args.out, '--schemes', scheme], check=True)
        return
    os.makedirs(args.out, exist_ok=True)
    vanguard.use(schemes[0])
    bpy.ops.wm.read_factory_settings(use_empty=True)
    stage.setup(16)
    A, mat, _ = render.dress()
    hands.setup(vanguard.SET)
    hands.install()
    figure(A, mat, args.out, schemes[0])
    viewmodel(A, mat, args.out, schemes[0])


if __name__ == '__main__':
    main()
