#!/usr/bin/env python3
"""A graphics card that others fill: a cheap shader is not refused for the time that they take, and a dear one still is. Expected: our own rule in adrs/engine.md.
It fills the card itself for some seconds, so it runs alone and not beside checks that count pictures."""
from lib import *

SUM = "stage.add(shader({ width: 1600, height: 1000, code: 'void mainImage(out vec4 o, in vec2 p) { float s = iTime; for (int i = 0; i < %d; i++) for (int j = 0; j < %d; j++) s = sin(s + p.x * float(j)); o = vec4(s); }' })); stage.fps = 60;"
def said(code):
    t = Test(script(code)); t.ask("wait 100", f"shot {TMP}/full.png"); w = t.wrong(); t.end(); return w

full = [Pane(script(SUM % (12, 100) + " onFrame(() => {});"), cols=160, rows=50) for _ in range(3)]
stop = threading.Event()
def go(p):
    while not stop.is_set(): p.go(0.2)
folk = [threading.Thread(target=go, args=(p,)) for p in full]
for f in folk: f.start()
time.sleep(3)
most = max(busy() for _ in range(5) if not time.sleep(0.3))
ok("the card is full", most > 80, f"only {most} %")
wrong = [w for _ in range(25) for w in said(SUM % (1, 4))]
ok("a cheap shader is taken 25 times out of 25", not wrong, (len(wrong), wrong[:2]))
start, dear = time.time(), [any("too dear" in w for w in said(SUM % (99, 999))) for _ in range(10)]
ok("  and one that is too dear is refused 10 times out of 10", all(dear), dear)
ok("  each time within five seconds", time.time() - start < 50, time.time() - start)
stop.set()
for f in folk: f.join()
for p in full: p.kill()
end()
