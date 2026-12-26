#!/usr/bin/env python3
"""Checks what a worker built from a page alone: check.py PLAY FOLDER script|print [panel storm bricks]
Works a copy of the folder through "play test". What is expected is our own rule, as the task says it."""
import json, os, shutil, subprocess, sys, tempfile, threading
import numpy as np
from PIL import Image

play, folder, way = os.path.abspath(sys.argv[1]), sys.argv[2], sys.argv[3]
which = sys.argv[4:] or ["panel", "storm", "bricks"]
bad = 0

def ok(what, is_ok, more=""):
    global bad
    bad += not is_ok
    print(("ok    " if is_ok else "FAIL  ") + what + ("" if is_ok else f"  {str(more)[:300]}"), flush=True)

class Run:
    def __init__(self, name):
        self.dir = os.path.join(tempfile.mkdtemp(dir=os.environ.get("CHECK_TMP")), "x")
        shutil.copytree(folder, self.dir)
        cmd = [play, "test"] + ([name + ".js"] if way == "script" else ["run", "python3", name + ".py"])
        self.p = subprocess.Popen(cmd, cwd=self.dir, stdin=subprocess.PIPE, stdout=subprocess.PIPE, stderr=subprocess.STDOUT, text=True)
        self.watch = threading.Timer(400, self.p.kill)   # the printed game runs in real time, and takes 27 s alone and 150 at a low priority
        self.watch.start()
        self.wrong, self.n = [], 0
        self.ask()

    def ask(self, *commands):
        out = []
        try:
            for c in commands + ("mark",):
                self.p.stdin.write(c + "\n")
            self.p.stdin.flush()
        except BrokenPipeError:
            pass
        for line in self.p.stdout:
            if line.startswith('wrong: "mark"'):
                break
            out.append(line.rstrip("\n"))
        self.wrong += [l for l in out if l.startswith("wrong")]
        return out

    def tree(self):
        parts = {}
        for l in self.ask("tree"):
            if l.startswith(("log:", "event:", "wrong:")) or " at " not in l:
                continue
            head, rest = l.strip().split(" at ", 1)
            kind, id = head.split(" ", 1)
            at, _, fields = rest.partition(" ")
            x, y = map(float, at.split(","))
            parts[id] = dict(kind=kind, x=x, y=y, fields=" " + fields)
        return parts

    def words(self, t=None):
        return " | ".join(p["fields"].split(' text="', 1)[1].split('"')[0] for p in (t or self.tree()).values() if ' text="' in p["fields"])

    def shot(self):
        self.n += 1
        f = os.path.join(self.dir, f"shot{self.n}.png")
        self.ask("shot " + f)
        return np.asarray(Image.open(f).convert("RGB")).astype(int)

    def end(self):
        try:
            self.p.stdin.close()
            self.p.wait(10)
        except Exception:
            self.p.kill()
        self.watch.cancel()
        ok("nothing was wrong", not self.wrong, self.wrong[:3])

def differs(a, b):
    """How many pixels in a thousand look different."""
    return (np.abs(a - b).max(axis=2) > 24).mean() * 1000

def panel():
    r = Run("panel")
    data = json.load(open(os.path.join(r.dir, "data.json")))
    r.ask("wait 1500")
    t = r.tree()
    ok("each gauge has its name as id", all(g["name"] in t for g in data["gauges"]), list(t)[:20])
    ok("each value is written", all(f"{g['value'] * 100:.0f}%" in r.words(t) for g in data["gauges"]), r.words(t))
    a = r.shot(); r.ask("wait 400"); b = r.shot()
    ok("the waves move", differs(a, b) > 1, differs(a, b))
    data["gauges"][0]["value"] = 0.93
    f = os.path.join(r.dir, "data.json")
    json.dump(data, open(f + ".new", "w")); os.replace(f + ".new", f)
    # A program that prints lives in its own time, so it gets some of ours.
    if way == "print":
        threading.Event().wait(1.5)
    r.ask("wait 3000")
    ok("a new value is shown within 3 s", "93%" in r.words(), r.words())
    r.end()

