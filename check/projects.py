#!/usr/bin/env python3
"""Each project in a real ph of its own, zoomed, put back, in windows of several sizes, with a slow terminal: projects.py [NAME...]
The terminal is that of tears.py. Expected, by our own rules: after each change there is a picture, whole and in its place, of the size of its cells, with something on it.
The last picture of each step is kept in tmp/projects, to look at."""
import os, pathlib, sys, time
names, sys.argv[1:] = sys.argv[1:], []
import tears
from tears import ROOT, PLAY, measure
import numpy as np
from PIL import Image

A, X = ROOT / "apps", ROOT / "examples"
OUT = ROOT / "tmp/projects"; OUT.mkdir(parents=True, exist_ok=True)
(OUT / "shader.js").write_text('stage.add(shader({ code: "void mainImage(out vec4 c, in vec2 p) { vec2 q = p / iResolution.xy; c = vec4(q, 0.5 + 0.5 * sin(iTime + 9.0 * q.x), 1.0); }" }), text({ x: 60, y: 60, text: "It never stands still", fontSize: 40 }));')
# Nobody works in it, since what turns is a picture of its own over the large one, which is what spin_ph.py looks at.
(OUT / "still.json").write_text((A / "dashboard/data/40.json").read_text().replace('"state":"working"', '"state":"idle"'))
CASES = {
    # A shader that never stands still, in each picture anew, and a map that lets the terminal through.
    "shader": ([PLAY, OUT / "shader.js"], b""),
    "dashboard": ([PLAY, A / "dashboard/dashboard.js", "--data", OUT / "still.json"], b"n"),
    "disk": ([PLAY, X / "disk/disk.js", X / "disk/made.json"], b""),
    "monitor": ([sys.executable, X / "monitor/monitor.py", "-j3", "-f", X / "monitor/demo.mk"], b""),
    "timeline": ([PLAY, X / "timeline/timeline.js", "--data", X / "timeline/sample.json"], b""),
}


class Seen(tears.Ghostty):
    shot, window, outside = None, (149, 51), 0
    def graphics(self, k, data):
        if k.get("a") == "T" and k.get("t") == "f" and os.path.exists(data):
            w, h = int(k["s"]), int(k["v"])
            with open(data, "rb") as f: b = f.read(w * h * 4)
            if len(b) == w * h * 4: self.shot = np.frombuffer(b, np.uint8).reshape(h, w, 4)
        super().graphics(k, data)


    def size(self, cols, rows):
        self.window = cols, rows
        super().size(cols, rows)

    def look(self):
        # A window that got smaller has no cells outside itself, also when a frame of the old size was still under way. tears.py only grows.
        out = [k for k in self.cells if k[0] >= self.window[0] or k[1] >= self.window[1]]
        for k in out: del self.cells[k]
        self.outside += len(out)
        super().look()


bad = 0
measure.Terminal, measure.WINDOW = Seen, (149, 51)
for name, (argv, key) in CASES.items():
    if names and name not in names: continue
    # Its data too, since a project without them draws what is wrong, and that is a whole picture as well.
    lost = [a for a in argv if isinstance(a, pathlib.Path) and not a.exists()]
    if lost: bad += 1; print(f"FAIL  {name}: {lost[0]} is missing, so nothing was tried", flush=True); continue
    with measure.ph_window() as (ph, t, _):
        t.stamped = False
        pane = ph("new", "--", *argv)
        ph("new", "--right", pane, "--", "/bin/cat")
        ph("focus", pane)
        time.sleep(3)
        if key: os.write(t.fd, key); time.sleep(1.5)
        for cols, rows, slow in ((149, 51, 0), (100, 31, 25), (211, 64, 12), (80, 24, 0), (300, 110, 30)):
            for how in ("zoomed", "beside another"):
                # A picture of a still project comes only when its pane changes.
                t.new(); t.shot = None; t.outside = 0; t.slow = slow
                if how == "zoomed": t.size(cols, rows); ph("zoom", pane)
                else: ph("zoom", pane, "--off")
                time.sleep(1)
                t.wrong, t.frames = [], 0
                time.sleep(1.2)
                torn, sizes, gone = t.torn, t.sizes, t.gone
                # What moves is looked at after each seventh frame, and never in the middle of one. What stands still is looked at now.
                if t.frames == 0: t.frames = 6; t.look()
                full = t.shot is not None and t.shot[..., :3].reshape(-1, 3)[::97].std() > 3
                ok = t.taken and not (torn or sizes or gone or t.wrong) and full
                bad += not ok
                print(f"{'ok   ' if ok else 'FAIL '} {name}, {cols} by {rows}, {how}: {t.taken} pictures of {t.shot is not None and t.shot.shape[1::-1]}, {torn} torn, {sizes} of another size, {gone} without a file {t.wrong[:1] or ''}{'' if full else ' EMPTY'} {t.outside} cells outside", flush=True)
                if t.shot is not None: Image.fromarray(t.shot[..., :3]).save(OUT / f"{name}-{cols}x{rows}-{how.split()[0]}.png")
print(f"{bad} failed")
sys.exit(bad > 0)
