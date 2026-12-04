---
type: system
status: prototype
code:
  - tools/forge/armour.py#dress
  - tools/forge/gunplay.py#gun_at
  - tools/prototype/render.py#main
  - tools/prototype/render.py#dress
  - tools/prototype/vanguard.py#use
  - tools/prototype/carbine.py#build_rifle
  - tools/prototype/hands.py#viewmodel
  - tools/prototype/hands.py#hold
  - tools/prototype/export.py#figure
  - tools/prototype/export.py#viewmodel
  - tools/prototype/first_person.py#holds
  - tools/prototype/requirements.txt
---
# Forge

Makes the game's look in Python run in Blender ([[The Forge Comes to This Repo, Stays Python and Makes 3D Models]]).
Today it makes the prototype: the Vanguard armour set and the carbine, held with No Shores' own first-person hands
([[The Hands Are No Shores' Own First-Person Hands]]), as pictures to judge the look and as models for the [[Game]].

## How it works

- `tools/forge/` is No Shores' forge as No Shores ships it, kept as shipped ([[Checks]]): the modules the prototype
  loads and their data under `specs/` and `keys/`.
- `tools/prototype/` is Stargrim's own code on top of it, run in Blender's Python (bpy as a module,
  `requirements.txt`):
  - `vanguard.py` registers the set with the forge's armour, in one of three colour schemes: navy, slate or desert.
  - `carbine.py` builds the rifle over the forge's Thunderlock grip, its sight's pane clear glass
    ([[The Sight Is See-Through]]); `scene.py` the lights, ground and camera.
  - `hands.py` builds No Shores' first-person arms and gauntlets on the carbine, hides the forge's own hands, and
    adds the low-ready idle to the forge's poses.
  - `first_person.py` shoots the view the player sees: the arms and carbine at the hip and down the sight.
  - `render.py` dresses the forge's male body in the set, swaps its weapon for the carbine and shoots each view;
    `sheet.py` lays the shots out as one contact sheet.
  - `export.py` writes the models the game loads, as glTF binaries in `generated/models/` (outside git), one Blender
    for each colour scheme:
    - `vanguard-<scheme>.glb`: the dressed figure at low ready, feet on the origin, facing glTF's +z.
    - `viewmodel-<scheme>.glb`: first person's arms and carbine at the hip, in the eye's frame (ahead -z, up +y),
      and the empty `sight`, whose transform takes them from the hip to down the sight (`first_person.holds`).

    glTF keeps a material's colours but not the forge's patterns, so a patterned material keeps its base colour; and
    Bevy reads emission in nits, so the export scales Blender's emission strength to match (about 1000 nits each).
    It prints the figure's eye height, which the game's first person stands at.

```
python tools/prototype/export.py [--out generated/models] [--schemes navy,slate,desert]
python tools/prototype/render.py --out shots/ --scheme navy [--samples 48] [--scale 1.0] [--only tp_front,vm_hip]
python tools/prototype/sheet.py shots/ navy.jpg "Stargrim prototype (navy)"
```

## Limits

- The models are meshes only, posed as they stand: no skeleton or animation yet.
- The patterns (the mail's weave, the skin's shading) are lost in the models, each material one colour.
- The forge's makers load one another at start, so the prototype loads about 70 modules, horses, lutes and flails
  among them.
- The chest plate follows the body's muscles and the suit shows through it in places; the pauldrons are open
  underneath.
