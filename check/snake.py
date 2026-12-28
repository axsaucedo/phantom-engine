#!/usr/bin/env python3
"""The snake from outside: snake.test plays it, and in a terminal of our own it is quit and comes back. Expected: our own rules in apps/snake/README.md."""
from lib import *

APP = ROOT / "apps/snake"
d = folder(); save = d / "save.json"
r = subprocess.run([E2D, "test", APP / "snake.js", "--alone", "--seed", "5", "--save", save], stdin=open(APP / "snake.test"), capture_output=True, text=True, timeout=120)
said, asked = r.stdout.split("\n"), (APP / "snake.test").read_text().count("\njs ")
ok("snake.test", r.returncode == 0 and not [l for l in said if l.startswith("wrong")], [l for l in said if l.startswith("wrong")] or r.stdout[-300:] + r.stderr[-300:])
ok(f"  and all {asked} that it asked are so", said.count("js: true") == asked, [l for l in said if l.startswith("js")])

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

t = Test(APP / "snake.js", "--alone", "--seed", "5", "--save", d / "card.json"); t.ask("wait 300", "key ArrowRight")
seen = [json.loads(l[4:]) for _ in range(12) for l in t.ask("wait 16", "js [plate.alpha, says.text]") if l.startswith("js: ")]; t.end()
ok("the card is gone in a tenth of a second, and is never seen empty", seen[5][0] == 0 and all(a == 0 or s for a, s in seen), seen)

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
end()
