"""The carbine, built from the forge's gun parts (guns3p.py) in the gun's own frame: the grip at the origin, the
Thunderlock's raked grip and bore height, so the forge's gun poses hold it as they hold the Thunderlock."""
import numpy as np

import guns3p as G
import materials
from scene import glow_mat
from vanguard import COLOUR, lin


def clear_glass():
    """The sight's pane: see-through, the world plain behind the reticle, with a faint tint and a glint. Alpha
    rather than transmission, so the game draws it see-through too (glTF's blended alpha)."""
    m = materials.plain('rifle.glass', lin((40, 60, 70)), metal=0.0, rough=0.05, spec=0.9)
    m.node_tree.nodes['Principled BSDF'].inputs['Alpha'].default_value = 0.12
    return m


def rifle_mats():
    return {'body': materials.plain('rifle.body', lin(COLOUR['POLYMER']), metal=0.0, rough=0.55, spec=0.4),
            'metal': materials.plain('rifle.metal', lin(COLOUR['TRIM']), metal=0.85, rough=0.3, spec=0.5),
            'panel': materials.plain('rifle.panel', lin(COLOUR['PLATE']), metal=0.1, rough=0.38, spec=0.5),
            'dark': materials.plain('rifle.dark', lin((10, 11, 13)), rough=0.8, spec=0.1),
            'glass': clear_glass(),
            'glow': glow_mat('rifle.glow', COLOUR['GLOW'], 8.0),
            'screen': glow_mat('rifle.screen', COLOUR['GLOW'], 0.5),
            'reticle': glow_mat('rifle.reticle', (255, 70, 40), 20.0)}


