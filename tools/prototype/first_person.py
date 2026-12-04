"""First person as No Shores draws it: the arms and the carbine before the eye, held as fpguns.py holds the
Thunderlock, the figure gone. The eye is the figure's own, looking level along its aim."""
import math
import os

import bpy
import numpy as np
from mathutils import Matrix, Vector

import armour
import fpguns
import fpstage
import guns3p as G
import hands
import layers
from rig import rest
from scene import camera, shoot
from vanguard import SET

# No Shores' own hold is the grip on screen point [280, 196], 0.32 m out, the bore 1 degree left: this carbine is the
# bulkier, so it sits a little further out and in, both hands in view (specs/THUNDERLOCK.json's `hold`)
HIP = {'grip': [262.0, 182.0], 'depth': 0.38, 'yaw': 3.0, 'pitch': 0.5, 'cant': -10.0}
# down the sight: the reticle on the screen's middle, this far out
SIGHT = 0.338
EYE_LAMP, KEY_SUN = 25.0, 2.5   # watts by the eye (No Shores lights its hands so); the key from over the shoulder


def _lights(eye, ahead, right, up):
    lamp_d = bpy.data.lights.new('eye', 'POINT')
    lamp_d.energy = EYE_LAMP
    lamp = bpy.data.objects.new('eye', lamp_d)
    bpy.context.scene.collection.objects.link(lamp)
    lamp.location = eye + right * 0.12 + up * 0.10 - ahead * 0.05
    sun_d = bpy.data.lights.new('behind', 'SUN')
    sun_d.energy = KEY_SUN
    sun_d.angle = math.radians(8.0)
    sun = bpy.data.objects.new('behind', sun_d)
    bpy.context.scene.collection.objects.link(sun)
    sun.rotation_euler = (ahead - up * 0.9 - right * 0.5).to_track_quat('-Z', 'Y').to_euler()
    return lamp, sun


def _hip_hold():
    """HIP as the gun's place before the eye (fpguns.hold_pose's frame): the grip, the bore's way and the belly's."""
    S = fpguns.SHAPES['thunderlock']
    yaw, pitch = math.radians(HIP['yaw']), math.radians(HIP['pitch'])
    d = np.array([-math.sin(yaw) * math.cos(pitch), math.cos(yaw) * math.cos(pitch), math.sin(pitch)])
    down = fpguns._unit(np.array([0.0, 0.0, -1.0]) - d * -d[2])
    return fpstage.unproject(HIP['grip'][0], HIP['grip'][1], HIP['depth'], S), d, fpguns._turned(down, d, HIP['cant'])


def eye_of(A, p):
    """The figure's eye in pose `p`: between the eyes, a little before the head's middle."""
    hc = armour.head(armour.Fit(A.skins[0], armour.STYLE[SET]))[0]
    return p.world()['head'] @ Vector((hc + np.array([0.0, -0.06, -0.01]) - np.array(rest('head'))).tolist())


def _own(grip, bore, belly):
    """The gun's own frame (x belly, y gun-left, z bore, the grip its origin) in the eye's: x right, y ahead, z up."""
    own = np.eye(4)
    own[:3, 0], own[:3, 1], own[:3, 2], own[:3, 3] = belly, np.cross(bore, belly), bore, grip
    return Matrix(own.tolist())


def holds():
    """The carbine's two places before the eye, each as the matrix from the gun's own frame to the eye's: `hip`, as
    HIP holds it, and `sight`, the reticle on the screen's middle SIGHT out."""
    reticle = G._frame(np.array((0.0, 0.068, 0.176)))   # the reticle's place in the gun's own frame
    sight = _own(np.array([0.0, SIGHT, 0.0]) - np.array([0.0, reticle[2], -reticle[0]]), np.array([0.0, 1.0, 0.0]),
                 np.array([0.0, 0.0, -1.0]))
    return {'hip': _own(*_hip_hold()), 'sight': sight}


def shots(A, mat, out, size, samples, figure, want):
    """`vm_hip` and `vm_ads`, each as `want` asks, into `out`; `figure` names the figure's objects, hidden here."""
    p, gear = layers.pose('gunshot', 1, 0, layers.PER)
    A.place(p, gear)
    eye = eye_of(A, p)
    aim = gear['axe'].to_3x3() @ Vector(G._frame(np.array((0.0, 1.0, 0.0))).tolist())
    ahead = Vector((aim.x, aim.y, 0.0)).normalized()
    up = Vector((0.0, 0.0, 1.0))
    right = ahead.cross(up).normalized()
    to_world = Matrix(((right.x, ahead.x, up.x, eye.x), (right.y, ahead.y, up.y, eye.y),
                       (right.z, ahead.z, up.z, eye.z), (0.0, 0.0, 0.0, 1.0)))
    for ob in bpy.data.objects:
        if ob.name in figure or ob.name.startswith('fp_'):
            ob.hide_render = True
    lights = _lights(eye, ahead, right, up)
    arms = hands.viewmodel(SET)

    def shot(name, own):
        M = to_world @ own
        for ob in A.axe:
            ob.matrix_world = M
        obs = hands.objects((('vm_R', arms[0]), ('vm_L', arms[1])), M, hands.materials_of(mat))
        camera(eye, eye + ahead * 10.0, lens=22.5, clip=0.01)   # No Shores' screen: focal 200 across 320
        shoot(os.path.join(out, f'{name}.png'), size, samples)
        for ob in obs:
            bpy.data.objects.remove(ob, do_unlink=True)
    if want('vm_hip'):
        shot('vm_hip', holds()['hip'])
    if want('vm_ads'):
        shot('vm_ads', holds()['sight'])
    for ob in lights:
        bpy.data.objects.remove(ob, do_unlink=True)
