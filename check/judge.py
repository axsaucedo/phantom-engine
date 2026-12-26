#!/usr/bin/env python3
"""What an agent judges its work with. Expected: the scenes are made with known faults, or without any, so the answers are ours by construction."""
from lib import *
from PIL import Image
import json, shutil

def look(code, name="app.js"):
    f = script(code, name)
    out = str(pathlib.Path(f).parent / "look.png")
    r = subprocess.run([E2D, "look", "--out", out, f], capture_output=True, text=True, timeout=240)
    return r.stdout.split("\n"), out, r.returncode

# Each fault, and the words that name it with the id of its node.
FAULTS = {
    "too small to read": ("tiny", 'stage.add(text({ id: "tiny", x: 100, y: 300, text: "nobody can read this", fontSize: 9 }));'),
    "runs out of the box under it": ("long", 'stage.add(rect({ x: 100, y: 100, width: 300, height: 90, fill: "#211339" })); stage.add(text({ id: "long", x: 120, y: 120, text: "much too long for its little card", fontSize: 30 }));'),
    "is hard to tell from its ground": ("dim", 'stage.add(text({ id: "dim", x: 100, y: 360, text: "purple on purple", fontSize: 30, fill: "#1a0f2e" }));'),
    "stand on each other": ("first", 'stage.add(text({ id: "first", x: 700, y: 300, text: "first words", fontSize: 40 })); stage.add(text({ x: 760, y: 312, text: "second words", fontSize: 40 }));'),
    "runs out of the picture": ("off", 'stage.add(text({ id: "off", x: 1450, y: 600, text: "leaves at the right", fontSize: 40 }));'),
    "is cut off by the group": ("cut", 'stage.add(group({ x: 100, y: 100, width: 200, height: 80, clip: true }, [text({ id: "cut", text: "longer than the group is", fontSize: 40 })]));'),
    "can never be hit": ("under", 'stage.add(circle({ id: "under", x: 1200, y: 800, r: 40 })).on("click", () => {}); stage.add(rect({ x: 1100, y: 700, width: 200, height: 200, fill: "#130a22" })).on("click", () => {});'),
}
for words, (id, code) in FAULTS.items():
    out, _, _ = look(code)
    hints = [l for l in out if l.startswith("hint: ")]
    ok(f"look says of {id} that it {words}", any(words in h and id in h for h in hints), out)
    ok("  and says it once, and nothing else", len(hints) == 1, hints)

CLEAN = '''stage.add(rect({ id: "card", x: 100, y: 100, width: 700, height: 200, radius: 20, fill: "#211339" })); stage.add(text({ x: 140, y: 150, text: "A card with its title", fontSize: 44 }));
stage.add(rect({ id: "button", x: 900, y: 100, width: 300, height: 100, radius: 20, fill: "#a870ff" })).on("click", () => {}); stage.add(text({ x: 1050, y: 125, text: "Go", fontSize: 40, align: "center", fill: "#0d0718" }));'''
out, picture, code = look(CLEAN)
ok("a clean scene has no hints, is at rest and ends with 0", "hints: none" in out and any("at rest" in l for l in out) and code == 0, out)
ok("  its picture has six parts in 1500 pixels", Image.open(picture).size[0] == 1500, Image.open(picture).size)
ok("  and all is said in at most 8 lines", len([l for l in out if l]) <= 8, out)
out, _, _ = look(CLEAN + "onFrame(() => {});")
ok("who asks for frames and moves nothing is told", any("though nothing in them moves" in l for l in out), out)
out, _, code = look("stage.add(rect({ widht: 3 }));")
ok("a mistake is wrong, with its line, and does not end with 0", any(l.startswith("wrong") and ":1" in l for l in out) and code != 0, (code, out))

