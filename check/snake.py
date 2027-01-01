#!/usr/bin/env python3
"""The snake from outside: snake.test plays it, and in a terminal of our own it is quit and comes back. Expected: our own rules in apps/snake/README.md."""
from lib import *

APP = ROOT / "apps/snake"
d = folder(); save = d / "save.json"
r = subprocess.run([E2D, "test", APP / "snake.js", "--alone", "--seed", "5", "--save", save], stdin=open(APP / "snake.test"), capture_output=True, text=True, timeout=120)
said, asked = r.stdout.split("\n"), (APP / "snake.test").read_text().count("\njs ")
ok("snake.test", r.returncode == 0 and not [l for l in said if l.startswith("wrong")], [l for l in said if l.startswith("wrong")] or r.stdout[-300:] + r.stderr[-300:])
ok(f"  and all {asked} that it asked are so", asked and said.count("js: true") == asked, [l for l in said if l.startswith("js")])

# The first seconds, picture by picture, for each length that a snake begins or soon has. Nothing of the body is in front of the head, and what lies on or under it moves with it and not by whole cells.
SEEN = """js (() => { const ends = p => { const n = p.d.replace(/[MQ]/g, " ").trim().split(/[ ,]+/).map(Number); return [n[0], n.at(-2)]; }, at = headAt()[0], on = pieces.filter(p => p.visible);
  return [Math.max(...on.map(p => ends(p)[1])) - at, ...[light, shade, shine].map(p => at - ends(p)[0]), Object.fromEntries(on.map(p => [ends(p)[1].toFixed(2), p.stroke]))]; })()""".replace("\n", "")
for long in (5, 6, 7, 12):
    t = Test(APP / "snake.js", "--alone", "--seed", "5", "--save", d / f"{long}.json"); t.ask("wait 200", f"js g.body = Array.from({{ length: {long} }}, (_, i) => [{long} + 2 - i, 5]), g.berry = [1, 1], 1", "key ArrowRight", "wait 120")
    rows = [json.loads(l[4:]) for _ in range(30) for l in t.ask("wait 16", SEEN) if l.startswith("js: ")]; t.end()
    ahead, spans, hues = max(r[0] for r in rows), [max(r[i] for r in rows) - min(r[i] for r in rows) for i in (1, 2, 3)], [r[4] for r in rows]
    ok(f"a snake of {long}: no piece of the body is in front of the head", len(rows) == 30 and ahead < 0.02, ahead)
    ok("  its light, shadow and shine keep their length", max(spans) < 0.05, spans)
    # The pieces lie still on the ground while the snake runs through them, so the same place has nearly the same colour in the next picture: 17 is a third of a cell and the way of one picture.
    jump = max(abs(int(a[x][k:k + 2], 16) - int(b[x][k:k + 2], 16)) for a, b in zip(hues, hues[1:]) for x in a if x in b for k in (1, 3, 5))
    ok("  and no place of it jumps to another colour", jump < 20, jump)

# The shadow, seen in the picture itself on a green ground: beside a body that runs up it is as narrow at the thin places as at the thick ones, where it is 0.05 of a cell.
def patches(long):
    """How far the shadow stands out on the wider side, in cells, at each tenth of a cell from the head to the tail."""
    t = Test(APP / "snake.js", "--alone", "--seed", "5", "--save", d / f"shadow-{long}.json")
    said = t.ask("size 60x25", "wait 200", f"js g.cols = 17, g.rows = 12, g.body = Array.from({{ length: {long} }}, (_, i) => [8, 2 + i]), g.way = [0, -1], g.berry = [1, 10], ground.visible = false, light.alpha = 0, stage.background = '#00ff00', says.text = '', plate.visible = false, layout(), [field.x, field.y, k]", "wait 300")
    x, y, k = json.loads([l for l in said if l.startswith("js: ")][0][4:]); a = t.shot(); t.end(); out = []
    for i in range(int((long - 1.3) * 10)):
        row = a[round(y + (3.0 + i / 10) * k), round(x + 7.6 * k):round(x + 9.4 * k)]; body = [j for j, p in enumerate(row) if max(p[0], p[2]) > 120]; dark = [j for j, p in enumerate(row) if p.max() < 90]
        if body: out.append(max(sum(j < body[0] for j in dark), sum(j > body[-1] for j in dark)) / k)
    return out
for long in (5, 6, 9):
    out = patches(long); ok(f"a snake of {long} has no black patches beside it", len(out) > 30 and max(out) < 0.08, [round(v, 2) for v in out])

