#!/usr/bin/env python3
"""A text of several styles. Expected: placed by hand it gives the same picture, piece by piece with textWidth, which is how scripts did it before. What a link does is
our own rule. Nothing is opened, since a test only says what it would open."""
from lib import *

def fresh(code="", **more): return Test(script("stage.width = screen.width; stage.height = screen.height; stage.background = '#000'; const put = (t, more) => { stage.children = []; return stage.add(text({ id: 't', x: 100, y: 100, fontSize: 40, fill: '#fff', text: t, ...more })); };\n" + code), **more)
def js(t, code):
    out = t.ask("js " + code)
    try: return json.loads(out[-1][4:])
    except (ValueError, IndexError): return out
def same(a, b, most=40): return (abs(a - b).max(axis=2) > most).sum()
def shot(t, code): t.ask("js " + code + "; 0"); return t.shot()

# Letters stand on whole pixels. A smaller one that is placed by hand would come to stand one above the others by the fraction of its place, so it gets .6 more.
t = fresh("""const row = (...all) => { stage.children = []; let x = 100; for (const p of all) { stage.add(text({ y: 100 + (p.fontSize ? .98 * (40 - p.fontSize) + .6 : 0), x, fontSize: 40, fill: "#fff", ...p })); x += textWidth(p.text, p.fontSize ?? 40, p.fontWeight ?? 450, p.fontFamily); } };""")
a, b = shot(t, "put('one and two')"), shot(t, "put(['one ', 'and', { text: ' two' }])"); ok("pieces without a style are the plain text", same(a, b) == 0 and a.max() > 200, same(a, b))
P = "{ text: 'plain ' }, { text: 'bold', fontWeight: 800 }, { text: ' red ', fill: '#ff0000' }, { text: 'mono', fontFamily: 'mono', fontSize: 34 }, { text: ' end' }"
a, b = shot(t, f"row({P})"), shot(t, f"put([{P}])"); ok("weight, colour, size and one width, as placed by hand", same(a, b) < 60, same(a, b))
foot = [(shot(t, f"put([{{ text: 'n'{more} }}])").max(axis=2) > 200).any(axis=1).nonzero()[0].max() for more in ("", ", fontSize: 34", ", fontSize: 20", ", fontFamily: 'mono', fontSize: 34", ", fontWeight: 800")]
ok("all pieces stand on one line, whatever their size and font", len(set(foot)) == 1, foot)
red = (b[:, :, 0] > 200) & (b[:, :, 1] < 60); ok("the colour is that of its piece alone", red.sum() > 50 and red.any(axis=0).nonzero()[0].min() > 100 + js(t, "textWidth('plain ', 40)"), red.sum())
ok("textWidth takes the list", abs(js(t, f"textWidth([{P}], 40)") - js(t, f"[{P}].reduce((w, p) => w + textWidth(p.text, p.fontSize ?? 40, p.fontWeight ?? 450, p.fontFamily), 0)")) < 1)

# Wrapped: as the plain text where the letters are the same, and the height follows.
W = "'The words go on to the next line ', { text: 'at the edge of the room', fill: '#ff0000' }, ' and the rest of them follows after that.'"
plain = js(t, "textLines('The words go on to the next line at the edge of the room and the rest of them follows after that.', 40, 420)")
ok("it breaks where the plain text does", js(t, f"textLines([{W}], 40, 420)") == plain and len(plain) > 3, plain)
ok("textHeight takes the list", js(t, f"textHeight([{W}], 40, 420)") == len(plain) * 52, len(plain))
b = shot(t, f"put([{W}], {{ width: 420 }})"); rows = (b.max(axis=2) > 100).any(axis=0).nonzero()[0]; red = ((b[:, :, 0] > 200) & (b[:, :, 1] < 60)).any(axis=1).nonzero()[0]
ok("nothing stands beyond the edge", rows.max() <= 521, rows.max()); ok("a piece goes on in the next line", red.max() - red.min() > 52, (red.min(), red.max()))
b = shot(t, f"put([{W}], {{ width: 420, maxLines: 2 }})"); lit = (b.max(axis=2) > 100).any(axis=1).nonzero()[0]; ok("maxLines cuts it", lit.max() < 100 + 104, lit.max())
for align, at in (("center", 800), ("right", 1500)):
    q = f"{{ align: '{align}', x: {at} }}"; a, b = shot(t, f"put('one and two', {q})"), shot(t, f"put(['one ', {{ text: 'and' }}, ' two'], {q})"); ok(f"align {align}", same(a, b) == 0, same(a, b))

