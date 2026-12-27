#!/usr/bin/env python3
"""textLines: where a text that wraps breaks. Expected: the picture says it. The parts, each drawn as a line of its own, give the picture of the whole text."""
from lib import *

t = Test(script("""stage.width = screen.width; stage.height = screen.height; stage.background = "#000"; const at = { x: 60, y: 40, fontSize: 30, fill: "#fff" };
const one = s => { stage.children = []; stage.add(text({ ...at, text: s, width: 500 })); };
const parts = s => { stage.children = []; textLines(s, 30, 500).forEach((l, i) => stage.add(text({ ...at, y: at.y + i * 39, text: s.slice(l.from, l.to) }))); };"""))
LONG = "The board keeps what the owner has begun to write, and the words go to the next line at the edge. "
for what, s, rows in (("words", LONG * 2, None), ("line breaks", "one\ntwo and more of it, so much that it goes to the next line\n\nfour", None), ("a line break at the end", "one\n", 2),
                      ("signs of two units", "👍🏽 " * 30 + "end", None), ("no spaces", "字" * 60, None), ("a word longer than a line", "/a/very/long/path/" + "x" * 80, None), ("nothing", "", 1), ("one line", "short", 1)):
    q = json.dumps(s); l = json.loads(t.ask(f"js textLines({q}, 30, 500)")[0][4:]); u = s.encode("utf-16-le"); cut = lambda a, b: u[2 * a:2 * b].decode("utf-16-le")
    ok(f"{what}: nothing is lost but line breaks", l[0]["from"] == 0 and l[-1]["to"] == len(u) // 2 and all(cut(a["to"], b["from"]) in ("", "\n") for a, b in zip(l, l[1:])), l)
    ok("  as many lines as textHeight has", len(l) == (rows or round(float(t.ask(f"js textHeight({q}, 30, 500)")[0][4:]) / 39)), l)
    ok("  none is wider than the room", all(a["width"] <= 500.5 for a in l), l)
    t.ask(f"js one({q})"); whole = t.shot(); t.ask(f"js parts({q})"); mine = t.shot()
    ok("  and they are drawn where the whole text has them", abs(whole - mine).max() < 40, (abs(whole - mine) > 40).sum())
a, b = (json.loads(t.ask(f"js textLines({json.dumps(LONG)}, 30, 500{more})")[0][4:]) for more in ("", ', 450, "mono"'))
ok("letters of one width break elsewhere", len(b) > len(a), (a, b))
ok("nothing was wrong", not t.wrong(), t.wrong()); t.end()
end()
