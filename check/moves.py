#!/usr/bin/env python3
"""What moves goes to the engine as numbers and all else as text, and both must give the same scene. Expected: the same random changes, once as they are and
once with one node made anew in each frame, for which the script tells the whole scene as text. Each value and each pixel has to agree. The seeds are fixed."""
import re
from lib import *

SCENE = """
let seed = Number(args[0]); const chance = n => { seed = seed * 48271 % 2147483647; return seed % n; };
const all = [], put = (up, n) => { all.push(n); return up.add(n); };
for (let g = 0; g < 4; g++) {
  const up = put(stage, group({ id: "g" + g, x: 300 * g + 100, y: 200, ...(g === 2 ? { width: 250, height: 300, clip: true } : {}), ...(g === 3 ? { scale: 1.5, pivot: [40, 30] } : {}) }));
  put(up, rect({ id: "r" + g, x: 10, y: 20, width: 90, height: 50, radius: 8, fill: "#a870ff" })); put(up, circle({ id: "c" + g, x: 60, y: 120, r: 30, fill: "#00b0ff", glow: 12 }));
  put(up, text({ id: "t" + g, x: 5, y: 170, text: "words " + g, fontSize: 28 })); put(up, polygon({ id: "p" + g, x: 90, y: 200, points: [[0, 0], [60, 10], [20, 50]], stroke: "#ff5e87", strokeWidth: 3 }));
  put(up, rect({ id: "e" + g, width: 20, height: 20, fill: "#ff5e87" }));                                                        // has no x yet
  put(up, rect({ id: "s" + g, x: 40, y: 250, width: 30, height: 30, fill: "#a870ff", transition: 120 }));                     // glides to where it is put
  put(up, rect({ id: "a" + g, x: 80, y: 280, width: 30, height: 30, fill: "#00b0ff", animate: { rotation: { from: 0, to: 360, duration: 900, repeat: true } } }));
}
put(stage, rect({ id: "hand", x: 700, y: 700, width: 120, height: 120, fill: "#a870ff", draggable: true }));
let z = stage.add(rect({ id: "z", width: 1, height: 1, fill: "#0d0718" }));
const value = () => [chance(400), chance(400) - 200, chance(40000) / 7, -0.0001 * chance(9), 0][chance(5)];
onFrame(() => {
  for (let i = 0; i < 6; i++) {
    const n = all[chance(all.length)];
    switch (chance(12)) {
      case 0: n.alpha = chance(10) / 10; break;
      case 1: n.scale = chance(3) ? 1 + chance(10) / 10 : [1, 2]; break;
      case 2: if (n.type === "rect") n.width = 20 + chance(80); break;
      case 3: n.transition = chance(2) ? 100 : undefined; if (n.transition === undefined) delete n.transition; break;
      case 4: n.visible = chance(4) > 0; break;
      case 5: n.x = value(); n.alpha = 1; break;                                                                                   // both ways at once
      case 6: case 7: n.rotation = value(); break;
      case 8: case 9: n.y = value(); break;
      default: n.x = value(); n.y = value();
    }
  }
  if (args[1] === "text") { z.remove(); z = stage.add(rect({ id: "z", width: 1, height: 1, fill: "#0d0718" })); }
});
"""
app = script(SCENE)
def play(seed, how):
    t, trees, shots = Test(app, str(seed), how), [], []
    for i, ms in enumerate((0, 17, 17, 50, 100, 33, 250, 17, 400, 17)):
        if i == 5: t.ask("drag hand 900,300")
        trees.append(t.ask(f"wait {ms}", "tree")); shots.append(t.shot(str(pathlib.Path(app).parent / f"{how}.png")))
    t.end()
    return trees, shots, t.wrong()
for seed in (1, 22, 333, 4444):
    a, b = play(seed, "numbers"), play(seed, "text")
    ok(f"seed {seed}: no mistake", not a[2] and not b[2], (a[2] + b[2])[:2])
    # The numbers of a value in text lose their last digit now and then, which is no difference that anybody could see.
    near = lambda s: [re.sub(r"-?\d+\.\d{6,}", lambda m: f"{float(m[0]):.6g}", l) for l in s if not l.startswith("event")]
    odd = [(i, x, y) for i, (p, q) in enumerate(zip(a[0], b[0])) for x, y in zip(near(p), near(q)) if x != y]
    ok(f"  each value is the same at 10 moments", not odd and len(a[0][3]) > 30, odd[:2])
    ok(f"  and each pixel", all((p == q).all() for p, q in zip(a[1], b[1])) and any((p != a[1][0]).any() for p in a[1]), [int((p != q).any(2).sum()) for p, q in zip(a[1], b[1])])

# What a script puts there is what a test finds, also a whole number.
out, code = test("const r = stage.add(rect({ id: 'r', x: 1, y: 1, rotation: 1, width: 9, height: 9 })); setTimeout(() => { r.x = 5; r.y = -7.5; r.rotation = 90; }, 50);", "wait 200", "expect r x 5", "expect r y -7.5", "expect r rotation 90")
ok("a value that was handed over as a number is found as it was written", code == 0, out)
# What is no good is told as before.
for bad in ("0 / 0", "1 / 0", "1e30", "'left'"):
    out, code = test(f"const r = stage.add(rect({{ id: 'r', x: 1, width: 9, height: 9 }}));\nsetTimeout(() => {{ r.x = {bad}; }}, 50);", "wait 200")
    ok(f"x = {bad} is told", any(l.startswith("wrong") and '"x"' in l and "app.js:1" in l for l in out), out[:3])

DOTS = """const n = [...Array(10000).keys()].map(i => stage.add(circle({ x: i % 1600, y: i % 1000, r: 3, fill: "#a870ff" }))); let z = stage.add(rect({ id: "z", width: 1, height: 1 }));
onFrame(() => { for (const c of n) { c.x = (c.x + 1.3) % 1600; c.y = (c.y + 0.7) % 1000; } if (args[0] === "text") { z.remove(); z = stage.add(rect({ id: "z", width: 1, height: 1 })); } });"""
def ms(how): return float(re.search(r"([\d.]+) ms a frame", " ".join(test(DOTS, "wait 100", "time", args=(how,))[0]))[1])
fast, slow = ms("numbers"), ms("text")
ok(f"10,000 dots that move take less than half of what they take as text: {fast} and {slow} ms", fast * 2 < slow)
end()