VEIL = CLEAN + '''const layer = stage.add(group({}, [rect({ id: "veil", width: 1600, height: 1000, fill: "#0d0718cc" }), rect({ id: "big", x: 90, y: 90, width: 1300, height: 700, radius: 20, fill: "#211339" }), text({ id: "large", x: 150, y: 152, text: "The large view", fontSize: 60 })])); layer.on("click", () => {});'''
out, _, _ = look(VEIL)
ok("a large view over the rest has no hints for what it covers", "hints: none" in out, out)
CARD = '''stage.add(rect({ x: 300, y: 300, width: 200, height: 60, fill: "#1f5f9e" })); stage.add(rect({ width: 1600, height: 1000, fill: "#0d0718", alpha: 0.72 }));
stage.add(group({ x: 200, y: 200 }, [rect({ width: 900, height: 400, fill: "#1a0f30" }), text({ x: 120, y: 110, text: "a text on the card, over the block that the card hides", fontSize: 32 })]));'''
out, _, _ = look(CARD)
ok("a block that a card hides is no box for the text on the card", "hints: none" in out, out)
TIP = 'stage.add(text({ x: 100, y: 100, text: "a long name in the list", fontSize: 32 })); stage.add(group({ x: 250, y: 90 }, [rect({ width: 300, height: 60, radius: 10, fill: "#211339" }), text({ x: 16, y: 10, text: "what it is", fontSize: 32 })]));'
out, _, _ = look(TIP)
ok("a tip that lies over half of a name is no text on a text", "hints: none" in out, out)
GLOW = 'stage.add(text({ id: "title", x: 200, y: 200, text: "A title that glows", fontSize: 60, fontWeight: 650, fill: "#f1eaff", glow: { size: 14, color: "#a870ff", strength: 1 } })); stage.add(text({ id: "bright", x: 200, y: 400, text: "and one in its own light", fontSize: 40, fill: "#a870ff", glow: 20 }));'
out, _, _ = look(GLOW)
ok("the glow of a text is not its ground", "hints: none" in out, out)
out, _, _ = look('stage.add(text({ id: "dim", x: 200, y: 200, text: "dark on dark, with a dark light", fontSize: 40, fill: "#1a0f2e", glow: { size: 14, color: "#1a0f2e", strength: 1 } })); stage.add(rect({ x: 180, y: 380, width: 800, height: 120, fill: "#f1eaff" })); stage.add(text({ id: "pale", x: 200, y: 400, text: "pale on pale, and it glows", fontSize: 40, fill: "#ffffff", glow: { size: 10, color: "#ffffff" } }));')
ok("  and one that is hard to read is still told, also when it glows", all(any(w in l and "hard to tell" in l for l in out) for w in ("dim", "pale")), out)
LIST = 'const list = stage.add(group({ x: 100, y: 100, width: 600, height: 200, clip: true })); for (let i = 0; i < 9; i++) list.add(text({ y: 20 + i * 50, text: "line number " + i, fontSize: 30 })); list.add(text({ y: 100, width: 500, text: "a long story ".repeat(200), fontSize: 30, fill: "#f1eaff", visible: false })); stage.add(text({ x: 100, y: 320, text: "what stands below the list", fontSize: 30 }));'
CUT = 'stage.width = 800; stage.height = 600; stage.add(rect({ x: 100, y: 100, width: 600, height: 200, fill: "#1c1030" })); const l = stage.add(group({ x: 100, y: 100, width: 600, height: 200, clip: true })); l.add(text({ x: 10, y: 176, text: "line number", fontSize: 30 }));'
out = subprocess.run([E2D, "test", script(CUT)], input="hints\n", capture_output=True, text=True, timeout=60).stdout
ok("a line that a scrolled list cuts in half does not run out of its box", "hints: none" in out, out[-300:])
out, _, _ = look(LIST)
ok("a list that is cut off below lies on nothing", "hints: none" in out, out)
r = subprocess.run([E2D, "look", script(CLEAN), "--out", "x.png"], capture_output=True, text=True, timeout=60)
ok("--out behind the file is refused, and not passed by", r.returncode == 2 and "before the file" in r.stderr, r)

t = Test(script('''const long = "One title that is far too long for a card of this width, whatever its height may be";
stage.add(text({ id: "one", x: 100, y: 100, width: 300, maxLines: 1, text: long, fontSize: 30 })); stage.add(text({ id: "two", x: 500, y: 100, width: 300, maxLines: 2, text: long, fontSize: 30 })); stage.add(text({ id: "all", x: 900, y: 100, width: 300, text: long, fontSize: 30 }));
console.log("tall", textHeight(long, 30, 300), textHeight("a", 30, 300));'''))
out = t.ask("find text")
tall = {l.split()[1]: [float(v) for v in l.split(" to ")[1].split(" on ")[0].split(",")] for l in out if l.startswith("text ")}
ok("maxLines: one line, two lines, and all of it, within the width", abs(tall["one"][1] - 139) < 2 and abs(tall["two"][1] - 178) < 2 and tall["all"][1] > 217 and tall["one"][0] <= 401, tall)
said = [l for l in t.all if "tall" in l][0].split()
ok("  and textHeight says the same as the picture has", abs(float(said[-2]) + 100 - tall["all"][1]) < 2 and abs(float(said[-1]) - 39) < 1, (said, tall))
t.end()

