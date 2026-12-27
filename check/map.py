#!/usr/bin/env python3
"""lib/map.js, worked by hand and by keys. Expected: tmp/brief-parts.md, which are our own rules: all rests but for a pulse of about a second and a half, a change glides in 200 ms, a link follows its ends, and the orb is the one of home."""
from lib import *

MAP = r'''
load("ui.js"); load("''' + str(ROOT / "lib/map.js") + r'''");
on("resize", () => { stage.width = screen.width; stage.height = screen.height; });
const said = [], box = stage.add(group({ x: 30, y: 20 })), over = box.add(group({}));
const a = ui.session({ id: "a", y: 60, width: 300, name: "phantom", state: "working", size: "large", says: "Reads what the parser has written" });
const b = ui.session({ id: "b", x: 420, name: "basket", state: "blocked", age: 132, says: "May I drop the old table carts_v1? 214 rows are in it, none newer than March.", children: ["done", "working"], onChoose: n => said.push("chose " + n.name), does: n => said.push("open " + n.name) });
const c = ui.session({ id: "c", x: 420, y: 200, name: "stock", state: "idle", size: "line", onChoose: n => said.push("chose " + n.name) });
const l = ui.link(a, b, { state: "blocked" }), k = ui.link(a, c, { state: "idle" });
over.add(l, k, a, b, c);
const shop = box.add(ui.board({ id: "shop", y: 340, title: "shop", items: [{ name: "x", state: "working", parent: "y" }, { name: "y", state: "done", says: "All is well" }, { name: "p", parent: "q" }, { name: "q", parent: "p" }], onChoose: p => said.push("line " + p.name) }));
const n = box.add(ui.counts({ blocked: 2, idle: 1 }, { id: "n", x: 560, y: 360 })), m = box.add(ui.mark("working", { x: 560, y: 420 })), w = box.add(ui.waits(5, { x: 620, y: 420 }));
const end = l => l.skin.children.at(-1).children[0].d.split(",").slice(-2).map(Number);
'''
def js(t, code):
    out = [l for l in t.ask("js " + code) if l.startswith(("js:", "wrong:"))]
    return json.loads(out[0][4:]) if out and out[0].startswith("js:") and out[0] != "js: undefined" else (out or [None])[0]
def good(t, *asked):
    out = t.ask(*asked); return all(not l.startswith("wrong") for l in out) and any(l.startswith("ok") for l in out)

for size in ("70x31", "149x50", "211x61"):
    t = Test(script(MAP)); t.ask(f"size {size}", "wait 300")
    ok(f"{size}: it rests, and there is no hint", good(t, "expect rest", "expect no hints"), t.all[-4:])
    ok("  a link ends at the middle of the left side", js(t, "end(l)") == [420, 44], js(t, "end(l)"))
    js(t, "b.to({ x: 480, y: 30 }, 200) && 1"); t.ask("wait 100"); half = js(t, "[end(l), [b.x, b.y + 44]]"); t.ask("wait 300")
    ok("  and follows it on the way and at the end", max(abs(p - q) for p, q in zip(*half)) < 0.01 and 420 < half[0][0] < 480 and js(t, "end(l)") == [480, 74], (half, js(t, "end(l)")))
    js(t, "b.x = 420, b.y = 0")
    light = "a.skin.children.at(-1).children[0].children[0].glow.strength"; calm = js(t, light)
    js(t, "a.pulse(), l.pulse(), 1"); ok("  a pulse moves", good(t, "wait 100", "expect picture moves 900"), t.all[-2:])
    ok("  the light round it swells", js(t, light) > calm + 0.3, (calm, js(t, light)))
    ok("  and is over after two seconds", good(t, "wait 1100", "expect rest") and abs(js(t, light) - calm) < 0.02, (t.all[-2:], calm, js(t, light))); ok("  a link that does not work has no lights left", js(t, "l.children.slice(1).map(d => d.visible)") == [False, False])
    js(t, "c.set({ state: 'error', size: 'card', says: 'It broke' }), 1"); t.ask("wait 100")
    ok("  a change is on its way after 100 ms", 48 < js(t, "c.highNow") < 88 and js(t, "c.skin.children.length") > 1, js(t, "[c.highNow, c.skin.children.length]"))
    ok("  and there after 300", good(t, "wait 250", "expect rest") and js(t, "[c.highNow, c.skin.children.length]") == [88, 1], js(t, "[c.highNow, c.skin.children.length]"))
    t.ask("click b", "wait 300", "click c", "wait 300", "click c", "wait 300", "click b", "click b", "wait 300")
    ok("  a click chooses one alone, and a second one opens it", js(t, "[said.splice(0), b.chosen, c.chosen]") == [["chose basket", "chose stock", "chose stock", "chose basket", "open basket"], True, False], js(t, "[said, b.chosen, c.chosen]"))
    # In the order of the tree: b, c, the board. a has nothing to do and is passed over.
    t.ask("key Tab", "key Enter", "key Tab", "key Enter", "key Tab", "key ArrowDown", "key ArrowDown", "key Enter", "wait 300")
    ok("  the keys go from one to the next", js(t, "said.splice(0)") == ["open basket", "chose stock", "line y", "line x", "line x"], js(t, "said"))
    x, y = js(t, "[shop.x + 30 + 100, shop.y + 20 + 60 + 15]"); t.ask(f"click {x},{y}", "wait 300"); ok("  a click takes a line of the board", js(t, "said.splice(0)") == ["line y"], js(t, "said"))
    js(t, "n.value = { done: 7 }, m.state = 'done', w.age = 61, shop.items = shop.items.slice(0, 2), 1")
    ok("  a sign of another state turns in", js(t, "m.skin.children.at(-1).children[0].rotation === 0 && !!m.skin.children.at(-1).children[0].animate") is True)
    ok("  counts, ages and lines change", good(t, "wait 300", 'expect text "7"', 'expect text "1 h 1 min"', "expect rest") and js(t, "shop.h") == 192, t.all[-4:])
    js(t, "l.remove(), b.links.size") ; ok("  a link that is taken away is forgotten", js(t, "[a.links.size, b.links.size]") == [1, 0], js(t, "[a.links.size, b.links.size]"))
    js(t, "a.alive = true, 1"); ok("  one that is alive goes on", good(t, "wait 5000", "expect picture moves 500") and "ok: rest" not in t.ask("expect rest"))
    t.all = [l for l in t.all if "expected rest" not in l]
    js(t, "a.alive = false, 1"); ok("  until it is not", good(t, "wait 1500", "expect rest"))
    js(t, "a.alive = true, a.remove(), 1"); ok("  or is taken off the stage", good(t, "wait 300", "expect rest")); ok("  nothing was wrong", not t.wrong(), t.wrong()); t.end()

