"""The Vanguard set: the forge's fitted plate (armour.py) kept smooth and plain, its seams lit, a sealed helmet of
its own, in one of three colour schemes."""
import math

import bpy
import numpy as np

import armour
import armourkit as ak
import metals

SET = 'Vanguard'
lin = metals._linear

# sRGB colours by scheme: the shell, its darker panels, the trim, the suit, the rifle's polymer, the light, the visor
SCHEMES = {
    'slate': {'PLATE': (112, 118, 108), 'SHADE': (70, 74, 70), 'TRIM': (40, 42, 44), 'UNDER': (30, 31, 30),
              'POLYMER': (36, 37, 38), 'GLOW': (255, 150, 50), 'VISOR': (14, 15, 16)},
    'navy': {'PLATE': (52, 62, 84), 'SHADE': (36, 42, 56), 'TRIM': (34, 36, 42), 'UNDER': (24, 26, 30),
             'POLYMER': (30, 32, 36), 'GLOW': (70, 215, 240), 'VISOR': (12, 14, 18)},
    'desert': {'PLATE': (168, 150, 118), 'SHADE': (120, 60, 44), 'TRIM': (52, 48, 44), 'UNDER': (44, 40, 36),
               'POLYMER': (40, 38, 36), 'GLOW': (235, 240, 255), 'VISOR': (16, 14, 12)},
}
COLOUR = {}   # the scheme in use (`use`)
_forge_helm = armour.helm


def use(scheme):
    """Wear `scheme`'s colours, and register the set with armour.py: its style, its finish and its helmet."""
    COLOUR.clear()
    COLOUR.update(SCHEMES[scheme])
    armour.STYLE[SET] = {**armour.FULL, 'set': SET, 'under': ('cloth', COLOUR['UNDER']), 'keel': 0.0, 'gap': 0.013,
                         'thick': 0.009, 'lames': 0, 'edge': 0.0, 'plain': True, 'muscle': 0.0, 'gorget': True,
                         'collar': True, 'toe': 'square', 'seam': (COLOUR['GLOW'], 3.0), 'buckle': 'disc',
                         'helm': 'scifi', 'paul': {'make': 'round', 'size': 1.05, 'lames': 1, 'smooth': True,
                                                   'stretch': (1.1, 1.0, 0.6)}}
    armour.FINISH[SET] = (0.6, 0.32, 0.4, 0.55, 0.4)
    armour.helm = scifi_helm


def scifi_helm(parts, fit, mat):
    """A sealed helmet: a smooth shell over the head, a wraparound dark visor with a lit line under it, a gunmetal
    jaw with vents, a pod over each ear and a rangefinder on the left."""
    if fit.material != SET:
        return _forge_helm(parts, fit, mat)
    m = ak.Mesh()
    hc, (rx, ry, rz) = armour.head(fit)
    hc = hc + np.array([0.0, 0.004, 0.006])
    R = np.array([rx * 1.09, ry * 1.08, rz * 1.02])
    front = -math.pi / 2
    vis = 1.05   # half the visor's sweep round the face, radians
    th = 0.006
    # crown, and the back and sides round under the visor's line
    ak.cap_band(m, hc, R, (0.42, 1.5708), (0.0, ak.TAU), th, armour.S_PLATE, rows=4, cols=12)
    ak.cap_band(m, hc, R, (-0.70, 0.42), (front + vis, front + ak.TAU - vis), th, armour.S_PLATE, rows=3, cols=8)
    # the visor: a dark glass band a little proud of the shell
    ak.cap_band(m, hc, R * 1.02, (-0.10, 0.42), (front - vis, front + vis), th * 0.8, armour.S_DARK, rows=2, cols=4)
    # a brow over the visor, proud of the shell
    ak.cap_band(m, hc, R * 1.045, (0.40, 0.52), (front - vis * 1.05, front + vis * 1.05), th, armour.S_TRIM, rows=1,
                cols=4)
    # the jaw: gunmetal, drawn in a little toward the chin
    ak.cap_band(m, hc, R * np.array([0.97, 1.03, 1.0]), (-0.75, -0.10), (front - vis, front + vis), th,
                armour.S_TRIM, rows=2, cols=4)
    # a lit line under the visor
    t = np.linspace(front - vis * 0.92, front + vis * 0.92, 24)
    a = -0.13
    pts = np.stack([hc[0] + R[0] * 1.05 * np.cos(a) * np.cos(t), hc[1] + R[1] * 1.05 * np.cos(a) * np.sin(t),
                    np.full(len(t), hc[2] + R[2] * 1.05 * np.sin(a))], 1)
    ak.tube(m, pts, 0.0028, armour.S_GLOW, n=6)
    # vents on the jaw's front
    for k, dx in enumerate((-0.022, 0.0, 0.022)):
        c = hc + np.array([dx, -R[1] * 1.03 * math.cos(-0.45), R[2] * math.sin(-0.45)])
        ak.box(m, c, (0.012, 0.004, 0.022), (0.0, -1.0, -0.3), (0.0, 0.0, 1.0), armour.S_DARK)
    # ear pods
    for x in (1.0, -1.0):
        c = hc + np.array([R[0] * 1.0 * x, 0.004, -0.005])
        ak.dome(m, c, 0.032, (x, 0.0, 0.0), armour.S_TRIM, height=0.014, n=12)
    # a rangefinder over the left eye
    base = hc + np.array([R[0] * 0.98, -0.01, 0.02])
    ak.tube(m, [base, base + np.array([0.012, -0.05, 0.0]), base + np.array([0.012, -0.075, -0.012])], 0.006,
            armour.S_TRIM, n=8)
    ak.dome(m, base + np.array([0.012, -0.075, -0.012]), 0.006, (0.0, -1.0, 0.0), armour.S_GLOW, n=8)
    armour._hang_all(parts, mat, [('armour_helm', m, 'head')])