APP = '''const n = stage.add(text({ id: "n", x: 100, y: 100, text: "none", fontSize: 40 }));
const b = stage.add(rect({ id: "b", x: 100, y: 300, width: 200, height: 100, fill: "#a870ff" }));
b.on("click", () => b.to({ x: 600 }, 200));
onFile("data.json", s => { n.text = s ? "count " + JSON.parse(s).list[0].count : "no file"; });
on("resize", e => { n.y = e.cols; });'''
at = folder()
f = script(APP, at=at)
(at / "data.json").write_text('{"list": [{"count": 3}], "other": 1}')
t = Test(script("on('key', e => console.log(e.key, e.shift));"))
said = [l for l in t.ask("key Enter", "key ArrowUp", "key a", "key A", "key Shift+Tab") if l.startswith("log")]
ok("keys have shift only where it is held", said == ["log: Enter false", "log: ArrowUp false", "log: a false", "log: A true", "log: Tab true"], said)
t.end()
t = Test(f, cwd=at)
def good(what, *commands):
    out = t.ask(*commands)
    ok(what, not any(l.startswith("wrong") for l in out) and sum(l.startswith("ok: ") for l in out) == sum(c.startswith("expect") for c in commands), out)
def not_so(what, words, *commands):
    out = t.ask(*commands)
    ok(what, any(l.startswith("wrong") and words in l for l in out), out)
good("expect: what is there", "expect b", "expect no c", 'expect text "count 3"', "expect no text nothing", "expect b width 200", "expect b fill #a870ff", "expect b at 100,300", "expect rest", "expect picture still 500")
good("a click moves it, and it stands at the end", "click b", "expect b moves 100", "wait 300", "expect b at 600,300 1", "expect b still 300")
good("a value of a file is changed on the way", "set data.json list.0.count 7", "wait 1500", 'expect text "count 7"')
ok("  and the rest of the file is as it was", json.loads((at / "data.json").read_text()) == {"list": [{"count": 7}], "other": 1}, (at / "data.json").read_text())
good("a whole object is set, with its quotes", 'set data.json list.0 {"count": 8, "name": "a b"}', "wait 1500", 'expect text "count 8"')
good("  and a file is written with its quotes", 'write data.json {"list": [{"count": 7}], "other": 1}', "wait 1500", 'expect text "count 7"')
good("another pane is told to the application", "size 100x31", "wait 100", "expect n y 100", "size 60x41", "wait 100", "expect n y 60")
not_so("expect says what is there instead: a text", "count 7", 'expect text "count 8"')
not_so("  a field", "width is 200", "expect b width 300")
not_so("  a place", "600.0,300.0", "expect b at 0,0")
not_so("  an id, with those that there are", "n b", "expect d")
not_so("  motion", "0.0 pixels", "expect b moves 200")
not_so("a command that is none is told what there is", "expect", "frobnicate")
not_so("a list that is shorter", "the list has 1", "set data.json list.4.count 7")
not_so("a size that is none", "in cells", "size big")
not_so("a pane larger than any screen", "larger", "size 100000x100000")
out = t.ask("click b", "changes 400")
ok("changes: nothing, for b is there already", any("0 nodes, and nothing" in l for l in out), out)
out = t.ask("set data.json list.0.count 9", "changes 1500")
ok("changes names the node, what it was and what it is", any("n" in l and '"count 7" -> "count 9"' in l for l in out), out)
out = t.ask("find count", "find rect")
ok("find finds by text and by type", any(" n " in l for l in out) and any("rect b" in l for l in out), out)
for c in ("sheet s.png 0 100", "sizes z.png", "zoom b o.png"):
    out = t.ask(c)
    file = at / c.split()[1 if c[0] == "s" else 2]
    ok(f"{c}: a picture", file.exists() and Image.open(file).size[0] >= 480, out)
t.end()
end()