ORB = 'load("ui.js"); load("' + str(ROOT / "lib/map.js") + '"); const o = stage.add(ui.orb({ id: "o", state: "idle", says: "Hello" }));'
t = Test(script(ORB)); t.ask("wait 300")
# The engine asks for pictures for as long as a shader is in sight, so here only the picture can be held to rest.
ok("the orb stands still", good(t, "expect picture still 500"))
for mood in ("working", "blocked", "asking", "error", "done", "idle"):
    js(t, f"o.state = '{mood}'"); moves = good(t, "expect picture moves 100", "wait 300"); js(t, "o.pulse()")
    ok(f"  {mood}: it glides there, turns in a pulse and stands again", moves and good(t, "wait 100", "expect picture moves 300", "wait 2000", "expect picture still 500"), t.all[-3:])
t.end()
code = lambda f: re.search(r"const ORB = `(.*?)`;", (ROOT / f).read_text(), re.S)[1]
ok("its shader is the one of home", code("lib/map.js") == code("apps/home/orb.glsl.js"))

t = Test(str(ROOT / "apps/gallery/gallery.js")); t.ask("size 149x50", "wait 300"); js(t, "turn('A map')"); t.ask("wait 300")
ok("the map of the gallery rests", good(t, "expect rest", "expect no hints"), t.all[-3:])
t.ask("click map-shop", "wait 200"); ok("a click lights up one and its links", js(t, "find('map-shop').chosen") is True and good(t, "expect picture moves 300", "wait 2000", "expect rest"), t.all[-3:])
was = js(t, "find('map-counts').value"); t.ask("click news", "wait 2500"); ok("something happens, the counts follow, and it rests", js(t, "find('map-counts').value") != was and good(t, "expect rest", "expect no hints"), js(t, "find('map-counts').value"))
for page, clicks in (("Session", ["one-session", "pulse", "larger"]), ("Link", ["next", "pulse"]), ("Board", ["next", "shop"]), ("Mark and age", ["next", "later"]), ("Counts", ["next", "ends"])):
    js(t, f"turn('{page}')"); t.ask("wait 300"); good_all = all(good(t, f"click {c}", "expect picture moves 150", "wait 2500", "expect rest") for c in clicks); ok(f"  {page}: what lives there does", good_all, t.all[-4:])
js(t, "turn('Link')"); t.ask("wait 300", "drag held 760,740", "wait 300"); ok("a session can be dragged, and its link goes with it", js(t, "(() => { const b = find('held'), l = [...b.links][0], d = l.skin.children[0].children[0].d.split(',').slice(-2).map(Number); return Math.abs(d[0] - b.x) + Math.abs(d[1] - b.y - b.h / 2); })()") < 0.01, t.all[-3:])
ok("nothing was wrong there", not t.wrong(), t.wrong()); t.end()
end()