t = Test(APP / "snake.js", "--alone", "--seed", "5", "--save", d / "card.json"); t.ask("wait 300", "key ArrowRight")
seen = [json.loads(l[4:]) for _ in range(12) for l in t.ask("wait 16", "js [plate.alpha, says.text]") if l.startswith("js: ")]; t.end()
ok("the card is gone in a tenth of a second, and is never seen empty", seen[5][0] == 0 and all(a == 0 or s for a, s in seen), seen)

# What was eaten runs through the body as a knot: towards the tail on the ground too, never wider than the body where it bends, smaller towards the tail, and gone while the body is still thick.
KNOT = """js (() => { const n = knots.children[0], h = headAt(); if (!n || !n.visible) return [g.score, null, h[0], h[1], 0, 0]; const p = n.children?.at(-1), v = p && p.d.replace(/[MQ]/g, " ").trim().split(/[ ,]+/).map(Number);
  return [g.score, p ? p.strokeWidth : 2 * n.r, h[0], h[1], p ? (v[0] + v.at(-2)) / 2 : n.x, p ? (v[1] + v.at(-1)) / 2 : n.y]; })()""".replace("\n", "")
def knot(body, way, berry, frames):
    f = d / "knot.json"; f.write_text(json.dumps({"best": 9, "game": {"cols": 30, "rows": 14, "body": body, "way": way, "score": 5, "grow": 0, "berry": berry, "spark": None, "eaten": 1}}))
    t = Test(APP / "snake.js", "--alone", "--seed", "5", "--save", f); t.ask("wait 200", 'js mode = "ready", 1', "key " + ("ArrowUp" if way[1] else "ArrowRight"))
    rows = [json.loads(l[4:]) for _ in range(frames) for l in t.ask("wait 16", KNOT) if l.startswith("js: ")]; t.end(); return [r for r in rows if r[0] == 6]
rows = knot([[13 - i, 7] for i in range(13)], [1, 0], [14, 7], 130); there = [r for r in rows if r[1]]; x = [r[4] for r in there][6:]; tail = there[-1][2] - 14
ok("a knot runs to the tail while the snake runs on", len(x) > 30 and x[0] - x[-1] > 1 and all(b < a for a, b in zip(x, x[1:])), x)
wide = [r[1] for r in there]; top = wide.index(max(wide))
ok("  it gets smaller, and is gone before the body gets thinner", 0.9 < max(wide) <= 1 and wide[-1] < 0.79 and all(b <= a for a, b in zip(wide[top:], wide[top + 1:])) and there[-1][4] - tail > 3.6 and rows[-1][1] is None, (max(wide), wide[-1], there[-1][4] - tail))
# It eats on its way to the right, and the body bends twice behind it.
rows = knot([[9, 7], [8, 7], *[[8, y] for y in range(8, 12)], *[[x, 11] for x in range(7, 0, -1)], *[[1, y] for y in range(10, 2, -1)]], [1, 0], [10, 7], 130)
bends = [r for r in rows if r[1] and abs(r[4] - 8.5) < 0.5 and abs(r[5] - 7.5) < 0.5]; long = [r for r in rows if r[1] and abs(r[4] - 8.5) < 0.1 and 9 < r[5] < 10]
ok("  in a turn it stays inside the body", max([r[1] for r in rows if r[1]]) > 0.9 and all(r[1] <= 0.77 for r in bends), [r[1] for r in bends])
ok("  and is seen again behind it", max([r[1] for r in long] or [0]) > 0.85, [r[1] for r in rows])

# Each arrow begins. For the one to the left nothing has moved yet, so the snake lies the other way round, and its head is where it was.
for key, way in (("ArrowLeft", [-1, 0]), ("h", [-1, 0]), ("a", [-1, 0]), ("ArrowUp", [0, -1]), ("ArrowDown", [0, 1]), ("ArrowRight", [1, 0])):
    (d / "begins.json").unlink(missing_ok=True); t = Test(APP / "snake.js", "--alone", "--seed", "5", "--save", d / "begins.json")
    was, now, then = [json.loads(l[4:]) for l in t.ask("size 60x25", "wait 300", "js [mode, g.way, headAt(), g.body.length]", f"key {key}", "wait 16", "js [mode, g.way, headAt(), g.body.length]", "wait 600", "js [mode, g.way, headAt(), g.body.length]") if l.startswith("js: ")]; t.end()
    ok(f"{key} begins", now[:2] == then[:2] == ["play", way] and now[3] == 5 and max(abs(a - b) for a, b in zip(was[2], now[2])) < 0.3 and sum((b - a) * w for a, b, w in zip(was[2], then[2], way)) > 1.5, (was, now, then))

