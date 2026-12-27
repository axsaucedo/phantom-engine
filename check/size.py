#!/usr/bin/env python3
"""How large a stage is. Expected, decided by the owner on 2026-12-26: a new scene begins as large as the pane and follows it, so that a text of 28 is as large
in every pane. One that gives itself a size keeps that, and is made larger or smaller to fit."""
import re
import numpy as np
from lib import *

def size(t):
    line = next((l for l in t.ask("tree") if l.startswith("group stage")), "")
    return tuple(float(re.search(k + r"=([\d.]+)", line)[1]) for k in ("width", "height")) if line else None
SHOW = "stage.add(text({ id: 't', x: 20, y: 20, text: 'as large as ever', fontSize: 28 })); on('resize', e => console.log('hears', e.width, stage.width));"
def tall(t): return next(float(l.split(" to ")[1].split(" on ")[0].split(",")[1]) - 20 for l in t.ask("find ever") if l.startswith("text "))

t = Test(raw(SHOW))
t.ask("wait 50"); a, high = size(t), tall(t)
ok("a new scene is as large as the pane", a == (2352, 1470), a)
said = t.ask("size 60x41", "wait 50"); b = size(t)
ok("  and follows it, before the script hears of it", b == (960, 1320) and any("hears 960 960" in l for l in said), (b, said))
ok("  with letters of one size", abs(tall(t) - high) < 1, (high, tall(t)))
t.end()
t = Test(raw("stage.width = 1600; stage.height = 1000;" + SHOW)); t.ask("wait 50", "size 60x41", "wait 50")
ok("one with a size of its own keeps it", size(t) == (1600, 1000), size(t)); t.end()
t = Test(raw("setTimeout(() => { stage.width = 800; stage.height = 500; }, 100);" + SHOW)); t.ask("wait 200", "size 60x41", "wait 50")
ok("  also if it takes one later", size(t) == (800, 500), size(t)); t.end()

def program(scene, *commands):
    t = Test("run", "sh", "-c", f"printf '%s\\n' '{scene}'; sleep 5"); t.ask("wait 300", *commands)
    out = [l for l in t.ask("find ever") if l.startswith("text ")]; t.end(); return out
words = '{"type":"text","id":"t","x":2000,"y":20,"text":"as large as ever","fontSize":28}'
near = program('{"children":[' + words + ']}'); far = program('{"width":4704,"height":2940,"children":[' + words + ']}')
ok("a program that gives no size has the pane as well", near and "of the picture" not in near[0], near)
small = json.dumps({"children": [{"type": "text", "id": "t", "x": 20, "y": 20, "text": "as large as ever", "fontSize": 28}]})
t = Test("run", "sh", "-c", f"printf '%s\\n' '{small}'; sleep 5"); t.ask("wait 300"); one = t.shot().max(2); t.ask("size 60x41", "wait 100"); two = t.shot().max(2); t.end()
box = lambda p: (np.argwhere(p[:90, :400] > 90).min(0).tolist(), np.argwhere(p[:90, :400] > 90).max(0).tolist())
ok("  and its letters stay as large in a small one", all(abs(a - b) <= 1 for p, q in zip(box(one), box(two)) for a, b in zip(p, q)), (box(one), box(two)))

# Another terminal looks at the same ph: as many letters, of another size. ph says so by the pixels of the pane alone (told by its builder on 27 December 2026).
p = Pane(raw("stage.add(rect({ id: 'r', width: 50, height: 50, fill: '#fff' })); on('click', e => { find('r').x += 5; console.log('at', Math.round(e.x), Math.round(e.y) + '.'); });"), cols=80, rows=25, cell=(8, 17)); p.go(8, b"\x1b_Ga=T"); p.go(0.5)
ok("a pane of small letters", p.picture()[:2] == (80 * 8, 24 * 17), p.picture()[:2])
p.cell = (16, 33); p.size(80, 25); p.go(1.5)
ok("  the letters grow, their number stays, and the picture grows with them", p.picture()[:2] == (80 * 16, 24 * 33), p.picture()[:2])
p.mouse("down", 1000, 700); p.mouse("up", 1000, 700); p.go(0.5); ok("  and a click is where the pointer is", re.search(rb"at (999|1000) (699|700)\.", p.got), re.findall(rb"at [\d ]+", p.got))
n = len(p.times); p.go(1); ok("  and then it rests", len(p.times) == n, len(p.times) - n); p.type("\x03"); p.gone(); p.kill()
end()
