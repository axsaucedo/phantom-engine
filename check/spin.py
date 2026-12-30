#!/usr/bin/env python3
"""What spins while all else stands still. The terminal of our own puts the screen together from the cells, as the kitty graphics protocol says it: a cell has the
number of its picture as colour and its row and column by marks. Expected: the screen at a step is, to the last pixel, the whole picture that e2d drew at that
step of the first round. And our own rules: twelve steps, ten a second, no pictures while nothing changes, also after the quiet minute."""
from lib import *
import numpy as np

SRC = (ROOT / "src/pane.rs").read_text()
MARKS = {chr(c): i for i, c in enumerate(c for a, b in re.findall(r"\((0x\w+), (0x\w+)\)", SRC[SRC.index("const RANGES"):SRC.index("let c = RANGES")]) for c in range(int(a, 16), int(b, 16) + 1))}
assert len(MARKS) == 297, "the protocol has 297 marks"
PLACE, END, STEP = chr(0x10eeee), b"\x1b[?2026l", b"\x1b[38;2;0;0;2m"
TOKEN = re.compile(r"\x1b_G([^;\x1b]*);([^\x1b]*)\x1b\\|\x1b\[(\d+);(\d+)H|\x1b\[38;2;0;0;(\d+)m|\x1b\[2J|" + PLACE + "(.)(.)", re.S)

class Screen(Pane):
    def read(self):
        if not hasattr(self, "pics"): self.pics, self.cells, self.shown, self.whole, self.at, self.fg, self.old = {}, {}, [], [], (0, 0), 0, 0
        while END in self.got[self.seen:]:
            to = self.got.index(END, self.seen) + len(END); part, self.seen = self.got[self.seen:to].decode(errors="replace"), to
            new = False
            for m in TOKEN.finditer(part):
                if m[1] is not None:
                    k = dict(x.split("=") for x in m[1].split(",") if "=" in x)
                    if "s" in k:
                        w, h = int(k["s"]), int(k["v"]); self.pics[int(k["i"])] = np.frombuffer(open(base64.b64decode(m[2]), "rb").read(w * h * 4), np.uint8).reshape(h, w, 4); new |= k["i"] == "1"
                elif m[3]: self.at = (int(m[3]) - 1, int(m[4]) - 1)
                elif m[5]: self.fg = int(m[5])
                elif m[6]: self.cells[self.at] = (self.fg, MARKS[m[6]], MARKS[m[7]]); self.at = (self.at[0], self.at[1] + 1)
                else: self.cells = {}
            (cw, ch), big = self.cell, self.pics.get(1)
            if big is None: continue
            seen = np.zeros_like(big)
            for (y, x), (i, r, c) in self.cells.items():
                if (y + 1) * ch <= big.shape[0]: seen[y * ch:(y + 1) * ch, x * cw:(x + 1) * cw] = self.pics[i][r * ch:(r + 1) * ch, c * cw:(c + 1) * cw]
            self.shown.append(seen)
            if new: self.whole.append(big); self.old += not (seen == big).all()

    def since(self, seconds):
        n, a, w = len(self.times), len(self.shown), len(self.whole); self.go(seconds)
        return len(self.times) - n, self.shown[a:], self.whole[w:]

def which(s, whole): return next((i for i, w in enumerate(whole) if (s == w).all()), None)

# Two marks: one with light on the edge between cells, and one that is turned and scaled, half out of the pane. A key moves the ground under them.
APP = script("""const ground = stage.add(rect({ x: 100, y: 100, width: 500, height: 300, fill: { type: "linear", x2: 1, y2: 1, stops: ["#a870ff", "#0d0718"] } }));
stage.add(circle({ x: 300, y: 250, r: 40, stroke: "#ff5e87", strokeWidth: 8, dash: [70, 182], glow: 12, spin: true }),
  group({ x: 1590, y: 700, rotation: 20, scale: 1.5 }, [rect({ pivot: [30, 10], width: 60, height: 20, fill: "#2ee6a0", spin: true })]));
on("key", () => ground.to({ x: ground.x + 90 }, 200));""")
p = Screen(APP, flags=("--rest", "1"), cols=100, rows=40, cell=(16, 33))
p.go(8, b"\x1b_Ga=T"); p.go(3)
def round_(what):
    n, shown, _ = p.since(3.6); whole = p.whole[-12:]; at = [which(s, whole) for s in shown]
    ok(f"{what}: no picture in 3.6 s", n == 0, n)
    ok(f"  but {len(shown)} steps, about ten a second", 18 <= len(shown) <= 40, len(shown))
    ok("  each is the whole picture of its step to the last pixel", None not in at, at)
    ok("  all twelve are there, and one follows the other", len(set(at)) == 12 and sum((b - a) % 12 in (1, 2) for a, b in zip(at, at[1:])) >= len(at) - 3, at)
round_("two marks at rest")
p.type("x"); n, shown, whole = p.since(3)
ok(f"a change draws whole pictures again, {n} with the new round", n >= 14, n)
ok("  and each of them is seen whole, with no cell of the old round", len(whole) >= 14 and p.old == 0, (len(whole), p.old))
at = [which(s, p.whole) for s in shown]; ok("  and all that is seen on the way is a whole picture of one moment", None not in at, at)
round_("  then")
p.size(80, 30); p.go(3); round_("another size")
# The size changes just before the next step. e2d is held still for that moment, or nobody could tell whether a step was written before it or after. Our own rule:
# from then on no cell of the ring comes until all is drawn anew, since ph moves up what it shows as soon as the pane gets smaller.
late, again, tries = 0, 0, 8
for i in range(tries):
    p.go(3); n, until = len(p.got), time.time() + 5
    while STEP not in p.got[n:] and time.time() < until: p.go(0.005)
    p.go(0.06); os.kill(p.pid, signal.SIGSTOP); p.go(0.03); n = len(p.got)
    p.size(80, 24 if i % 2 == 0 else 30); os.kill(p.pid, signal.SIGCONT); p.go(1)
    before, new, _ = p.got[n:].partition(b"\x1b[2J"); late += STEP in before; again += bool(new)
ok(f"{tries} times another size just before a step: no cell of the ring in its old place", late == 0, late)
ok("  and all is drawn anew each time", again == tries, again)
p.go(3); round_("  then")
p.type("\x03"); ok("ctrl-c ends it", p.gone()); p.kill()

for what, more in (("invisible", "visible: false"), ("with alpha 0", "alpha: 0")):
    p = Screen(script(f"stage.add(rect({{ width: 90, height: 90 }}), group({{ {more} }}, [rect({{ width: 40, height: 20, spin: true }})]));")); p.go(8, b"\x1b_Ga=T"); p.go(1)
    n, shown, _ = p.since(1.5); ok(f"what is {what} takes no steps", not n and not shown, (n, len(shown))); p.type("\x03"); p.gone(); p.kill()
out, code = test('stage.add(rect({ id: "a", width: 40, height: 20, spin: true }));', "wait 300", "expect rest", "expect picture moves 300", 'set app.js x 1')
ok("a test sees it turn, and still says that all else rests", out[:2] == ["ok: rest", "ok: picture moves 300"], out[:3])
end()