# The card hides nothing: neither what is drawn of the snake nor what is to be eaten, in every size of a pane. A body is 0.43 of a cell to each side of its middle, a head 0.52 and a berry 0.4.
HIDDEN = """js (() => { const r = plate.children[0], s = plate.scale, on = (c, by) => { const x = field.x + (c[0] + 0.5) * k, y = field.y + (c[1] + 0.5) * k; return x + by * k > plate.x + r.x * s && x - by * k < plate.x + (r.x + r.width) * s && y + by * k > plate.y + r.y * s && y - by * k < plate.y + (r.y + r.height) * s; };
  return [says.text, plate.alpha, g.body.filter(c => on(c, 0.43)).length, [g.body[0], g.berry, g.spark].filter(c => c && on(c, 0.52)).length, r.width * s <= stage.width]; })()""".replace("\n", "")
SIZES = ("60x25", "60x41", "100x31", "105x45", "211x61")
def hidden(text, seed, size, *more):
    f = d / "hidden.json"; f.unlink(missing_ok=True)
    if text: f.write_text(text)
    t = Test(APP / "snake.js", "--alone", "--seed", seed, "--save", f); a = json.loads(t.ask(f"size {size}", *more, "wait 300", HIDDEN)[-1][4:]); t.end(); return a
def winds(cols, rows, long, every):
    """A made snake that goes to and fro in every so manieth row, as one looks after a long game."""
    body, x, y, by = [], 1, rows - 2, 1
    while len(body) < long:
        body.append([x, y])
        if (x == cols - 2 and by > 0) or (x == 1 and by < 0):
            for _ in range(every): y -= 1; body.append([x, y])
            by = -by
        x += by
    return json.dumps({"best": 30, "game": {"cols": cols, "rows": rows, "body": body[:long][::-1], "way": [body[long - 1][i] - body[long - 2][i] for i in (0, 1)], "score": 20, "grow": 0, "berry": [cols // 2, 1], "spark": None, "eaten": 20}})
for what, rows in (("the first picture", [hidden(None, s, z) for s in "123" for z in SIZES]), ("a pause", [hidden(None, s, z, "key ArrowUp", "wait 500", "key Space") for s in "12" for z in SIZES]), ("a game that comes back", [hidden(winds(17, 13, 40, 5), "1", z) for z in SIZES])):
    ok(f"the card hides nothing: {what}", all(r[0] and r[1] == 1 and r[2:] == [0, 0, True] for r in rows), rows)
rows = [hidden(winds(17, 13, 80, 2), "1", z) for z in SIZES]
ok("  and where a long body leaves no room, still not the head and the berry", all(r[3] == 0 and r[4] for r in rows), rows)
ok("  and it goes below the field if the pane has room there", rows[1][2] == 0, rows[1])

save.unlink(missing_ok=True)
def start(*more): p = Pane(APP / "snake.js", "--alone", "--seed", "5", "--save", save, *more, cols=105, rows=46, cell=(16, 33)); p.go(8, b"\x1b_Ga=T"); p.go(0.5); return p
full = calm()
p = start(); n = len(p.times); p.go(3); ok("before the first key nothing is drawn", len(p.times) == n, len(p.times) - n)
p.type("l"); n = len(p.times); p.go(2); ok(f"then {(len(p.times) - n) / 2:.0f} pictures a second", (len(p.times) - n) / 2 > 30, full + str(len(p.times) - n))
p.type("j"); p.go(0.6); p.type("q"); ok("q ends it", p.gone() and p.code == 0, p.code); p.kill()
o = json.loads(save.read_text())["game"]
ok("  and the game is kept", o and len(o["body"]) == 5 and o["way"] == [0, 1], o)
def left(text=None):
    if text is not None: save.write_text(text)
    t = Test(APP / "snake.js", "--alone", "--save", save); a = json.loads(t.ask("js [mode, g.body, g.way, g.score]")[-1][4:]); t.end(); return a
a = left(); ok("it comes back paused, where it was", a[0] == "pause" and a[1] == o["body"] and a[2] == o["way"], (a, o))
p = start(); p.go(1); n = len(p.times); p.go(2); ok("  and rests until a key", len(p.times) == n, len(p.times) - n); p.type("\x03"); p.gone(); p.kill()
for what, text in (("half a file", '{"best": 3, "game": {"co'), ("no game", '{"best": 7, "game": null}'), ("a snake in two parts", json.dumps({"best": 3, "game": {**o, "body": [[1, 1], [2, 1], [9, 9]]}})), ("a snake outside", json.dumps({"best": 3, "game": {**o, "body": [[-1, 1], [0, 1], [1, 1]]}})), ("not JSON at all", "snake")):
    a = left(text); ok(f"after {what} a new game waits", a[0] == "ready" and len(a[1]) == 5, a)
two = [Test(APP / "snake.js", "--alone", "--save", d / "two.json") for _ in range(2)]
for t in two: t.ask("wait 200")
for t, best in zip(two, (50, 7)): t.ask(f"js best = {best}, store(), 1")
for t in two: t.end()
best = json.loads((d / "two.json").read_text())["best"]; ok("of 2 snakes at once the better best stays", best == 50, best)
# One that only looked writes nothing over the game that the other one played meanwhile, whether it had found a game or not
for what in ("a game that was only opened", "a snake that had not begun"):
    f = d / "looks.json"; f.unlink(missing_ok=True); new = lambda: Test(APP / "snake.js", "--alone", "--save", f); go = ["key ArrowRight", "wait 500", "js g.score += 3, 1", "key q"]
    if "opened" in what: t = new(); t.ask("wait 200", *go); t.end()
    looks = new(); looks.ask("wait 200"); plays = new(); plays.ask("wait 200", "key Space", "wait 1100", *go); plays.end(); theirs = f.read_text()
    looks.ask("key q"); looks.end(); ok(f"  and {what} leaves the other's alone", json.loads(theirs)["game"] and f.read_text() == theirs, (theirs[-60:], f.read_text()[-60:]))
# A save that failed is tried again at q, here in a folder that comes only after the pause. And one that nobody played leaves even a file alone that it cannot read, since another one may just be writing it
f = d / "later/save.json"; t = Test(APP / "snake.js", "--alone", "--save", f); foot = t.ask("wait 200", "key ArrowRight", "wait 500", "js g.score += 3, 1", "key Space", "js stage.foot")[-1]
f.parent.mkdir(); t.ask("key q"); t.end(); a = json.loads(f.read_text()) if f.exists() else None; ok("a game that could not be kept is kept at q, once it can be", "cannot be kept" in foot and a and a["game"] and a["game"]["score"] >= 3, (foot, a))
f = d / "half.json"; f.unlink(missing_ok=True); t = Test(APP / "snake.js", "--alone", "--save", f); t.ask("wait 200"); f.write_text('{"best": 3, "ga'); t.ask("key q"); t.end(); ok("  and a snake that had not begun leaves half a file alone", f.read_text() == '{"best": 3, "ga', f.read_text())
# A limit on the size of a file stands in for a full disk. What was kept before stays then, also behind a link, and nothing is left beside it.
import resource
def full(): signal.signal(signal.SIGXFSZ, signal.SIG_IGN); resource.setrlimit(resource.RLIMIT_FSIZE, (0, 0))
at = folder(); f = at / "real.json"; f.write_text('{"best": 50, "game": null}'); (at / "save.json").symlink_to(f); play = "wait 200\nkey ArrowRight\nwait 500\njs g.score += 3, 1\nkey Space\njs stage.foot\n"
said = lambda **more: subprocess.run([E2D, "test", APP / "snake.js", "--alone", "--save", at / "save.json"], input=play, capture_output=True, text=True, timeout=120, **more).stdout
out = said(preexec_fn=full); ok("with a full disk the best and the game from before stay", "cannot be kept" in out and f.read_text() == '{"best": 50, "game": null}', (out[-200:], f.read_text()))
# A killed run can have left its half file, here as a link to somebody else's. The number in its name is that of the program.
other = at / "other"; other.write_text("theirs"); f.chmod(0o600)
said(preexec_fn=lambda: (at / f".real.json.{os.getpid()}").symlink_to(other)); a = json.loads(f.read_text())
ok("  and with room again it is kept through the link", a["best"] == 50 and a["game"] and (at / "save.json").is_symlink(), a)
ok("  only its owner can read it as before, and what a killed run left is gone and not written through", f.stat().st_mode & 0o777 == 0o600 and other.read_text() == "theirs" and len(list(at.iterdir())) == 3, (oct(f.stat().st_mode), list(at.iterdir())))
end()
