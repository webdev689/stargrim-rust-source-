"""The prototype's contact sheet: six shots in pairs and the four-side turn, labelled, at two thirds' size.

    python sheet.py <shots folder> <out.jpg> "<title>"
"""
import sys
from PIL import Image, ImageDraw
d, out, label = sys.argv[1], sys.argv[2], sys.argv[3]
shots = ['tp_front', 'tp_shoulder', 'vm_hip', 'vm_ads', 'hands_r', 'support0']
names = {'tp_front': 'Third person: aiming', 'tp_shoulder': 'Third person: over the shoulder',
         'vm_hip': 'First person: held', 'vm_ads': 'First person: down the sight',
         'hands_r': 'Right hand on the grip', 'support0': 'Support hand under the handguard'}
ims = {n: Image.open(f'{d}/{n}.png').convert('RGB') for n in shots}
turn = [Image.open(f'{d}/turn{k}.png').convert('RGB') for k in range(4)]
w, h = ims['tp_front'].size
tw, th = turn[0].size
pad, head = 12, 48
W = 2 * w + 3 * pad
H = head + 3 * h + th + 5 * pad
s = Image.new('RGB', (W, H), (18, 19, 22))
dr = ImageDraw.Draw(s)
dr.text((pad, 14), label, fill=(235, 235, 235), font_size=28)
for i, n in enumerate(shots):
    x, y = pad + (i % 2) * (w + pad), head + pad + (i // 2) * (h + pad)
    s.paste(ims[n], (x, y))
    dr.text((x + 14, y + 10), names[n], fill=(240, 240, 240), font_size=26, stroke_width=2, stroke_fill=(0, 0, 0))
x0 = (W - 4 * tw - 3 * pad) // 2
y = head + 4 * pad + 3 * h
for k, im in enumerate(turn):
    s.paste(im, (x0 + k * (tw + pad), y))
dr.text((x0 + 14, y + 10), 'The set at rest, rifle at low ready', fill=(240, 240, 240), font_size=26, stroke_width=2,
        stroke_fill=(0, 0, 0))
s = s.resize((W * 2 // 3, H * 2 // 3), Image.LANCZOS)
s.save(out, quality=90)
