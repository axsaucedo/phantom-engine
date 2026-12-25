#!/usr/bin/env python3
"""Checks what a worker built from the page alone: check.py STAGE FOLDER a|b
Works a copy of the folder through "stage test". What is expected is our own rule, as the task says it."""
import json, os, shutil, subprocess, sys, tempfile, threading, time

stage, folder, way = os.path.abspath(sys.argv[1]), sys.argv[2], sys.argv[3]
bad = 0

def ok(what, is_ok, more=""):
    global bad
    bad += not is_ok
    print(("ok    " if is_ok else "FAIL  ") + what + ("" if is_ok else f"  {more}"))

class Run:
    def __init__(self, name):
        self.dir = os.path.join(tempfile.mkdtemp(dir=os.environ.get("CHECK_TMP")), "x")
        shutil.copytree(folder, self.dir)
        cmd = [stage, "test"] + (["scene", name + ".json"] if way == "a" else ["run", "python3", name + ".py"])
        self.p = subprocess.Popen(cmd, cwd=self.dir, stdin=subprocess.PIPE, stdout=subprocess.PIPE, stderr=subprocess.STDOUT, text=True)
        self.watch = threading.Timer(60, self.p.kill)
        self.watch.start()
        self.wrong = []
        self.ask()

    def ask(self, *commands):
        for c in commands + ("mark",):
            self.p.stdin.write(c + "\n")
        self.p.stdin.flush()
        out = []
        for line in self.p.stdout:
            if line.startswith('wrong: "mark"'):
                break
            out.append(line.rstrip("\n"))
        self.wrong += [l for l in out if l.startswith("wrong")]
        return out

    def tree(self):
        parts, up = {}, []
        for l in self.ask("tree"):
            deep = (len(l) - len(l.lstrip())) // 2
            kind, rest = l.strip().split(" ", 1)
            id, rest = rest.split(" at ", 1)
            at, rest = rest.split(" size ", 1)
            size, _, fields = rest.partition(" ")
            up = up[:deep] + [id]
            x, y = map(float, at.split(","))
            w, h = map(float, size.split("x"))
            parts[id] = dict(kind=kind, x=x, y=y, w=w, h=h, up=up[:-1], fields=" " + fields)
        return parts

    def data(self, f, new=None):
        p = os.path.join(self.dir, f)
        if new is not None:
            with open(p + ".new", "w") as o:
                json.dump(new, o)
            os.replace(p + ".new", p)
        return json.load(open(p))

    def end(self):
        try:
            self.p.stdin.close()
            self.p.wait(10)
        except Exception:
            self.p.kill()
        self.watch.cancel()
        ok("nothing was wrong", not self.wrong, self.wrong[:3])

def has(p, k, v):
    return f' {k}="{v}"' in p["fields"]

def find(tree, name, inside=None):
    all = [i for i in tree if (i == name or i.endswith("/" + name)) and (inside is None or inside in tree[i]["up"])]
    return all[0] if len(all) == 1 else None

def graph(r, inside=None):
    steps, t = r.data("steps.json")["steps"], r.tree()
    ids = {s["name"]: find(t, s["name"], inside) for s in steps}
    ok("each step is there once", all(ids.values()), ids)
    if not all(ids.values()):
        return
    ok("each step has its state", all(has(t[ids[s["name"]]], "state", s["state"]) for s in steps))
    want = {(ids[n], ids[s["name"]]) for s in steps for n in s["needs"]}
    got = {(a, b) for a, b in want for p in t.values() if p["kind"] == "link" and has(p, "from", a) and has(p, "to", b)}
    ok("a link for each need", got == want, want - got)
    ok("a step is right of what it needs", all(t[a]["x"] + t[a]["w"] <= t[b]["x"] for a, b in want))
    d = r.data("steps.json")
    d["steps"][1]["state"], d["steps"][2]["state"] = "done", "working"
    r.data("steps.json", d)
    r.ask("wait 2000")
    t = r.tree()
    ok("a change of steps.json is seen in 2 s", has(t[ids[d["steps"][1]["name"]]], "state", "done") and has(t[ids[d["steps"][2]["name"]]], "state", "working"))
    red = next(s["name"] for s in steps if s["state"] == "error")
    r.ask(f"click {ids[red]}", "wait 1000")
    ok("a click on a failed step starts it again, on the screen", has(r.tree()[ids[red]], "state", "working"))
    ok("and in the file, with nothing else changed", [s["state"] for s in r.data("steps.json")["steps"]] == ["working" if s["name"] == red else s["state"] for s in d["steps"]])
    green = steps[0]["name"]
    r.ask(f"wait 1", f"click {ids[green]}", "wait 500")
    # A step that does not hear a click is as good as one that does nothing with it.
    r.wrong = [w for w in r.wrong if "hears nothing" not in w]
    ok("a click on a finished step does nothing", has(r.tree()[ids[green]], "state", "done"))

def board(r):
    def cards():
        d = r.data("board.json")
        # In way A the scene has this name too, since the task gave it away twice, and the data stands inside.
        return {c["name"]: [k["id"] for k in c["cards"]] for c in d.get("data", d)["columns"]}
    def seen():
        t = r.tree()
        return {c: sorted((k for k in sum(b.values(), []) if k in t and c in t[k]["up"]), key=lambda k: t[k]["y"]) for c in b}
    b = cards()
    ok("each card is in its column", seen() == b, seen())
    for card, to in [("c3", "c1"), ("c3", "c2"), ("c1", "Done"), ("c2", "Doing"), ("c3", "Todo"), ("c1", "Todo"), ("c4", "Done"), ("c1", "c3")]:
        b, t = cards(), r.tree()
        # By where things stand, and not by what the program says of it.
        middle = lambda k: t[k]["y"] + t[k]["h"] / 2
        column = to if to in b else next(c for c in b if to in b[c])
        # Dropped right on the middle of a card, both sides of it are right.
        least, most = (sum(middle(k) < middle(to) + d for k in b[column] if k != card) for d in (-2, 2))
        out = [json.loads(l[7:]) for l in r.ask(f"drag {card} {to}", "wait 1000") if l.startswith('event: {"event":"drop"')]
        e = out[0] if out else {}
        want = {c: [k for k in v if k != card] for c, v in b.items()}
        if e.get("on") in want:
            want[e["on"]].insert(e["index"], card)
        ok(f"{card} dropped on {to} is where it was dropped, in the file", bool(out) and cards() == want, (e, cards()))
        ok(f"after {least} to {most} others, by where they stood", card in cards()[column] and least <= cards()[column].index(card) <= most, cards()[column])
        ok("and on the screen", seen() == cards(), seen())

print("graph"); r = Run("graph"); graph(r); r.end()
print("board"); r = Run("board"); board(r); r.end()
print("both"); r = Run("both"); graph(r, "c2"); board(r)
t = r.tree()
ok("the graph went with its card", all(find(t, s["name"], "c2") for s in r.data("steps.json")["steps"]))
r.end()
print(f"{bad} failed")
sys.exit(bad > 0)
