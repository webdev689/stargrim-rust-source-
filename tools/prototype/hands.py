"""No Shores' first-person armoured arms (fparm.py, fparmour.py's gauntlet in the set's style), laid on the carbine
as fpguns.py lays them on the Thunderlock: the right fist closed on the grip (fptorch.arm), the left hand open under
the handguard (fpguns.CRADLE). True size (the first-person forge grows its hands for its screen), cut short of the
elbow, each forearm turned to run down the figure's own, whose wrist is then put on the gauntlet's.

Everything here is in the gun's own frame (guns3p.py: the grip at the origin, +Z ahead along the bore, +X its belly,
+Y its left), the frame the rifle's object carries, so a mesh made here takes the rifle's matrix."""
import math

import bpy
import numpy as np
from mathutils import Vector

import fparm
import fparmour
import fpbow
import fphand
import fpguns
import fptorch
import poses
import rig

KIND = 'thunderlock'   # the carbine keeps the Thunderlock's raked grip (guns3p.RAKE)
SIZE = {'hand': 1.0, 'fist': 1.0, 'arm_r': 1.15, 'cuff': 1.0}
CUT = fpbow.GUARD - 0.02   # the forearm kept from here to the wrist (rest space, up from the elbow): the vambrace
OUTFIT = ('leather_sleeve', 'glove_under')   # the suit's sleeve, a glove under the plates
# the support hand under the handguard: its palm this far under the guard's underside and to the gun's left, its
# fingers this many degrees from ahead toward the gun's right, as far out as the arm reaches
PALM_DROP, PALM_SIDE = 0.014, 0.032
FINGERS_TURN = (48.0, 40.0, 56.0, 32.0, 64.0)
PALM_Y = (0.43, 0.41, 0.39, 0.37, 0.35, 0.33, 0.31)

S = {}
STATE = {}   # this frame's hold: the left palm and fingers, the right forearm's way


def setup(set_):
    """Dress the arms in `set_`'s gauntlets over the suit's sleeve, at true size."""
    fparmour.OUTFITS[set_] = OUTFIT
    S.clear()
    S.update({**fpguns.SHAPES[KIND], **SIZE, 'armour': set_})


def _unit(v):
    v = np.asarray(v, dtype=np.float64)
    return v / max(np.linalg.norm(v), 1e-12)


def _remap(m):
    m = np.asarray(m).copy()
    past = m >= len(fpbow.MATS)
    m[past] = m[past] - len(fpbow.MATS) + len(fparm.mats()) + len(fpguns.OWN)
    return m


def _show(v_rest, R, q, m, cut=None):
    """Only what shows of an arm: the first-person forge draws the sleeve, then the glove, then the plate, each over
    the last, so the sleeve under the vambrace and the glove's cuff under the plate's would show through it here,
    where depth decides. `cut`: the arm kept from there up the forearm (rest space), its sleeve dropped whole, the
    figure's own forearm inside the vambrace. Vertices past the rest arm's (its upper arm) are kept."""
    n, extra = len(v_rest), int(q.max()) + 1 - len(v_rest)
    pad = np.zeros(max(extra, 0), dtype=bool)
    hand = np.r_[R['piece'] >= 0, pad]
    z = np.r_[v_rest[:, 2], np.full(len(pad), -1.0)]
    upper = np.r_[np.zeros(n, dtype=bool), ~pad]
    m = np.asarray(m)
    t = ~((m == 1) & ~hand[q].all(axis=1))   # the glove's cuff, under the plate's
    if cut is None:
        t &= ~((m == 0) & (z >= fpbow.GUARD + 0.01)[q].all(axis=1))   # the sleeve under the vambrace
    else:
        t &= (hand | (z >= cut) | upper)[q].all(axis=1) & (m != 0)
    return q[t], m[t]


_CACHE = {}


def _fist():
    """The left fist closed on the grip's girth (fptorch.arm without its upper arm), and its elbow and wrist marks."""
    if 'fist' not in _CACHE:
        G = fptorch.grip_shape(S, S['grip_r'])
        rest = fpbow._rest_arm(G, 'L')[0]
        n = len(rest)
        v, q, m = fptorch.arm(S, {'l_tilt': S['grip_tilt']}, S['grip_r'], fpguns.OWN)
        keep = (q < n).all(axis=1)
        v, q, m = v[:n], q[keep], np.asarray(m)[keep]
        k = fpbow.hand_k(G, 'L')
        R = fparm._RIGS[(k, G.get('cuff') or k, n)]
        el, wr = fptorch._marks_of(G, rest)
        _CACHE['fist'] = (v, *_show(rest, R, q, m, CUT), el, wr)
    return _CACHE['fist']