# The ground of a piece: round it and not under its neighbours, and at the start of a line it hangs out to the left.
def ground(code):
    b = shot(t, code); g = (b[:, :, 2] > 60) & (b[:, :, 0] < 60) & (b[:, :, 1] < 60); x = g.any(axis=0).nonzero()[0]; white = (b.min(axis=2) > 120).any(axis=0).nonzero()[0]
    return x, white, b
x, white, b = ground("put(['a ', { text: 'code', fontFamily: 'mono', back: '#000080' }, ' b'])")
ok("a ground reaches out on both sides", len(x) and x.min() > 100 + js(t, "textWidth('a', 40)") and 15 < x.max() - x.min() - js(t, "textWidth('code', 40, 450, 'mono')") < 22, (x.min(), x.max()) if len(x) else 0)
ok("  and the letters around it stand clear", white.min() < x.min() - 2 and white.max() > x.max() + 2, (white.min(), white.max()))
x, white, b = ground("put([{ text: 'code', fontFamily: 'mono', back: '#000080' }, ' b'])"); ok("at the start its letters stand where the line begins", 88 <= x.min() <= 93 and white.min() >= 100, (x.min(), white.min()))
ok("other scripts and signs of two units", js(t, "(put(['שלום ', { text: '👍🏽 é', back: '#000080' }, { text: ' 字', link: 'x' }, '', { text: '' }], { width: 300 }), 1)") == 1 and not t.wrong(), t.wrong())
ok("expect text finds words over two pieces", not [l for l in t.ask("js put(['one ', { text: 'and', fontWeight: 700 }, ' two']); 0", "expect text and two") if l.startswith("wrong")])
ok("nothing was wrong", not t.wrong(), t.wrong()); t.end()

# Links.
t = fresh("""const said = []; const row = stage.add(group({ id: "row" })); row.on("click", () => said.push("row"));
row.add(text({ id: "t", x: 100, y: 100, width: 420, fontSize: 40, text: ["Read ", { text: "the plan of the night", link: "https://example.org/plan" }, " or ", { text: "the file", link: "plan.md" }] }));""")
lines = js(t, "textLines(find('t').text, 40, 420)"); x1 = 100 + js(t, "textWidth('Read th', 40)")
def click(x, y): return [l for l in t.ask(f"click {x},{y}", "wait 20") if not l.startswith("event")]
out = click(x1, 126); ok("a click on a link opens it", out == ["log: opened: https://example.org/plan"] and js(t, "said") == [], out)
out = click(110, 178); ok("also in its second line", out == ["log: opened: https://example.org/plan"], (out, lines))
out = click(110, 126); ok("a click beside it is a click on what is round it", out == [] and js(t, "said") == ["row"], (out, js(t, "said")))
at = js(t, "(() => { const s = 'Read the plan of the night or the file', l = textLines(find('t').text, 40, 420), i = l.findIndex(l => l.to >= s.length); return [100 + textWidth(s.slice(l[i].from, -2), 40), 126 + i * 52]; })()")
out = click(*at); ok("what is no address is not opened, and it says so", len(out) == 1 and "nobody listens to the link plan.md" in out[0], out)
t.ask("js row.on('link', e => said.push(e.link)); 0"); out = click(*at) + click(x1, 126); ok("who listens has it for itself", out == [] and js(t, "said") == ["row", "plan.md", "https://example.org/plan"], (out, js(t, "said")))
ok("nothing was wrong with the links", not t.wrong(), t.wrong()); t.end()

# A link may come from somebody else's file, so a broken one must not end the script. And in tight lines it is hit down to the line under it.
t = fresh("put([{ text: 'broken', link: 'https:foo bar' }], { lineHeight: 1 });")
out = click(130, 126); ok("a broken address is told and not opened", len(out) == 1 and "nobody listens to the link https:foo bar" in out[0], out)
out = click(130, 147); ok("  also where its thin line is", len(out) == 1 and "https:foo bar" in out[0], out)
ok("  and the script goes on", js(t, "1 + 1") == 2 and not t.wrong(), t.wrong()); t.end()

