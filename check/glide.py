#!/usr/bin/env python3
"""A glide takes its whole time, whenever it begins. Expected: our own rule. While all rests the script is asked only now and then, so a glide that began by the time
of the last picture was over before it was seen. A glide of 400 ms has to take at least 350 by the real clock. A busy Mac only makes it longer, so this holds there too."""
from lib import *

d = folder(); said = d / "said.txt"
CODE = """
const all = [], node = (id, y) => stage.add(rect({ id, y, width: 40, height: 40, fill: "#a870ff" })), a = node("a", 100), b = node("b", 300);
const glide = async (what, n, ms) => { const from = Date.now(); n.x = 0; await n.to({ x: 1000 }, ms, "linear"); all.push([what, Date.now() - from]); writeText(args[0], JSON.stringify(all)); };
on("key", e => {
  if (e.key === "g") glide("key", b, 400);
  if (e.key === "s") glide("slow", a, 1500);
  if (e.key === "r") run("sleep", "0.3").then(() => glide("run", b, 400));
});
onFile(args[1], s => { if (s === "go") glide("file", b, 400); });
"""
file = d / "news.txt"; file.write_text("wait")
p = Pane(script(CODE), str(said), str(file)); p.go(8, b"\x1b_Ga=T"); p.go(1)
def after(do, n, seconds=6):
    """What the script has said once it has said n things."""
    do(); end = time.time() + seconds
    while time.time() < end:
        p.go(0.05)
        try: all = json.loads(said.read_text())
        except (OSError, ValueError): continue
        if len(all) >= n: return all
    return json.loads(said.read_text()) if said.exists() else []

# At eight places between two looks of the engine at its script, which are half a second apart.
for i in range(8):
    all = after(lambda: p.type("g"), i + 1); p.go(0.7 + i * 0.06)
ok("begun by a key after a rest, eight times", len(all) == 8 and min(ms for _, ms in all) >= 350, all)
all = after(lambda: p.type("r"), 9); p.go(0.8)
ok("begun when a command ends", len(all) == 9 and all[8][0] == "run" and all[8][1] >= 350, all[8:])
all = after(lambda: file.write_text("go"), 10); p.go(0.8)
ok("begun when a file has changed", len(all) == 10 and all[9][0] == "file" and all[9][1] >= 350, all[9:])

# While another one is on its way: the new one has its whole time from the key on, and the old one keeps its own.
def two(): p.type("s"); p.go(0.5); p.type("g")
all = after(two, 12); new = dict(map(tuple, all[10:]))
ok("begun by a key while another one glides", new.get("key", 0) >= 350, new)
ok("  and the other one keeps its time", 1400 <= new.get("slow", 0) and new["slow"] > new["key"], new)
p.type("\x03"); p.gone(); p.kill()
end()
