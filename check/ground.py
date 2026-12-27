#!/usr/bin/env python3
"""A stage whose background is not solid lets the ground of the terminal through, with its wallpaper. Expected: the graphics protocol of kitty wants each colour whole and
not yet multiplied by its alpha, so half of a pure red is 255 0 0 128 and nothing is 0 0 0 0. With a solid background every pixel is solid, as before."""
from lib import *
import numpy as np

TWO = "stage.add(rect({ x: 100, y: 100, width: 200, height: 200, fill: 'rgba(255,0,0,0.5)' }), rect({ x: 400, y: 100, width: 200, height: 200, fill: '#00ff00' }));"
def pixels(ground, code=TWO):
    # A pane of 1600 by 1000 without the line below it, so that a pixel is a place on the stage.
    p = Pane(script(code + f"stage.background = '{ground}';"), cols=100, rows=51, cell=(16, 20))
    p.go(8, b"\x1b_Ga=T"); p.go(0.5)
    w, h, f = p.picture(); assert (w, h) == (1600, 1000), (w, h); a = np.fromfile(f, np.uint8).reshape(-1)[:w * h * 4].reshape(h, w, 4).astype(int); p.kill()
    return a
near = lambda a, b: np.abs(a - np.array(b)).max() <= 1
a = pixels("#0d071800")
ok("where nothing stands, nothing is painted", near(a[20, 20], (0, 0, 0, 0)), a[20, 20])
ok("  half of a red is a whole red with half its alpha", near(a[200, 200], (255, 0, 0, 128)), a[200, 200])
ok("  and what is solid stays solid", near(a[200, 500], (0, 255, 0, 255)), a[200, 500])
a = pixels("#0d0718")
ok("on a solid background all is solid", a[..., 3].min() == 255 and near(a[20, 20], (13, 7, 24, 255)), (a[..., 3].min(), a[20, 20]))
# Cards of map.js that are only a tone, over something white and beside each other's light: inside, the alpha is that of the tone, 20 of 255, and nothing adds to it, also one that rests and is fainter.
a = pixels("#0d071800", """load("ui.js"); load("map.js"); ui.theme.tone = "#a870ff14";
stage.add(rect({ x: 50, y: 150, width: 1200, height: 40, fill: "#ffffff" }), ui.session({ x: 100, y: 100, width: 400, size: "large", says: "a", name: "one", state: "blocked" }), ui.session({ x: 700, y: 100, width: 400, size: "large", says: "a", name: "two", state: "idle" }));""")
ok("a card that is a tone shows nothing from behind", np.abs(a[165:180, 300:480, 3] - 20).max() <= 1, a[170, 400])
ok("  one that rests is fainter, and as clean", np.abs(a[165:180, 900:1080, 3] - 11).max() <= 1, a[170, 1000])
ok("  what is white is seen beside them", near(a[170, 600], (255, 255, 255, 255)), a[170, 600])
end()