prog = raw("""import json, sys
print(json.dumps({"width": 1600, "height": 1000, "children": [{"type": "text", "id": "t", "x": 100, "y": 100, "fontSize": 40, "text": [{"text": "a link", "link": "https://example.org"}, " and more"]}]}), flush=True)
for l in sys.stdin: pass
""", "app.py")
t = Test("run", sys.executable, prog); e = [v for v in t.events("wait 100", "click 130,126") if v["type"] in ("click", "link")]
ok("a program hears of a link", len(e) == 1 and e[0]["type"] == "link" and e[0]["id"] == "t" and e[0]["link"] == "https://example.org", e); t.end()

# A program asks how large a text is, in the words of a text node. Expected: what a script is told by textWidth and textHeight. And the letters that monitor counts with.
asks = [{"text": "Largest in work", "fontSize": 30, "fontWeight": 600}, {"text": "größe 日本 🙂", "fontSize": 24}, {"text": ["Run ", {"text": "make", "fontFamily": "mono", "fontSize": 20}], "fontSize": 40}, {"text": "lIl", "fontFamily": "mono"}, {"text": "one two three four", "fontSize": 40, "width": 200}]
letters = [{"text": chr(c), "fontSize": 100, "fontWeight": 600} for c in range(33, 127)]
prog = raw("""import json, sys
print(json.dumps({"measure": json.loads(sys.argv[1])}), flush=True)
for l in sys.stdin:
    e = json.loads(l)
    if e["type"] == "measured": open(sys.argv[2], "w").write(json.dumps(e["sizes"])); print(json.dumps({"width": 1600, "height": 1000, "children": [{"type": "text", "id": "said", "text": "all is measured"}]}), flush=True)
""", "app.py")
f = folder() / "sizes"
def sizes(what):
    f.unlink(missing_ok=True); t = Test("run", sys.executable, prog, json.dumps(what), str(f)); t.ask("wait 100"); seen = t.ask("expect text \"all is measured\""); wrong = t.wrong(); t.end()
    return json.loads(f.read_text()) if f.exists() else [], wrong, seen
got, wrong, seen = sizes(asks + letters); t = fresh("")
want = js(t, json.dumps(asks) + ".map(a => [textWidth(a.text, a.fontSize, a.fontWeight, a.fontFamily), textHeight(a.text, a.fontSize, a.width ?? 100000, a.fontWeight, a.fontFamily)])"); t.end()
ok("a program is told how wide and high a text is", len(got) == len(asks + letters) and not wrong and all(abs(g[1] - w[1]) < 0.1 and ("width" in a or abs(g[0] - w[0]) < 0.1) for a, g, w in zip(asks, got, want)), (got[:5], want, wrong))
ok("  and with a width it is broken into lines", len(got) > 4 and got[4][1] > want[0][1] * 2 and got[4][0] <= 200, got[4:5])
sys.path.insert(0, str(ROOT / "apps/monitor")); import words as counted
ok("  and the letters of monitor are as wide as it thinks", all(abs(counted.letter(l["text"]) - g[0]) <= 1 for l, g in zip(letters, got[5:])) and len(got) > 5, [(l["text"], g[0], counted.letter(l["text"])) for l, g in zip(letters, got[5:]) if abs(counted.letter(l["text"]) - g[0]) > 1])
for what, asked in (("no list", "a word"), ("a field that is none", [{"text": "a", "color": "red"}]), ("no text", [{"fontSize": 20}])):
    ok(f"told: {what}", any("measure" in w for w in sizes(asked)[1]), sizes(asked)[1])

for what, piece, *words in (("an unknown field", "{ text: 'a', color: 'red' }", 'no "color"', "back"), ("no text", "{ fill: '#fff' }", 'needs "text"'), ("a number", "5", "a piece of a text"), ("a wrong colour", "{ text: 'a', fill: 'tomatoe' }", "tomatoe"), ("a size of nothing", "{ text: 'a', fontSize: 0 }", '"fontSize"')):
    out, code = test(f"stage.add(text({{ text: ['b', {piece}] }}));", "wait 20"); ok(f"told: {what}", code == 1 and any(all(w in l for w in (*words, "app.js:1")) for l in out), out)
end()
