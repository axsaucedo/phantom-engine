#!/usr/bin/env python3
"""A stage whose background is not solid lets the ground of the terminal through, with its wallpaper. Expected: the graphics protocol of kitty wants each colour whole and
not yet multiplied by its alpha, so half of a pure red is 255 0 0 128 and nothing is 0 0 0 0. With a solid background every pixel is solid, as before."""
from lib import *
import numpy as np

def pixels(ground):
    p = Pane(script(f"stage.background = '{ground}'; stage.add(rect({{ x: 100, y: 100, width: 200, height: 200, fill: 'rgba(255,0,0,0.5)' }}), rect({{ x: 400, y: 100, width: 200, height: 200, fill: '#00ff00' }}));"))
    p.go(8, b"\x1b_Ga=T"); p.go(0.5)
    w, h, f = p.picture(); a = np.fromfile(f, np.uint8).reshape(-1)[:w * h * 4].reshape(h, w, 4).astype(int); p.kill()
    return a
near = lambda a, b: np.abs(a - np.array(b)).max() <= 1
a = pixels("#0d071800")
ok("where nothing stands, nothing is painted", near(a[20, 20], (0, 0, 0, 0)), a[20, 20])
ok("  half of a red is a whole red with half its alpha", near(a[200, 200], (255, 0, 0, 128)), a[200, 200])
ok("  and what is solid stays solid", near(a[200, 500], (0, 255, 0, 255)), a[200, 500])
a = pixels("#0d0718")
ok("on a solid background all is solid", a[..., 3].min() == 255 and near(a[20, 20], (13, 7, 24, 255)), (a[..., 3].min(), a[20, 20]))
end()