def build_rifle(name='rifle'):
    """A carbine in the gun's own frame (guns3p.py): grip at the origin, bore 0.088 over it, muzzle at 0.78 ahead,
    butt at 0.33 behind, the forestock where the Thunderlock's left hand holds it."""
    M = rifle_mats()
    bz = G.BORE['thunderlock']
    S = G._slab
    obs = [
        # stock: a top bar, a lower bar, the butt pad, open between them
        S(f'{name}.stock_top', [(-0.32, 0.078), (-0.06, 0.098), (-0.06, 0.122), (-0.30, 0.104)], -0.016, 0.016,
          M['body'], bevel=0.003),
        S(f'{name}.stock_low', [(-0.31, -0.050), (-0.10, 0.012), (-0.07, 0.050), (-0.10, 0.052), (-0.29, -0.020)],
          -0.014, 0.014, M['body'], bevel=0.003),
        S(f'{name}.butt', [(-0.345, -0.065), (-0.31, -0.062), (-0.30, 0.118), (-0.335, 0.122)], -0.020, 0.020,
          M['metal'], bevel=0.003),
        S(f'{name}.cheek', [(-0.27, 0.104), (-0.12, 0.112), (-0.12, 0.128), (-0.26, 0.122)], -0.019, 0.019,
          M['panel'], bevel=0.002),
        # receiver: chamfered at the top, panels on its flanks
        S(f'{name}.receiver', [(-0.08, 0.040), (0.23, 0.040), (0.23, 0.116), (0.205, 0.130), (-0.055, 0.130),
                               (-0.08, 0.112)], -0.024, 0.024, M['body'], bevel=0.003),
        S(f'{name}.panel_r', [(-0.03, 0.060), (0.18, 0.060), (0.18, 0.105), (-0.03, 0.105)], -0.0262, -0.0238,
          M['panel'], bevel=0.0008),
        S(f'{name}.panel_l', [(-0.03, 0.060), (0.18, 0.060), (0.18, 0.105), (-0.03, 0.105)], 0.0238, 0.0262,
          M['panel'], bevel=0.0008),
        S(f'{name}.cell_l', [(0.02, 0.074), (0.14, 0.074), (0.14, 0.086), (0.02, 0.086)], 0.0258, 0.0272, M['glow']),
        # the ammo counter on the receiver's back, where the eye sees it
        S(f'{name}.screen_bezel', [(-0.068, 0.112), (-0.040, 0.112), (-0.040, 0.134), (-0.068, 0.134)], 0.004,
          0.022, M['metal'], bevel=0.001),
        S(f'{name}.screen', [(-0.069, 0.118), (-0.044, 0.118), (-0.044, 0.129), (-0.069, 0.129)], 0.008, 0.018,
          M['screen']),
        # rail along the top, its teeth
        S(f'{name}.rail', [(-0.05, 0.130), (0.42, 0.130), (0.42, 0.138), (-0.05, 0.138)], -0.010, 0.010, M['metal'],
          bevel=0.001),
        *[S(f'{name}.tooth{k}', [(y, 0.138), (y + 0.006, 0.138), (y + 0.006, 0.142), (y, 0.142)], -0.010, 0.010,
            M['metal'], bevel=0.0005) for k, y in enumerate(np.arange(0.11, 0.41, 0.014))],
        # holographic sight: a base, an open frame, a glass pane, a lit reticle
        S(f'{name}.sight_base', [(0.00, 0.138), (0.10, 0.138), (0.10, 0.152), (0.00, 0.152)], -0.017, 0.017,
          M['body'], bevel=0.002),
        S(f'{name}.hood_r', [(0.012, 0.152), (0.092, 0.152), (0.086, 0.200), (0.020, 0.200)], -0.019, -0.014,
          M['body'], bevel=0.0015),
        S(f'{name}.hood_l', [(0.012, 0.152), (0.092, 0.152), (0.086, 0.200), (0.020, 0.200)], 0.014, 0.019,
          M['body'], bevel=0.0015),
        S(f'{name}.hood_top', [(0.020, 0.196), (0.086, 0.196), (0.086, 0.203), (0.020, 0.203)], -0.019, 0.019,
          M['body'], bevel=0.0015),
        S(f'{name}.glass', [(0.070, 0.153), (0.073, 0.153), (0.073, 0.196), (0.070, 0.196)], -0.014, 0.014,
          M['glass']),
        G._disc(f'{name}.reticle', (0.068, 0.176), 0.0016, -0.0016, 0.0016, M['reticle'], n=12),
        # shroud over the barrel, vented, its flanks panelled and lit
        S(f'{name}.shroud', [(0.23, 0.040), (0.54, 0.050), (0.56, 0.064), (0.56, 0.112), (0.54, 0.126),
                             (0.23, 0.128)], -0.021, 0.021, M['body'], bevel=0.003),
        *[S(f'{name}.vent{s}{k}', [(y, 0.090), (y + 0.022, 0.090), (y + 0.022, 0.100), (y, 0.100)],
            x0, x1, M['dark'], bevel=0.0004)
          for k, y in enumerate((0.27, 0.31, 0.35, 0.39, 0.43, 0.47)) for s, (x0, x1) in
          (('r', (-0.0222, -0.0200)), ('l', (0.0200, 0.0222)))],
        S(f'{name}.strip_r', [(0.25, 0.066), (0.52, 0.068), (0.52, 0.071), (0.25, 0.069)], -0.0224, -0.0205,
          M['glow']),
        S(f'{name}.strip_l', [(0.25, 0.066), (0.52, 0.068), (0.52, 0.071), (0.25, 0.069)], 0.0205, 0.0224,
          M['glow']),
        # barrel and a muzzle brake, its ports dark
        G._along_y(f'{name}.barrel', [(0.010, 0.55), (0.010, 0.70)], M['metal'], at=(0.0, bz)),
        G._along_y(f'{name}.brake', [(0.0150, 0.700), (0.0165, 0.706), (0.0165, 0.775), (0.0140, 0.781)],
                   M['metal'], 'octagon', (0.0, bz), sides=8),
        *[G._along_y(f'{name}.port{k}', [(0.0168, y), (0.0168, y + 0.008)], M['dark'], 'octagon', (0.0, bz),
                     sides=8) for k, y in enumerate((0.716, 0.734, 0.752))],
        G._along_y(f'{name}.bore', [(0.0060, 0.7815), (0.0060, 0.7825)], M['dark'], at=(0.0, bz)),
        # the energy magazine ahead of the grip, its window lit
        S(f'{name}.mag', [(0.040, 0.042), (0.100, 0.042), (0.118, -0.110), (0.066, -0.118)], -0.017, 0.017,
          M['body'], bevel=0.002),
        S(f'{name}.mag_win_r', [(0.064, 0.020), (0.086, 0.020), (0.098, -0.085), (0.078, -0.088)], -0.0182, -0.0168,
          M['glow']),
        S(f'{name}.mag_win_l', [(0.064, 0.020), (0.086, 0.020), (0.098, -0.085), (0.078, -0.088)], 0.0168, 0.0182,
          M['glow']),
        # trigger guard and trigger
        S(f'{name}.guard', [(-0.012, 0.022), (0.036, 0.022), (0.036, 0.042), (0.030, 0.042), (0.030, 0.028),
                            (-0.012, 0.028)], -0.006, 0.006, M['body'], bevel=0.001),
        S(f'{name}.trigger', [(0.012, 0.040), (0.018, 0.040), (0.016, 0.028), (0.011, 0.030)], -0.003, 0.003,
          M['metal'], bevel=0.0005),
        # the grip, the Thunderlock's own raked grip in polymer
        G._along_grip(f'{name}.grip', 'thunderlock', [
            (0.060, 0.0170, 0.0170, 0.0150), (0.030, 0.0185, 0.0185, 0.0158), (-0.010, 0.0192, 0.0190, 0.0162),
            (-0.045, 0.0195, 0.0192, 0.0164), (-0.062, 0.0200, 0.0196, 0.0168)], M['body']),
    ]
    return obs

