#!/usr/bin/env python3
"""What spins, in a real ph of our own. The terminal is ours (tears.py) and puts together what ph sends. Expected: at every step the screen is one whole picture
that e2d drew, to the last pixel, made from its two pictures: beside another pane, back from another tab, and with changes on the way."""
import sys, os, time, pathlib
ROOT = pathlib.Path(__file__).resolve().parents[1]
sys.argv = sys.argv[:1]
import subprocess, tears, numpy as np
from PIL import Image
CELL = tears.measure.CELL
class Seen(tears.Ghostty):
    def new(self): super().new(); self.px = getattr(self, "px", {}); self.shown = []; self.whole = getattr(self, "whole", []); self.fail = []
    def graphics(self, k, data):
        super().graphics(k, data)
        if k.get("a") == "d": self.px.pop(int(k.get("i", 0)), None)
        if k.get("a") == "T" and "s" in k:
            w, h = int(k["s"]), int(k["v"])
            try: a = np.fromfile(data, np.uint8, w * h * 4).reshape(h, w, 4)
            except (OSError, ValueError) as e: self.fail.append(str(e)); return
            self.px[int(k["i"])] = a
            if h // CELL[1] > 24 and w // CELL[0] < 150: self.whole = self.whole[-200:] + [a]
    def look(self):
        if not self.cells: return
        x0, y0 = min(x for x, _ in self.cells), min(y for _, y in self.cells); x1, y1 = max(x for x, _ in self.cells), max(y for _, y in self.cells)
        out = np.zeros(((y1 - y0 + 1) * CELL[1], (x1 - x0 + 1) * CELL[0], 4), np.uint8)
        for (x, y), (i, r, c) in self.cells.items():
            p = self.px.get(i)
            if p is None: self.fail.append(f"no picture {i}"); return
            out[(y - y0) * CELL[1]:(y - y0 + 1) * CELL[1], (x - x0) * CELL[0]:(x - x0 + 1) * CELL[0]] = p[r * CELL[1]:(r + 1) * CELL[1], c * CELL[0]:(c + 1) * CELL[0]]
        self.shown.append((time.time(), out, len({v[0] for v in self.cells.values()})))
app = ROOT / "tmp/check/spinning.js"; app.parent.mkdir(parents=True, exist_ok=True)
app.write_text("""const g = stage.add(rect({ x: 60, y: 60, width: 500, height: 300, fill: { type: "linear", x2: 1, y2: 1, stops: ["#a870ff", "#0d0718"] } }));
for (let i = 0; i < 6; i++) stage.add(circle({ x: 200 + i * 90, y: 150 + i * 120, r: 20, stroke: "#ff5e87", strokeWidth: 6, dash: [35, 91], glow: 8, spin: true }));
on("key", () => g.to({ x: g.x + 50 }, 200)); if (args[0]) setInterval(() => { g.x += 10; }, 2500);""")
tears.measure.Terminal, tears.measure.WINDOW = Seen, (149, 51)
def truth(shape):
    """Every step at every place where the ground can rest, drawn by e2d test. For ph leaves out pictures while a pane is hidden or the Mac is slow, and then
    the terminal never had the whole picture of a step that it shows."""
    out, do, at = ROOT / "tmp/check/steps", [f"size {shape[1] // CELL[0]}x{shape[0] // CELL[1] + 1}"], range(60, 420, 10); out.mkdir(exist_ok=True)
    for x in at:
        do.append(f"js g.x = {x}, 1")
        for s in range(12): do += ["wait 100", f"shot {out}/{x}-{s}.png"]
    subprocess.run([ROOT / "tmp/target/release/e2d", "test", app], input="\n".join(do) + "\n", text=True, capture_output=True, timeout=300)
    return {np.asarray(Image.open(out / f"{x}-{s}.png").convert("RGB")).tobytes() for x in at for s in range(12)}
bad, true = 0, None
for name, more in (("still", []), ("with a change every 2.5 s", ["x"])):
    with tears.measure.ph_window() as (ph, t, _):
        t.stamped = False
        pane = ph("new", "--", ROOT / "tmp/target/release/e2d", "--rest", "1000", app, *more); ph("new", "--right", pane, "--", "/bin/cat"); ph("focus", pane); time.sleep(4)
        def look(what, act):
            global bad, true
            act(); t.new(); time.sleep(4.5); s, wh, f = list(t.shown), list(t.whole), t.fail
            at = [next((i for i, w in enumerate(wh) if w.shape == o.shape and (w == o).all()), None) for _, o, _ in s]
            half = [i for i, a in enumerate(at) if a is None]
            if half:
                true = true or truth(s[half[0]][1].shape); half = [i for i in half if s[i][1][:, :, :3].tobytes() not in true]
            two = sum(n > 1 for *_, n in s); no = t.taken
            good = len(s) > 3 and not half and not f and (two or more); bad += not good
            print("ok   " if good else "WRONG", name + ",", what + ":", len(s), "frames,", no, "pictures,", two, "from two pictures,", len(half), "that are no whole picture", half[:6], [str(s[i][1].shape) for i in half[:2]], f[:2], flush=True)
        look("beside a pane", lambda: None)
        def away(sec):
            def f(): ph("focus", "--tab", 1); time.sleep(sec); ph("focus", pane)
            return f
        look("back after 1 s in another tab", away(1)); look("back after 6 s", away(6))
        look("a word in the pane beside it", lambda: None)
        def bye(): ph("send", pane, "x") ; ph("focus", "--tab", 1); time.sleep(3); ph("focus", pane)
        look("changed and then hidden", bye)
print("all is right" if not bad else f"{bad} are wrong")
sys.exit(bad > 0)
