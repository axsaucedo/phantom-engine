#!/usr/bin/env python3
"""The hues of examples/disk: clear of red, amber and green, and apart for every eye. The eyes are those of Machado, Oliveira and Fernandes (2009), the
distance is that of CIELAB. That 9 is enough is our own rule."""
import itertools, pathlib, re, sys
import numpy as np
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parent))
from lib import ROOT, end, ok
EYES = {"all hues": np.eye(3),
    "no red": [[.152286, 1.052583, -.204868], [.114503, .786281, .099216], [-.003882, -.048116, 1.051998]],
    "no green": [[.367322, .860646, -.227968], [.280085, .672501, .047413], [-.011820, .042940, .968881]],
    "no blue": [[1.255528, -.076749, -.178779], [-.078411, .930809, .147602], [.004733, .691367, .303900]]}
XYZ = np.array([[.4124564, .3575761, .1804375], [.2126729, .7151522, .0721750], [.0193339, .1191920, .9503041]])

def light(h):
    c = np.array([int(h[i:i + 2], 16) for i in (1, 3, 5)]) / 255
    return np.where(c <= .04045, c / 12.92, ((c + .055) / 1.055) ** 2.4)
def lab(l):
    x = XYZ @ np.clip(l, 0, 1) / [.95047, 1, 1.08883]
    f = np.where(x > .008856, np.cbrt(x), 7.787 * x + 16 / 116)
    return np.array([116 * f[1] - 16, 500 * (f[0] - f[1]), 200 * (f[1] - f[2])])

source = (ROOT / "examples/disk/disk.js").read_text()
for table in "KINDS", "LIGHT":
    hues = dict(re.findall(r'(\w+): "(#\w{6})"', re.search(rf"const {table} = (.*?);", source)[1]))
    ok(f"{table}: seven kinds", len(hues) == 7, hues)
    angles = {k: float(np.degrees(np.arctan2(*lab(light(h))[[2, 1]])) % 360) for k, h in hues.items()}
    ok(f"{table}: between cyan and magenta, so none reads as red, amber or green", all(220 < a < 335 for a in angles.values()), angles)
    for eye, m in EYES.items():
        near = min((float(np.linalg.norm(lab(m @ light(a)) - lab(m @ light(b)))), i, j) for (i, a), (j, b) in itertools.combinations(hues.items(), 2))
        ok(f"{table}: apart, {eye}", near[0] >= 9, near)
end()