def _open():
    """The left hand open (fpguns.CRADLE), its palm's middle at the origin, and the palm's frame as the pose leaves
    it (fpguns._cradle)."""
    if 'open' not in _CACHE:
        G = fptorch.grip_shape(S, S['fore_r'])
        v, q, m = fpbow._rest_arm(G, 'L')
        k = fpbow.hand_k(G, 'L')
        R = fparm._RIGS[(k, G.get('cuff') or k, len(v))]
        vp = fphand.pose(v, R, {**{j[0]: j[4] for j in fphand.JOINTS}, **fpguns.CRADLE})
        palm = R['piece'] == 0
        turned = fpguns._kabsch(v[palm], vp[palm]) @ fpguns.PALM_REST
        el, wr = fptorch._marks_of(G, v)
        q, m = _show(v, R, q, _remap(m), CUT)
        _CACHE['open'] = (vp - vp[palm].mean(axis=0), q, m, turned, el, wr)
    return _CACHE['open']


def right(side):
    """The right fist on the grip, its forearm leaving toward `side` (square to the grip): vertices, triangles,
    materials, its wrist and its elbow."""
    v, q, m, el, wr = _fist()
    fore = _unit(v[el].mean(axis=0) - v[wr].mean(axis=0))
    g = fpguns._grip_axis(KIND)
    out, q2, m2 = fpguns._laid((v, q, m, fore), g * S['grip_at'], g, side, 0.0, mirror=True)
    return out, q2, m2, out[wr].mean(axis=0), out[el].mean(axis=0)


def left(at, turn):
    """The left hand open under the guard, its palm's middle at `at`, its fingers `turn` degrees from ahead toward
    the gun's right: vertices, triangles, materials, its wrist and its elbow."""
    vp, q, m, turned, el, wr = _open()
    up = np.array([-1.0, 0.0, 0.0])   # the palm faces the gun's top
    t = math.radians(turn)
    f = np.array([0.0, -math.sin(t), math.cos(t)])
    Q = np.stack([np.cross(up, f), up, f], axis=1) @ turned.T
    out = vp @ Q.T + np.asarray(at, dtype=np.float64)
    return out, q, m, out[wr].mean(axis=0), out[el].mean(axis=0)


def _underside(y):
    """The handguard's underside, `y` metres ahead of the grip: its height over the grip (carbine.py's shroud)."""
    return 0.040 + max(0.0, min(1.0, (y - 0.23) / 0.31)) * 0.010


def _palm(y):
    return np.array([-_underside(y) + PALM_DROP, PALM_SIDE, y])


def _own(M, w):
    return np.array(M.inverted() @ Vector(w))


def _world(M, o):
    return M @ Vector(np.asarray(o, dtype=np.float64).tolist())


def hold(p, M, pole_r, pole_l):
    """Both arms of pose `p` on the rifle at matrix `M`: the gauntlets laid, the figure's wrists put on theirs."""
    W = p.world()
    reach = rig.reach('L')
    sh_l = W['uarm_L'].translation
    elbow_l = _own(M, W['farm_L'].translation)
    choice = None
    for y in PALM_Y:   # as far out along the guard as the arm reaches, the fingers turned to meet the forearm
        best = None
        for turn in FINGERS_TURN:
            _, _, _, wr, el = left(_palm(y), turn)
            way = _unit(el - wr)
            meet = _unit(elbow_l - wr)
            score = float(way @ meet)
            if best is None or score > best[0]:
                best = (score, turn, wr)
        if (_world(M, best[2]) - sh_l).length <= reach:
            choice = (y, best[1])
            break
    if choice is None:
        choice = (PALM_Y[-1], FINGERS_TURN[0])
    STATE['L'] = (_palm(choice[0]), choice[1])
    for _ in range(3):   # the right forearm turned about the grip toward the figure's elbow, the wrist put on it
        W = p.world()
        g = fpguns._grip_axis(KIND)
        e = _own(M, W['farm_R'].translation)
        side = e - g * (g @ e)
        STATE['R'] = _unit(side)
        _, _, _, wr, el = right(STATE['R'])
        _meet(p, 'R', _world(M, wr), _world(M, el), pole_r)
    _, _, _, wr, el = left(*STATE['L'])
    _meet(p, 'L', _world(M, wr), _world(M, el), pole_l)


def _meet(p, side, wrist, elbow, pole):
    """The figure's arm `side` with its wrist on `wrist`, bent toward where the gauntlet's forearm points."""
    sh = p.world()[f'uarm_{side}'].translation
    line = (wrist - sh).normalized()
    to = elbow - sh
    bend = to - line * to.dot(line)
    if bend.length < 1e-4:
        bend = poses.root_matrix(p).to_3x3() @ Vector(pole)
    rig.solve_arm(p, side, wrist, bend.normalized())


MESHES = []


def materials_of(mat):
    """The Blender material for each of the arms' own (fptorch.mats), from the set's (armour.palette): the suit's
    sleeve, its glove, the plate and its seams; `*` any other."""
    return {'legging': bpy.data.materials[f"leather.{S['armour']}.under"], 'mail': mat['leather'],
            'plate': mat['plate'], 'glow': mat['glow'], 'dark': mat['dark'], 'shade': mat['shade'],
            'strap': mat['strap'], '*': mat['trim']}


