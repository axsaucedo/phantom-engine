#!/usr/bin/env python3
"""Do two boxes that change together ever show two moments? In a real ph of our own, behind a terminal that is busy for 0 or 25 ms with each picture. Each picture has one
number as its colour, so a frame is right when every cell of both boxes has the same number. Run: moments.py. Expected for replace, the way of 26 December: some are wrong."""
import os, pathlib, sys, time
ROOT = pathlib.Path(__file__).resolve().parents[5]; sys.path.insert(0, str(ROOT / "check")); sys.argv = sys.argv[:1]
import tears, numpy as np
app = ROOT / "tmp/moments_app.py"; app.parent.mkdir(exist_ok=True)
app.write_text('''import base64, os, pathlib, re, select, sys, time, tty
way, src, T = sys.argv[1], pathlib.Path(sys.argv[2]).read_text(), pathlib.Path(sys.argv[3]); T.mkdir(parents=True, exist_ok=True)
part = src[src.index("const RANGES"):src.index("let c = RANGES")]; P = chr(0x10eeee)
M = [chr(c) for a, b in re.findall(r"\\((0x\\w+), (0x\\w+)\\)", part) for c in range(int(a, 16), int(b, 16) + 1)]
KEEP = 4 if way == "switch4" else 16
C, R, CW, CH = 24, 8, int(sys.argv[4]), int(sys.argv[5])
def pic(i, n):
    f = T / f"{i}-{n % 64}"; f.write_bytes(bytes((n & 255, n >> 8 & 255, 7, 255)) * (C * CW * R * CH)); return f"\\x1b_Ga=T,U=1,q=2,i={i},f=32,t=f,s={C * CW},v={R * CH},c={C},r={R};" + base64.b64encode(str(f).encode()).decode() + "\\x1b" + chr(92)
def cells(i, x, y): return f"\\x1b[38;2;0;0;{i}m" + "".join(f"\\x1b[{y + r + 1};{x + 1}H" + "".join(P + M[r] + M[c] for c in range(C)) for r in range(R)) + "\\x1b[0m"
def out(*s):
    # Each frame comes in pieces, as a large one does.
    sys.stdout.write("\\x1b[?2026h")
    for p in s: sys.stdout.write(p); sys.stdout.flush(); time.sleep(0.008)
    sys.stdout.write("\\x1b[?2026l"); sys.stdout.flush()
tty.setraw(0); sys.stdout.write("\\x1b[?1049h\\x1b[?25l\\x1b[2J"); n = 0; at = [(2, 2), (30, 20)]; was = None
if way == "replace": out(pic(1, 0) + pic(2, 0) + cells(1, *at[0]) + cells(2, *at[1]))
while not (select.select([0], [], [], 0.05)[0] and os.read(0, 99) in (b"q", b"\\x03", b"")):
    n += 1
    if way == "replace": out(pic(1, n), pic(2, n), cells(1, *at[0]) + cells(2, *at[1]) if n % 20 == 0 else "")
    else:
        a = 1 + n % KEEP * 2; one, two = (cells(was, *at[0]), cells(was + 1, *at[1])) if was else ("", ""); was = a
        out(*((one + two, "") if way == "together" else (one, two)), pic(a, n), pic(a + 1, n))
''')
CELL = tears.measure.CELL
class Seen(tears.Ghostty):
    def new(self): super().new(); self.px = getattr(self, "px", {}); self.right = self.mixed = self.empty = 0; self.values = set()
    def graphics(self, k, data):
        if k.get("a") == "d": self.px.pop(int(k.get("i", 0)), None)
        if k.get("a") == "T" and k.get("t") == "f":
            try:
                a = np.fromfile(data, np.uint8, int(k["s"]) * int(k["v"]) * 4).reshape(-1, 4); n = a[:, 0].astype(int) | a[:, 1].astype(int) << 8
                self.px[int(k["i"])] = int(n[0]) if (n == n[0]).all() else -1
            except OSError: self.px.pop(int(k["i"]), None)
            self.taken += 1; time.sleep(self.slow / 1000)
    def look(self):
        if len(self.cells) < 24 * 8 * 2: return
        v = {self.px.get(c[0]) for c in list(self.cells.values())}
        if None in v: self.empty += 1
        elif len(v) > 1 or -1 in v: self.mixed += 1
        else: self.right += 1; self.values |= v
tears.measure.Terminal, tears.measure.WINDOW = Seen, (149, 51)
for way in ("replace", "switch4", "switch16", "together") if not os.environ.get("ONLY") else os.environ["ONLY"].split(","):
    with tears.measure.ph_window() as (ph, t, _):
        t.stamped = False
        pane = ph("new", "--", sys.executable, app, way, ROOT / "src/pane.rs", ROOT / f"tmp/moments-{way}", CELL[0], CELL[1]); ph("new", "--right", pane, "--", "/bin/cat"); ph("focus", pane); time.sleep(3)
        for slow in (0, 25):
            t.slow = slow; t.new(); time.sleep(12); print(f"{way:8} still pane, {slow} ms a picture: {t.right} frames of one moment, {t.mixed} of two, {t.empty} with a hole, {len(t.values)} different moments", flush=True)
            t.new()
            for _ in range(12): ph("zoom", pane); time.sleep(0.5); ph("zoom", pane, "--off"); time.sleep(0.5)
            print(f"{way:8} zoomed 24 times, {slow} ms a picture: {t.right} of one moment, {t.mixed} of two, {t.empty} with a hole", flush=True)
            t.new()
            for _ in range(4): ph("focus", "--tab", 1); time.sleep(1); ph("focus", pane); time.sleep(1)
            print(f"{way:8} hidden 4 times, {slow} ms a picture: {t.right} of one moment, {t.mixed} of two, {t.empty} with a hole", flush=True)