def groin(A, mat):
    """A plate over the groin, where the forge's tassets leave the suit showing, and a lit band on the belt."""
    body = A.skins[0]
    p = np.asarray(body.rest)
    sel = (np.abs(p[:, 0]) < 0.04) & (p[:, 2] > 0.86) & (p[:, 2] < 1.0)
    y = p[sel][:, 1].min()
    m = ak.Mesh()
    ak.cap_band(m, (0.0, y + 0.07, 0.93), (0.085, 0.085, 0.08), (-0.9, 0.5), (-math.pi / 2 - 0.7, -math.pi / 2 + 0.7),
                0.007, armour.S_TRIM, rows=3, cols=4)
    armour._hang_all(A.parts, mat, [('armour_groin', m, 'pelvis')])


def recolour():
    """The two-tone shell, a gunmetal trim, the dark suit and straps, the visor glass and the lit seams."""
    def set_base(name, rgb, metal=None, rough=None):
        m = bpy.data.materials.get(name)
        if m is None or not m.node_tree:
            return
        for n in m.node_tree.nodes:
            if n.type == 'BSDF_PRINCIPLED':
                for link in list(n.inputs['Base Color'].links):
                    m.node_tree.links.remove(link)
                n.inputs['Base Color'].default_value = (*lin(rgb), 1.0)
                if metal is not None:
                    n.inputs['Metallic'].default_value = metal
                if rough is not None:
                    n.inputs['Roughness'].default_value = rough
    set_base(f'metal.{SET}.plate', COLOUR['PLATE'], 0.1, 0.38)
    set_base(f'metal.{SET}.shade', COLOUR['SHADE'], 0.2, 0.4)
    set_base(f'metal.{SET}.trim', COLOUR['TRIM'], 0.5, 0.35)
    for name in (f'leather.{SET}', f'leather.{SET}.strap', f'leather.{SET}.sash', f'leather.{SET}.under'):
        set_base(name, COLOUR['UNDER'] if name.endswith('under') else COLOUR['TRIM'])
    set_base(f'leather.{SET}.dark', COLOUR['VISOR'], 0.6, 0.08)
    set_base('skin', COLOUR['UNDER'], 0.0, 0.8)
    seam = bpy.data.materials.get(f'seam.{SET}')
    if seam:
        b = seam.node_tree.nodes['Principled BSDF']
        b.inputs['Base Color'].default_value = (*lin(COLOUR['GLOW']), 1.0)
        b.inputs['Emission Color'].default_value = (*lin(COLOUR['GLOW']), 1.0)

