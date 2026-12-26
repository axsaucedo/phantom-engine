#!/usr/bin/env python3
"""The applications that agents built from the page of the spike, unchanged but for the size of the stage in the orb, in e2d. Expected: the rules of their tasks, which the spike's own check.py
asks for and which is used as it is, and for the orb the five moods of its TASK.md."""
from lib import *
import numpy as np

SPIKE = ROOT / ".github/adrs/001-engine-2d/research/spikes/play"
# In the spike too: a paddle that always meets the ball with its middle sends it straight up, so one column of three bricks can be all that it takes. The
# first throw is by chance, and so is this.
SAME = ["FAIL  bricks go when they are hit  3"]
for folder_, way in [("script", "script"), ("canvas", "script"), ("print", "print")]:
    r = subprocess.run([sys.executable, SPIKE / "check.py", E2D, SPIKE / "built" / folder_, way], capture_output=True, text=True, timeout=1200, env={**os.environ, "CHECK_TMP": str(TMP)})
    lines = [l for l in r.stdout.split("\n") if l.startswith(("ok", "FAIL"))]
    for l in lines:
        if l.startswith("FAIL"): print(f"      {folder_}: {l}")
    bad = [l for l in lines if l.startswith("FAIL") and l not in SAME]
    ok(f"{folder_}: {len(lines)} checks of the spike", r.returncode in (0, 1) and not bad and len(lines) >= 20, r.stdout[-300:] + r.stderr[-300:])

d = folder()
# Written when each stage was of this size, which it did not have to say.
(d / "orb.js").write_text(STAGE + (SPIKE / "built/orb/orb.js").read_text())
def mood(state, load=0, says="", waiting=0):
    (d / "mood.json").write_text(json.dumps({"state": state, "load": load, "says": says, "waiting": waiting}))
mood("idle")
t = Test("orb.js", cwd=d)
def colour(a):
    """The mean colour of the orb's middle, without its lights and the words."""
    h, w = a.shape[:2]
    return a[int(h * 0.3):int(h * 0.56), int(w * 0.42):int(w * 0.58)].reshape(-1, 3).mean(0)
seen = {}
for state, most, least in [("idle", 2, 1), ("working", 2, 0), ("blocked", 0, 2), ("done", 1, 0), ("error", 0, 1)]:
    mood(state, 0.5, "it is " + state, {"idle": 0, "blocked": 3}.get(state, 1))
    t.ask("wait 4000")
    a, tree = t.shot(), "\n".join(t.ask("tree"))
    t.ask("wait 100")
    b = t.shot()
    c = colour(a)
    seen[state] = c
    ok(f"the orb is {state}: its colour, its words, its lights, and it moves", c[most] > c[least] + 15 and f"it is {state}" in tree and tree.count(" wait") == {"idle": 0, "blocked": 3}.get(state, 1) and np.abs(a - b).max() > 20, (c, tree[:400]))
ok("five moods, five colours", min(np.abs(seen[a] - seen[b]).max() for a in seen for b in seen if a < b) > 15, seen)
t.ask("click orb", "wait 300")
t.ask("wait 100")
ok("a click is no mistake", not t.wrong(), t.wrong()[:3])
t.end()
end()
