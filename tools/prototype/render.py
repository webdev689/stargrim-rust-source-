"""The Stargrim prototype: the Vanguard set and the carbine, made by the forge and held with No Shores' own
first-person hands, shot in third and first person to judge the look.

Run in Blender's Python (bpy as a module) from anywhere:

    python tools/prototype/render.py --out generated/shots --scheme navy [--samples 48] [--only tp_front,vm_hip]
    python tools/prototype/sheet.py generated/shots generated/navy.jpg "Stargrim prototype (navy)"
"""
import argparse
import os
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path[:0] = [os.path.join(os.path.dirname(HERE), 'forge'), HERE]

import bpy  # noqa: E402  (Blender first: the forge's modules read its mathutils)
import numpy as np  # noqa: E402
from mathutils import Vector  # noqa: E402

import armour  # noqa: E402
import guns3p as G  # noqa: E402
import layers  # noqa: E402
import stage  # noqa: E402
import vanguard  # noqa: E402

SHOTS = ('tp_front', 'tp_shoulder', 'hands_r', 'support', 'turn', 'vm_hip', 'vm_ads')


def dress():
    """The male body in the set, its face hidden, the carbine in place of its weapon. Gives the figure, the set's
    materials and the names of the figure's objects."""
    _, layers.PER = layers.load_body('male')
    A = layers.Dressed('male')
    mat, skins = armour.dress(A.M, A.skins[0], A.parts, vanguard.SET)
    A.skins += skins
    A.covers = armour.gauntlet_hands(A.hands, mat, armour.STYLE[vanguard.SET])
    for sk in A.skins[1:]:
        if sk.ob.name in ('face', 'hood', 'paint.face_hooded'):
            sk.ob.hide_render = True
    vanguard.groin(A, mat)
    vanguard.recolour()
    for ob in A.axe:
        bpy.data.objects.remove(ob, do_unlink=True)
    figure = {ob.name for ob in bpy.data.objects}
    import carbine
    A.axe = carbine.build_rifle()
    return A, mat, figure


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument('--out', required=True)
    ap.add_argument('--samples', type=int, default=48)
    ap.add_argument('--only', default='', help='a comma-separated list of ' + ', '.join(SHOTS))
    ap.add_argument('--scale', type=float, default=1.0)
    ap.add_argument('--scheme', default='navy', choices=tuple(vanguard.SCHEMES))
    args = ap.parse_args()
    only = set(filter(None, args.only.split(',')))
    os.makedirs(args.out, exist_ok=True)
    vanguard.use(args.scheme)
    bpy.ops.wm.read_factory_settings(use_empty=True)
    stage.setup(16)
    import first_person
    import hands
    import scene
    A, mat, figure = dress()
    hands.setup(vanguard.SET)
    hands.install()
    scene.lights_and_world()
    scene.ground()
    size = (int(1280 * args.scale), int(800 * args.scale))

    def want(name):
        return not only or name in only

    def shoot(name, at, look, lens=50.0, frame=size):
        scene.camera(at, look, lens=lens)
        scene.shoot(os.path.join(args.out, f'{name}.png'), frame, args.samples)

    def posed(anim, key):
        p, gear = layers.pose(anim, key, 0, layers.PER)
        A.place(p, gear)
        hands.build(gear['axe'], hands.materials_of(mat))
        return p, gear

    p, gear = posed('gunshot', 1)
    M = gear['axe']

    def gun(pt):
        """A gun-space point (x right, y ahead, z up) in the world."""
        return M @ Vector(G._frame(np.array(pt, dtype=float)).tolist())

    def way(pt):
        return (gun(pt) - gun((0, 0, 0))).normalized()
    aim = way((0, 1, 0))
    if want('tp_front'):
        shoot('tp_front', (-1.7, -2.6, 1.55), (0.0, 0.0, 1.05))
    if want('tp_shoulder'):
        sh = p.world()['uarm_R'].translation
        at = sh - aim * 1.25 + Vector((0, 0, 0.30)) + aim.cross(Vector((0, 0, 1))).normalized() * 0.55
        shoot('tp_shoulder', at, sh + aim * 6.0 + Vector((0, 0, -0.1)), lens=32.0)
    if want('hands_r'):
        c = gun((0.0, -0.02, 0.0))
        shoot('hands_r', c + way((1, 0.5, 0.2)) * 0.45, c)
    if want('support'):   # the support hand from four sides, a work lamp over each camera
        c = M @ Vector(hands.STATE['L'][0].tolist())
        lamp_d = bpy.data.lights.new('work', 'POINT')
        lamp_d.energy = 25.0
        lamp = bpy.data.objects.new('work', lamp_d)
        bpy.context.scene.collection.objects.link(lamp)
        for k, side in enumerate(((-1, 0.3, -0.6), (-1, -0.2, 0.15), (0.2, 0.2, -1), (0.6, 1.0, 0.1))):
            at = c + way(side) * 0.32
            lamp.location = at + Vector((0, 0, 0.15))
            shoot(f'support{k}', at, c)
        bpy.data.objects.remove(lamp, do_unlink=True)
    if want('turn'):   # the set at rest, the carbine at low ready, from four sides
        posed('lowready', 0)
        for k, (x, y) in enumerate(((0, -1), (-0.71, -0.71), (-1, 0), (0, 1))):
            shoot(f'turn{k}', (x * 3.4, y * 3.4, 1.2), (0, 0, 0.95), frame=(int(560 * args.scale), size[1]))
    if want('vm_hip') or want('vm_ads'):
        first_person.shots(A, mat, args.out, size, args.samples, figure, want)
    print('done', flush=True)


if __name__ == '__main__':
    main()
