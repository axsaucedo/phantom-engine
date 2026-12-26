#!/usr/bin/env python3
"""textLetters: where each letter of a text stands. Expected: Unicode says what one letter is and which way it is read, and the picture says where it is."""
from lib import *

t = Test(script("stage.width = screen.width; stage.height = screen.height; stage.background = '#000'; const words = stage.add(text({ text: '', x: 100, y: 100, fontSize: 40, fill: '#fff' })); const show = s => { words.text = s; return textLetters(s, 40); };"))
def letters(s, more=""):
    out = t.ask(f"js textLetters({json.dumps(s)}, 40{more})")
    try: return json.loads(out[0][4:])
    except (ValueError, IndexError): return ok("an answer", False, out) or []

def parts(s, l):
    u = s.encode("utf-16-le")
    return [u[2 * a["from"]:2 * a["to"]].decode("utf-16-le") for a in l]

family, accent = "👨‍👩‍👧‍👦", "e" + chr(0x301)
for what, s, want in [("plain", "Tower", list("Tower")), ("a family, a flag, a skin colour and an accent are one each", f"a{family}🇩🇪👍🏽{accent}z", ["a", family, "🇩🇪", "👍🏽", accent, "z"]),
                      ("Hebrew", "שלום", list("שלום")), ("Arabic", "مرحبا", list("مرحبا")), ("mixed", "ab שלום cd", list("ab שלום cd")), ("nothing", "", []), ("two letters drawn as one", "لا fi", list("لا fi"))]:
    l = letters(s)
    ok(what, parts(s, l) == want, (l, want))
    ok("  each has a width of its own", all(a["width"] > 1 for a in l), l)
    back = [a["back"] for a in l if a["to"] - a["from"] == 1 and s.encode("utf-16-le")[2 * a["from"] + 1] in (5, 6)]
    ok("  what is read to the left says so", all(back) and sum(a["back"] for a in l) == len(back), l)
    # Without a gap and without one on the other: sorted from the left they fill the line.
    l.sort(key=lambda a: a["x"])
    ok("  they fill the line from its start to its end", not l or abs(l[0]["x"]) < 0.1 and all(abs(a["x"] + a["width"] - b["x"]) < 0.1 for a, b in zip(l, l[1:])) and abs(l[-1]["x"] + l[-1]["width"] - float(t.ask(f"js textWidth({json.dumps(s)}, 40)")[0][4:])) < 0.1, l)

l = letters("שלום"); ok("the first letter of Hebrew stands at the right", l and l[0]["x"] > l[-1]["x"], l)
l = letters("ab שלום cd"); ok("mixed: the Hebrew part runs to the left between the others", l and [i for i, _ in sorted(enumerate(l), key=lambda p: p[1]["x"])] == [0, 1, 2, 6, 5, 4, 3, 7, 8, 9], l)
ok("a space at the end has its place", len(letters("a  ")) == 3 and letters("a  ")[2]["width"] > 1)
l = letters("iW", ', 450, "mono"'); ok("letters of one width", len(l) == 2 and abs(l[0]["width"] - l[1]["width"]) < 0.1, l)

# The picture: a stroke with room on both sides is lit within its place, and a space is dark.
for s in ("lIl Il", "דדן ד דן"):
    l = json.loads(t.ask(f"js show({json.dumps(s)})")[0][4:]); t.ask("wait 50")
    row = t.shot()[90:160].max(axis=(0, 2))
    lit = [row[int(100 + a["x"]) + 1:int(100 + a["x"] + a["width"])].max() > 200 for a in l]
    ok(f"in the picture each is where it says: {s}", lit == [c != " " for c in s], (lit, l))
out = t.ask("js (() => { const a = Date.now(); textLetters('word '.repeat(400), 20); return Date.now() - a; })()")
ok("2000 letters take less than 100 ms", int(out[0][4:]) < 100, out)
ok("nothing was wrong", not t.wrong(), t.wrong())
t.end()
end()
