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
  - tools/prototype/requirements.txt
---
# Forge

Makes the game's look in Python run in Blender ([[The Forge Comes to This Repo, Stays Python and Makes 3D Models]]).
Today it renders the prototype: the Vanguard armour set and the carbine, held with No Shores' own first-person hands
([[The Hands Are No Shores' Own First-Person Hands]]).

## How it works

- `tools/forge/` is No Shores' forge as No Shores ships it, kept as shipped ([[Checks]]): the modules the prototype
  loads and their data under `specs/` and `keys/`.
- `tools/prototype/` is Stargrim's own code on top of it, run in Blender's Python (bpy as a module,
  `requirements.txt`):
  - `vanguard.py` registers the set with the forge's armour, in one of three colour schemes: navy, slate or desert.
  - `carbine.py` builds the rifle over the forge's Thunderlock grip; `scene.py` the lights, ground and camera.
  - `hands.py` builds No Shores' first-person arms and gauntlets on the carbine, hides the forge's own hands, and
    adds the low-ready idle to the forge's poses.
  - `first_person.py` shoots the view the player sees: the arms and carbine at the hip and down the sight.
  - `render.py` dresses the forge's male body in the set, swaps its weapon for the carbine and shoots each view;
    `sheet.py` lays the shots out as one contact sheet.

```
python tools/prototype/render.py --out shots/ --scheme navy [--samples 48] [--scale 1.0] [--only tp_front,vm_hip]
python tools/prototype/sheet.py shots/ navy.jpg "Stargrim prototype (navy)"
```

## Limits

- It renders pictures only; models for the game (glTF) are not made yet.
- The forge's makers load one another at start, so the prototype loads about 70 modules, horses, lutes and flails
  among them.
- The chest plate follows the body's muscles and the suit shows through it in places; the pauldrons are open
  underneath.
