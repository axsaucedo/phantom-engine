#!/usr/bin/env python3
"""The gallery of the components. Expected: what tmp/brief-gallery.md asks for: ten pages, and the seven of tmp/brief-parts.md for the parts of a map, without a mistake at three sizes, states that stand still, and one of each that lives."""
from lib import *

PAGES = ["At a glance", "Button", "Text field", "List", "Table", "Menu", "Dialog", "Panel and layout", "Label", "The look", "Session", "Link", "Orb", "Board", "Mark and age", "Counts", "A map"]
# What is meant: a long text slides in its field, and what cannot be used is pale.
MEANT = re.compile(r'A name that is so long|is hard to tell from its ground: \S+ "(city|people|u|r|Save|Hanna Weiss)"')
def js(t, code):
    out = [l for l in t.ask("js " + code) if l.startswith(("js:", "wrong:"))]
    return json.loads(out[0][4:]) if out and out[0].startswith("js:") and out[0] != "js: undefined" else (out or [None])[0]

for size in ("100x31", "149x50", "211x61"):
    t = Test(str(ROOT / "apps/gallery/gallery.js")); t.ask("wait 50", f"size {size}", "wait 300")
    for i, page in enumerate(PAGES):
        if i: t.ask("key ArrowDown", "wait 300")
        left = [h for h in t.ask("hints") if h != "hints: none" and not MEANT.search(h)]
        low = js(t, "(function low(n, y) { return n.visible === false || n.clip ? 0 : Math.max(y + (n.height ?? 0), ...n.children.map(c => low(c, y + c.y))); })(all, 0) <= stage.height")
        ok(f"{size}: {page}", js(t, "page") == page and not left and low is True and not t.wrong(), (left, low, t.wrong()))
    ok(f"{size}: it rests", "ok: rest" in t.ask("wait 300", "expect rest")); t.end()

t = Test(str(ROOT / "apps/gallery/gallery.js")); t.ask("size 149x50", "wait 300")
t.ask("click 800,250", "wait 300"); ok("a click on a card opens its page", js(t, "page") == "Text field", js(t, "page"))
t.ask("click write", "key q", "key H", "wait 50"); ok("one can write there, and q is only a letter", js(t, "find('write').value") == "qH" and "ok: text Hello qH" in "\n".join(t.ask('expect text "Hello qH"')), t.all[-3:])
t.ask("key Escape", "key ArrowUp", "wait 300", "click press", "click press", "wait 50"); ok("a button can be pressed", js(t, "[page, rounds]") == ["Button", 2], js(t, "[page, rounds]"))
before = t.shot(); t.ask("move 700,190", "wait 300", "click 700,190", "wait 300"); ok("what shows a state stands still", (before == t.shot()).all())
t.ask("click pages", "wait 300"); ok("a click in the list goes to a page", js(t, "page") not in ("Button",), js(t, "page"))
js(t, "turn('Dialog')"); t.ask("wait 300", "click ask", "wait 300", "key Tab", "key Enter", "wait 300"); ok("a dialog opens and is answered", any(l.startswith("ok") for l in t.ask('expect text "You stayed"')), t.all[-3:])
js(t, "turn('Menu')"); t.ask("wait 300", "click open-menu", "wait 200", "click item-second", "wait 300"); ok("so is a menu", any(l.startswith("ok") for l in t.ask('expect text "Second is taken"')), t.all[-3:])
js(t, "turn('The look')"); t.ask("wait 300")
for name, code, want in (("blue", "ui.theme.main", "#00b0ff"), ("round", "ui.theme.radius", 23), ("large", "ui.theme.size", 28)):
    t.ask(f"click look-{name}", "wait 300"); ok(f"the look: {name}", js(t, code) == want, js(t, code))
for page in PAGES:
    js(t, f"turn({json.dumps(page)})"); t.ask("wait 300"); left = [h for h in t.ask("hints") if h != "hints: none" and not MEANT.search(h)]; ok(f"  {page} looks right with it", not left, left)
ok("nothing was wrong", not t.wrong(), t.wrong()); t.end()
p = Pane(str(ROOT / "apps/gallery/gallery.js"), cols=149, rows=50, cell=(16, 33)); p.go(8, b"\x1b_Ga=T"); p.go(0.5); p.type("q"); ok("it opens in a pane, and q ends it", p.times and p.gone(4) and p.code == 0, p.code); p.kill()
end()