def build(M, materials):
    """This frame's two arms as objects in the rifle's frame; `materials` as materials_of gives them. The forge's
    own hands and gauntlets are hidden, since these arms take their place."""
    for ob in bpy.data.objects:
        if ob.name.startswith(('hand_', 'armour_gauntlets.')):
            ob.hide_render = True
    for ob in MESHES:
        bpy.data.objects.remove(ob, do_unlink=True)
    MESHES.clear()
    MESHES.extend(objects((('fp_R', right(STATE['R'])[:3]), ('fp_L', left(*STATE['L'])[:3])), M, materials))
    return MESHES


def viewmodel(set_):
    """The two arms as No Shores' first person holds the Thunderlock (fpguns.scene), at its sizes, on the carbine:
    the right fist on the grip, its forearm straight back under the gun; the left hand open under the handguard;
    the upper arms leading off past the screen. In the gun's own frame: (vertices, triangles, materials) each."""
    Sv = {**fpguns.SHAPES[KIND], 'armour': set_}
    g = fpguns._grip_axis(KIND)
    v, q, m, fore = fpguns._arm(Sv, Sv['grip_r'], Sv['grip_tilt'])
    G = fptorch.grip_shape(Sv, Sv['grip_r'])
    rest = fpbow._rest_arm(G, 'L')[0]
    k = fpbow.hand_k(G, 'L')
    q, m = _show(rest, fparm._RIGS[(k, G.get('cuff') or k, len(rest))], q, m)
    right_arm = fpguns._laid((v, q, m, fore), g * Sv['grip_at'], g, -fpguns._grip_front(KIND), Sv['grip_turn'],
                             mirror=True)
    y = 0.43   # where the Thunderlock's support hand holds (guns3p.FORESTOCK)
    t = math.radians(Sv['fore_turn'])
    lv, lq, lm = fpguns._cradle(Sv, (-_underside(y) + Sv['fore_palm'], PALM_SIDE, y), (0.0, -math.cos(t), math.sin(t)),
                                fpguns.OWN)
    G = fptorch.grip_shape(Sv, Sv['fore_r'])
    rest = fpbow._rest_arm(G, 'L')[0]
    k = fpbow.hand_k(G, 'L')
    lq, lm = _show(rest, fparm._RIGS[(k, G.get('cuff') or k, len(rest))], lq, lm)
    return right_arm, (lv, lq, lm)


def objects(name_arms, M, materials):
    """Objects of (name, (vertices, triangles, materials)) at matrix `M`."""
    names = fptorch.mats(S['armour'], fpguns.OWN)
    out = []
    for name, (v, q, m) in name_arms:
        me = bpy.data.meshes.new(name)
        me.from_pydata(np.asarray(v).tolist(), [], np.asarray(q).tolist())
        used = sorted(set(int(i) for i in m))
        for i in used:
            me.materials.append(materials[names[i]] if names[i] in materials else materials['*'])
        slot = {i: k for k, i in enumerate(used)}
        me.polygons.foreach_set('material_index', [slot[int(i)] for i in m])
        me.polygons.foreach_set('use_smooth', [True] * len(q))
        rest = me.attributes.new('rest', 'FLOAT_VECTOR', 'POINT')   # the materials' patterns read it (materials.py)
        rest.data.foreach_set('vector', np.asarray(v, dtype=np.float32).ravel())
        me.update()
        ob = bpy.data.objects.new(name, me)
        bpy.context.scene.collection.objects.link(ob)
        ob.matrix_world = M
        out.append(ob)
    return out


def lowready(frame, view, yaw):
    """The idle: low ready, the butt in the shoulder, the muzzle down ahead and a little in (gunplay's stance)."""
    import gunplay
    import guns3p
    p = gunplay._stance(gunplay.READY, yaw)
    aim, top = gunplay._raised((0.16, -1.0, 0.0), (0.0, 0.0, 1.0), -35.0)
    butt = gunplay._in_chest(p, 'uarm_R', gunplay.POCKET)
    bx, _, bz = guns3p.BUTT
    at = butt + aim * -bz + top * bx
    M = gunplay.gun_at(p, 'R', tuple(at), tuple(aim), tuple(top), gunplay.POLE_R)
    hold(p, M, gunplay.POLE_R, gunplay.POLE_L)
    return p, {'axe': M, 'fist': dict(gunplay.FISTS)}


def install():
    """The forge's gun poses hold the carbine with these arms, and know the low-ready idle."""
    import gunplay
    import layers
    gunplay._hold_forestock = lambda p, M: hold(p, M, gunplay.POLE_R, gunplay.POLE_L)
    poses.ANIMS['lowready'] = lowready
    layers.PER['lowready'] = layers.PER['gunready']