def storm():
    r = Run("storm")
    r.ask("wait 2000")
    kinds = [p["kind"] for p in r.tree().values()]
    ok("there is a shader and there are particles", "shader" in kinds and "particles" in kinds, kinds)
    a = r.shot(); r.ask("wait 300"); b = r.shot()
    ok("it moves", differs(a, b) > 2, differs(a, b))
    ok("it is no flat picture", a.std() > 5, a.std())
    H, W, _ = a.shape
    x, y = int(400 * W / 1600), int(700 * H / 1000)
    near = lambda s: s[y - 90:y + 90, x - 90:x + 90].max(axis=2).mean()
    before = max(near(a), near(b))
    r.ask("click 400,700", "wait 150")
    burst = near(r.shot()); r.ask("wait 100"); burst = max(burst, near(r.shot()))
    ok("a click makes a bright burst there", burst > before + 8, (before, burst))
    r.ask("wait 4000")
    ok("and it is gone after 4 s", near(r.shot()) < before + (burst - before) * 0.6, (before, burst, near(r.shot())))
    many = len(r.tree())
    for i in range(12):
        r.ask(f"click {200 + i * 100},500", "wait 200")
    r.ask("wait 5000")
    ok("bursts do not pile up", len(r.tree()) <= many + 3, (many, len(r.tree())))
    r.end()

def bricks():
    r = Run("bricks")
    r.ask("wait 200")
    t = r.tree()
    ids = [f"b{i}" for i in range(24)]
    ok("ball, paddle, score and 24 bricks are there", all(k in t for k in ["ball", "paddle", "score"] + ids), list(t)[:12])
    if "ball" not in t:
        return r.end()
    r.ask("move 300,900", "wait 300"); a = r.tree()["paddle"]["x"]
    r.ask("move 1300,900", "wait 300"); b = r.tree()["paddle"]["x"]
    ok("the paddle follows the pointer", 800 < b - a < 1200, (a, b))
    there = lambda t: [k for k in ids if k in t and " visible=false" not in t[k]["fields"] and " alpha=0 " not in t[k]["fields"] + " "]
    out, moved, last, gone, told = 0, 0, None, 0, False
    # A ball starts at random, so the game gets a minute to lose four bricks.
    for _ in range(750):
        t = r.tree()
        q = t["ball"]
        out += not (-30 <= q["x"] <= 1630 and -30 <= q["y"] <= 1130)
        moved += last is not None and (q["x"], q["y"]) != last
        last = (q["x"], q["y"])
        # At its best moment, since a missed ball may bring all of them back.
        now = 24 - len(there(t))
        if now > gone:
            gone, told = now, any(str(now + d) in t["score"]["fields"].split(' text="', 1)[-1].split('"')[0] for d in (0, 1))
        r.ask(f"move {min(max(q['x'], 0), 1600):.0f},900", "wait 80")
        if len(there(t)) <= 16:
            break
    t = r.tree()
    ok("the ball moves by itself", moved > 20, moved)
    ok("it stays on the stage", out == 0, out)
    ok("bricks go when they are hit", gone >= 4, gone)
    ok("the score counts them", told, (gone, t["score"]))
    # Away from the ball, until it has been missed.
    seen = []
    for _ in range(120):
        q = r.tree()["ball"]
        seen.append(q["y"])
        r.ask(f"move {60 if q['x'] > 800 else 1540},900", "wait 80")
    ok("a ball that is missed comes back", min(seen[-40:]) < 1000 and len(set(seen[-40:])) > 5, seen[-10:])
    r.end()

for w in which:
    print(w, flush=True)
    globals()[w]()
print(f"{bad} failed")
sys.exit(bad > 0)
