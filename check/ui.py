#!/usr/bin/env python3
"""lib/ui.js, worked by hand and by keys in the example and in a small script. Expected: our own rules in lib/ui.md, which are what forms, lists and menus do elsewhere."""
from lib import *

APP = str(ROOT / "apps/ui/ui.js")
def js(t, code):
    out = [l for l in t.ask("js " + code) if l.startswith(("js:", "wrong:"))]
    return json.loads(out[0][4:]) if out and out[0].startswith("js:") and out[0] != "js: undefined" else (out or [None])[0]
def at(t, word):
    """The middle of a text that is seen, as a place for the hand."""
    m = re.search(r'from (-?\d+),(-?\d+) to (-?\d+),(-?\d+) on the stage "' + re.escape(word) + '"', "\n".join(t.ask("find " + json.dumps(word))))
    return m and f"{(int(m[1]) + int(m[3])) // 2},{(int(m[2]) + int(m[4])) // 2}"
def seen(t, word): return at(t, word) is not None

for size in ("100x31", "149x50", "211x61"):
    print("==", size)
    t = Test(APP, flags=()); t.ask("wait 50", f"size {size}", "wait 300")
    is_ = lambda what, code, want: ok(f"{size}: {what}", js(t, code) == want, (js(t, code), want))
    ok("no hints, nothing wrong, and it rests", "hints: none" in t.ask("hints") and "ok: rest" in t.ask("expect rest") and not t.wrong(), t.all[-5:])
    is_("it fills the pane", "[stage.width, stage.height]", [int(size.split("x")[0]) * 16, (int(size.split("x")[1]) - 1) * 33])
    # The hand.
    t.ask("click " + at(t, "Omar Haddad")); is_("a click chooses a row, and the card follows", "[table.at, name.value, teams.map(b => b.chosen)]", [1, "Omar Haddad", [False, True, False]])
    before = js(t, "table.at"); t.ask("wheel people 1", "wheel people 1", "wait 300"); ok("the wheel scrolls and chooses nothing", js(t, "table.at") == before and not seen(t, "Hanna Weiss"), t.all[-3:])
    t.ask("wheel people -1", "wheel people -1", "wait 300", "click Tools"); is_("a button acts on it", "[people[1].team, teams.map(b => b.chosen)]", ["Tools", [False, False, True]])
    t.ask("down Design", "move 5,5", "up 5,5"); is_("a press that ends elsewhere does nothing", "people[1].team", "Tools")
    t.ask("click " + at(t, "File"), "wait 250"); ok("a click opens a menu", seen(t, "Quit"))
    t.ask("move " + at(t, "View"), "wait 250"); ok("the hand goes on to the next one", seen(t, "Sort by name") and not seen(t, "Quit"))
    t.ask("click " + at(t, "Sort by name"), "wait 250"); ok("an item does what it says and the menu is gone", js(t, "sorted") is True and not seen(t, "Sort by name"))
    is_("  and the row that was chosen still is", "name.value", "Omar Haddad")
    t.ask("click " + at(t, "View"), "wait 250", "click 700,600", "wait 250"); ok("a press beside it closes it and does nothing else", not seen(t, "Sort by name") and js(t, "name.value") == "Omar Haddad")
    t.ask("key s", "wait 50"); is_("its key works without the menu", "sorted", False)
    # The keys.
    t.ask("click find", "key f", "key r", "key e", "wait 100"); is_("a letter in a field is no shortcut, and the list is what was asked for", "[find.value, table.items.length, sorted]", ["fre", 7, False])
    t.ask("key Tab", "key Tab", "key Home", "key ArrowDown", "wait 250"); is_("Tab goes on, over the button to the list, and arrows move in it", "[table.at, name.value]", [1, "Freya Lund 2"])
    t.ask("key Enter", "key X", "wait 50"); is_("Enter renames, with all marked", "table.value.name", "X")
    t.ask("key \x1a", "wait 50"); is_("ctrl-z takes it back", "table.value.name", "Freya Lund 2")
    t.ask("key Shift+Tab", "key Shift+Tab", "key Shift+Tab", "key \x01", "key Backspace", "wait 100"); is_("Shift+Tab goes back, ctrl-a marks all", "[find.value, table.items.length]", ["", 60])
    t.ask("key Escape", "key a", "wait 300"); ok("Escape leaves the field, and then a is a shortcut", seen(t, "Add somebody"))
    t.ask("key Enter", "wait 250"); ok("a dialog that says no stays", seen(t, "Add somebody") and js(t, "people.length") == 60)
    t.ask("click add", "key q", "key Tab", "key Tab", "key Tab", "key Z", "wait 50"); ok("it has all keys and all clicks", js(t, "[people.length, find.value]") == [60, ""] and seen(t, "Z"), t.all[-6:])
    t.ask("size 80x26", "wait 250"); # What lies under a dialog cannot be hit, which is meant.
    left = [h for h in t.ask("hints") if "can never be hit" not in h and h != "hints: none"]; ok("it stays in a smaller pane", not left and seen(t, "Add somebody"), left); t.ask(f"size {size}", "wait 250")
    t.ask("key Enter", "wait 300"); is_("Enter is its first button", "[people.length, table.value.name, table.at]", [61, "Z", 0])
    t.ask("key Delete", "wait 300", "key Escape", "wait 300"); is_("Escape closes it and nothing happened", "people.length", 61)
    t.ask("key Delete", "wait 300", "key Tab", "key Space", "wait 300"); is_("Tab and Space take the second button", "people.length", 61)
    t.ask("key Delete", "wait 300"); t.ask("click " + at(t, "Keep"), "wait 300"); is_("  and so does a click", "people.length", 61)
    t.ask("key Delete", "wait 300", "key Enter", "wait 300"); is_("Enter takes the first", "[people.length, people[0].name]", [60, "Hanna Weiss"])
    t.ask("key Shift+Tab", "wait 20", "key Escape"); t.ask("click bar"); t.ask("key Tab", "key ArrowLeft", "key Enter", "wait 250"); ok("the bar opens with the keys", seen(t, "Quit"), t.all[-4:])
    t.ask("key ArrowRight", "key ArrowDown", "key Enter", "wait 250"); is_("  and arrows and Enter take an item", "sorted", True)
    ok("it rests again, and nothing was wrong", "ok: rest" in t.ask("wait 400", "expect rest") and not t.wrong(), t.wrong()); t.end()

print("== the parts by themselves")
t = Test(script("""load("ui.js"); const said = [];
const f = ui.field({ id: "f", value: "one two", onChange: v => said.push(v), onEnter: v => said.push("enter " + v), onLeave: v => said.push("left " + v) });
const b = ui.button("Go", { id: "b", key: "g", does: () => said.push("go") }), off = ui.button("Off", { id: "off", off: true, key: "o", does: () => said.push("off") });
const long = ui.list({ id: "long", items: Array.from({ length: 100000 }, (_, i) => "row " + i), onChoose: r => said.push(r) });
const room = ui.space({ id: "room" }), world = room.add(group({ x: 40, y: 30, scale: 2 })), ball = world.add(circle({ id: "ball", x: 30, y: 40, r: 20, fill: "#00b0ff", draggable: true }));
ball.on("pointerdown", e => e.stop()); room.on("click", e => { if (e.target !== ball) said.push("ground"); });
const small = world.add(ui.field({ id: "small", value: "in place" })); small.x = 80; small.y = 20; small.place(150, 46);
ui.keys({ ArrowLeft: () => said.push("nudge"), "Shift+ArrowLeft": () => said.push("far"), "Ctrl+Z": () => said.push("undo"), paste: e => said.push("pasted " + e.text) });
const it = { get last() { return said.at(-1); } }, marked = () => find("f").children.at(-1).children[0].visible;
ui.app(ui.row([ui.column([ui.row([f, b, off]), long], { width: 700 }), room], { pad: 20 }));"""))
t.ask("size 100x31", "wait 300"); f = lambda: js(t, "f.value")
def keys(*k): t.ask(*[("paste " + x[6:]) if x.startswith("paste ") else "key " + x for x in k])
keys("ArrowLeft"); ok("a key that nobody has is a shortcut", js(t, "it.last") == "nudge"); keys("Shift+ArrowLeft"); ok("  also with shift", js(t, "it.last") == "far"); keys("\x1a"); ok("  and with ctrl", js(t, "it.last") == "undo")
t.ask("paste hello"); ok("  and what is pasted without a field", js(t, "it.last") == "pasted hello")
t.ask("click off", "key o"); ok("one that is off hears neither hand nor key", js(t, "said.includes('off')") is False)
t.ask("key g"); ok("a button has its key", js(t, "it.last") == "go")
x = js(t, "(() => { const p = ui.inside(f, { x: 0, y: 0 }), l = textLetters('one two', 24)[4]; return [-p.x + 16 * 0.8 + l.x, -p.y + 23]; })()"); place = lambda dx=1: f"{x[0] + dx:.0f},{x[1]:.0f}"
t.ask("click " + place(), "key X"); ok("a click puts the cursor between the letters", f() == "one Xtwo", f())
keys("Backspace", "Shift+ArrowRight", "Shift+ArrowRight", "T"); ok("shift marks, and what is marked is replaced", f() == "one To", f())
keys("\x1a"); ok("undone in one step", f() == "one two", f()); keys("\x19"); ok("and done again", f() == "one To", f())
keys("End", "a", "b", "c", "\x1a"); ok("letters that follow each other are undone together", f() == "one To", f())
t.ask(f"drag {place()} {place(-300)}"); keys("Delete"); ok("the hand marks too, also out of the field", f() == "To", f())
keys("Home", "paste a\\nb\tc", "End", "👍", "🏽", "e", chr(0x301)); ok("paste is one line, and an accent joins its letter", f() == "a b cTo👍🏽e" + chr(0x301), f())
keys("Backspace", "Backspace", "Backspace"); ok("a letter is what a person sees as one", f() == "a b cT", f())
js(t, "f.value = 'שלום'"); keys("Home", "ArrowLeft", "X"); ok("in Hebrew the left arrow goes on", f() == "שXלום", f())
js(t, "f.value = 'word '.repeat(60)"); keys("End"); c = js(t, "(() => { const c = f.children.at(-1).children.at(-1); return [c.x, f.w]; })()"); ok("a long text slides, so that the cursor is seen", 0 < c[0] < c[1], c)
keys("Home"); ok("  and back", js(t, "f.children.at(-1).children.at(-1).x") < 20)
n = js(t, "said.length"); js(t, "f.value = 'new'"); ok("what the script sets is told to nobody", js(t, "said.length") == n)
keys("Enter"); ok("Enter in a field", js(t, "it.last") == "enter new"); keys("Escape"); ok("  and Escape leaves it", js(t, "it.last") == "left new")
t.ask("click f", "click ball", "key ArrowLeft"); ok("a press on what one draws oneself frees the keys, also if it stops the event", js(t, "said.slice(-2)") == ["left new", "nudge"], js(t, "said.slice(-3)"))
t.ask("click room"); ok("the empty ground of a space hears a click", js(t, "it.last") == "ground")
b0 = js(t, "[ball.x, ball.y]"); t.ask("down ball", "move 1200,700", "up 1200,700"); ok("a node in a space can be dragged", js(t, "[ball.x, ball.y]") != b0)
t.ask("click small", "key End", "key s", "wait 50"); ok("a field in a scaled space can be written in", js(t, "small.value") == "in places", js(t, "small.value"))
t.ask("key Escape", "wheel long 1", "wait 300", "click long", "wait 200"); i = js(t, "long.at"); ok("a list of 100,000 rows", i > 2, i)
t.ask("click long", "click long"); ok("a second click at once chooses", js(t, "it.last") == f"row {i}", js(t, "it.last"))
keys("End"); t.ask("wait 300"); ok("  its end is there", seen(t, "row 99999") and js(t, "long.at") == 99999); out = js(t, "(function count(n) { return 1 + n.children.reduce((s, c) => s + count(c), 0); })(long)"); ok("  with few nodes", out < 150, out)
keys("Home"); t.ask("wait 300"); p = js(t, "(() => { const p = ui.inside(long, { x: 0, y: 0 }); return [-p.x + long.w - 10, -p.y + 15, -p.y + long.h - 8]; })()")
t.ask(f"down {p[0]:.0f},{p[1]:.0f}", f"move {p[0]:.0f},{p[2]:.0f}", f"up {p[0]:.0f},{p[2]:.0f}", "wait 50"); ok("its bar can be dragged", seen(t, "row 99999"))
js(t, "long.items = []"); t.ask("wait 50"); ok("an empty one says so", seen(t, "Nothing here"))
# Things over things.
js(t, "room.on('pointerdown', e => { if (e.target !== ball && it.menu) ui.menu([{ text: 'Paint it', does: () => said.push('painted') }, { text: 'Turn it', does: () => said.push('turned') }], e); })"); js(t, "it.menu = true"); js(t, "said.push('-')")
t.ask("click 1570,950", "wait 250"); ok("a menu that opens under a press at the edge stays and chooses nothing", seen(t, "Paint it") and js(t, "said.some(s => s === 'painted' || s === 'turned')") is False, js(t, "it.last"))
keys("ArrowDown", "ArrowDown", "Enter"); ok("  and has the keys", js(t, "it.last") == "turned", js(t, "it.last")); js(t, "it.menu = false")
t.ask("key Escape", "click f", "wait 250"); js(t, "void ui.dialog({ title: 'First', buttons: { More: () => { ui.dialog({ title: 'Second', buttons: { Fine: () => said.push('fine') } }); }, No: null } })"); keys("Enter"); t.ask("wait 300")
ok("a dialog can open the next one", seen(t, "Second") and not seen(t, "First")); keys("Enter", "End", "Z"); t.ask("wait 300"); ok("  and after the last the keys go back to where they were", js(t, "said.includes('fine')") and f().endswith("Z") and not seen(t, "Second"), f())
t.ask("size 20x8", "wait 200", "size 6x3", "wait 200", "size 100x31", "wait 200"); ok("a tiny pane breaks nothing", not t.wrong(), t.wrong())
# Each state has a look of its own.
t.ask("move 5,5", "key Escape", "wait 300"); rest = t.shot(); t.ask("move b", "wait 300"); hot = t.shot(); t.ask("down b", "wait 300"); down = t.shot(); t.ask("up b", "move 5,5", "click f", "key Tab", "wait 300"); held = t.shot()
looks = [rest, hot, down, held]; ok("resting, under the pointer, pressed and focused look different", all((a != b).any() for i, a in enumerate(looks) for b in looks[i + 1:]))
ok("nothing was wrong", not t.wrong(), t.wrong()); t.end()

print("== what the first applications found")
def small(code):
    t = Test(script('load("ui.js"); const said = []; ' + code)); t.ask("size 100x31", "wait 300"); return t
def fine(t, what): ok(what, not t.wrong(), t.wrong()); t.end()
t = Test(script('const group = 1, rect = 2, path = 3, text = 4, polyline = 5, textWidth = 6, textHeight = 7, textLetters = 8, on = 9, performance = 10; load("ui.js"); ui.app(ui.column([ui.bar({ File: [{ text: "Quit", does() {}, chosen: true }] }), ui.field({ id: "f", value: "x" }), ui.label("Hello"), ui.list({ items: ["a"] })]));'))
t.ask("wait 50", "click f", "key y", "wait 50"); fine(t, "names of the application do not reach the library")
t = small("on('key', e => said.push(e.key + ' ' + ui.open)); ui.app(ui.column([ui.label('Hello')]));")
js(t, "void ui.dialog({ title: 'Really?', buttons: { Yes: null }, onClose: () => said.push('closed') })"); t.ask("key Escape", "key x"); js(t, "void ui.dialog({ title: 'Really?', buttons: { Yes: null }, onClose: () => said.push('closed') })"); t.ask("key Enter", "wait 300", "key y")
ok("a dialog says that it closed, and ui.open holds until its last key is over", js(t, "said") == ["closed", "Escape true", "x false", "closed", "Enter true", "y false"], js(t, "said")); fine(t, "  without a mistake")
t = small("const find = ui.field({ id: 'find' }), card = ui.field({ id: 'card' }), l = ui.list({ items: ['a', 'b', 'c'] }); ui.app(ui.row([ui.column([ui.row([find, ui.button('Go', {})]), l]), ui.panel([card])]));")
t.ask("click find", "key ArrowDown", "key ArrowDown", "key ArrowDown", "key ArrowUp", "key z"); ok("up and down in a field move the list beside it", js(t, "[l.at, find.value]") == [1, "z"], js(t, "[l.at, find.value]"))
t.ask("click card", "key ArrowDown"); ok("  and not one outside of its panel", js(t, "l.at") == 1); fine(t, "  without a mistake")
t = small("const side = ui.panel([], { id: 'side', width: 300 }); ui.app(ui.row([ui.space(), side])); side.show([ui.label('Now there')]);")
t.ask("wait 50"); ok("a panel that begins empty can be filled", seen(t, "Now there") and js(t, "side.h") > 40, js(t, "[!!side.parent, side.h]")); js(t, "side.show([])"); js(t, "side.show([ui.label('Again')])"); t.ask("wait 50"); ok("  and emptied and filled again", seen(t, "Again")); fine(t, "  without a mistake")
t = small("const room = ui.space({ onSize: (w, h) => said.push([w, h]) }), l = ui.label('a'); ui.app(ui.row([room, l]));")
n = js(t, "said.length"); js(t, "ui.layout()"); js(t, "l.value = 'b'.repeat(1)"); js(t, "ui.layout()"); ok("onSize comes only for another size", js(t, "said.length") - n <= 1 and js(t, "said.every((s, i) => !i || s.join() !== said[i - 1].join())"), js(t, "said")); t.ask("size 80x26", "wait 50"); ok("  and for that it comes", js(t, "said.at(-1)[1]") == 25 * 33, js(t, "said")); fine(t, "  without a mistake")
t = small("const b = ui.bar({ File: [], Edit: [], View: [] }), l = ui.label('A long name of a file that goes on and on '.repeat(4), { id: 'l' }), c = ui.label('Words that wrap here. '.repeat(8)); ui.app(ui.column([ui.row([b, l]), ui.column([c], { width: 300 })]));")
t.ask("size 60x31", "wait 50"); ok("a long label leaves a bar its room, on one line", js(t, "b.w >= b.wide() && l.x + l.w <= stage.width && l.h < 40 && c.h > 100") is True, js(t, "[b.w, b.wide(), l.x, l.w, l.h, c.h]")); ok("  and nothing lies on anything", "hints: none" in t.ask("hints"), t.all[-3:]); js(t, "l.value = 'short'"); ok("  a short one is whole", js(t, "l.w >= l.wide()") is True); fine(t, "  without a mistake")
t = small("ui.app(ui.column([ui.bar({ File: [{ text: 'Save as', does: () => said.push('as') }, { text: 'Same', does() {} }, { text: 'Same', does() {} }], 'Öffnen!': [{ text: 'Save as', does: () => said.push('other') }] }), ui.space(), ui.button('Mine', { id: 'item-save', does: b => ui.menu([{ text: 'Save', does: () => said.push('save') }, { text: 'Save as', does: () => said.push('free') }], b) })]));")
t.ask("click menu-file", "wait 20", "click item-save-as"); ok("menus and items can be clicked by id", js(t, "said") == ["as"], t.all[-3:]); t.ask("click menu-öffnen", "click item-save-as", "click item-save", "click item-save-as"); ok("  also one straight after the other", js(t, "said") == ["as", "other", "free"], js(t, "said")); t.ask("wait 300"); fine(t, "  and no id is there twice")
t = small("const a = ui.panel([ui.label('One')], { width: 300 }), b = ui.panel([ui.label('Two')], { width: 200, height: 120 }), c = ui.panel([ui.label('Three')]); ui.app(ui.column([c, ui.row([ui.space(), a, b])]));")
ok("a panel in a row fills its height, and in a column it does not", js(t, "a.h === a.parent.h && a.y === 0 && b.h === 120 && c.h < 100") is True, js(t, "[a.h, a.parent.h, b.h, c.h]")); fine(t, "  without a mistake")
t = small("const f = ui.field({ id: 'f' }), ask = () => { ui.dialog({ title: 'Name', body: [f] }); }; ui.app(ui.column([ui.label('Hello')]));")
js(t, "ask()"); t.ask("wait 300", "key Escape", "wait 300"); js(t, "ask()"); t.ask("wait 300", "key Tab", "click f", "key y"); ok("a field that is used again in a later dialog hears the hand", js(t, "f.value") == "y", js(t, "f.value")); fine(t, "  without a mistake")
# A dialog fades for 200 ms after it is closed, and an id may be in the scene only once. So what opens meanwhile has to have the ids.
t = small("let w, f = ui.field({ id: 'kept' }); const fresh = () => { w = ui.field({ id: 'who' }); ui.dialog({ title: 'Who', body: [w] }); }, kept = o => ui.dialog({ title: 'Kept', body: [f], ...o }), page = ui.column([ui.label('Hello')]); ui.app(page);")
js(t, "fresh()"); t.ask("wait 300", "key Escape"); js(t, "fresh()"); t.ask("wait 50"); ok("a dialog that opens again while the last one fades has the id of its field", not t.wrong() and js(t, "find('who') === w") is True, t.wrong())
t.ask("key Escape"); js(t, "fresh()"); t.ask("key Escape"); js(t, "fresh()"); t.ask("wait 50", "click who", "key z", "wait 300"); ok("  also three times in a row, and the last one hears the hand and the keys", not t.wrong() and js(t, "[w.id, w.value, find('who') === w]") == ["who", "z", True], (t.wrong(), js(t, "[w.id, w.value]")))
t.ask("key Escape", "wait 20"); ok("  what fades has no id that somebody can find", js(t, "!find('who')") is True); t.ask("wait 300"); ok("  and has it back when it is gone", js(t, "w.id") == "who", js(t, "w.id"))
js(t, "void kept()"); t.ask("wait 300", "key Escape", "wait 50"); js(t, "void kept()"); ok("a field that is kept has its id back as soon as its next dialog opens", js(t, "[f.id, find('kept') === f]") == ["kept", True], js(t, "f.id"))
t.ask("wait 50", "key Escape", "wait 120"); ok("  and the end of the first dialog does not give it back too early", js(t, "!find('kept')") is True, js(t, "f.id")); t.ask("wait 300"); ok("  but that of the second does", js(t, "f.id") == "kept", js(t, "f.id"))
ok("close(true) leaves it with its id at once", js(t, "kept().close(true), f.id") == "kept", js(t, "f.id"))
js(t, "void kept({ onClose: () => { said.push(!!find('kept')); fresh(); w = f; } })"); t.ask("wait 300", "key Escape", "wait 50"); ok("onClose still finds the ids", js(t, "said") == [True], js(t, "said")); t.ask("key Escape", "wait 300")
js(t, "void kept()"); t.ask("wait 300", "key Escape"); js(t, "page.show?.([f]), void 0"); t.ask("wait 300"); ok("a field that goes into the page meanwhile has its id in the end", js(t, "find('kept') === f") is True, js(t, "f.id")); fine(t, "  without a mistake")
# A click comes after the end of the press, when the dialog or the menu that it closes has given its ids away.
t = small("on('click', () => said.push('ground')); ui.app(ui.column([ui.label('Hello')]));")
js(t, "void ui.dialog({ title: 'Sure?', body: [ui.button('Yes', { id: 'yes', does: () => said.push('yes') })], onClose: () => said.push('closed') })"); t.ask("wait 300", "click yes", "wait 300"); ok("a click on a button of a dialog does not reach the application", js(t, "said.splice(0)") == ["yes"], js(t, "said"))
t.ask("key Escape", "wait 300"); js(t, "said.length = 0")
js(t, "void (() => { const d = ui.dialog({ title: 'Sure?', body: [ui.button('Yes', { id: 'yes', does: () => { said.push('yes'); d.close(); } })] }); })()"); t.ask("wait 300", "click yes", "wait 300"); ok("  nor if it closes the dialog", js(t, "said.splice(0)") == ["yes"], js(t, "said"))
js(t, "void ui.menu([{ text: 'One', does: () => said.push('one') }], { x: 300, y: 300 })"); t.ask("wait 300", "click 1200,700", "wait 300"); ok("  nor one beside a menu, which closes it", js(t, "[said.splice(0), ui.open]") == [[], False], js(t, "said"))
js(t, "void ui.menu([{ text: 'One', does: () => said.push('one') }], { x: 300, y: 300 })"); t.ask("wait 300", "down 1200,700", "wait 300", "up 1200,700", "wait 50"); ok("  nor if the button is held until the menu is gone", js(t, "said.splice(0)") == [], js(t, "said"))
js(t, "void ui.menu([{ text: 'One', does: () => said.push('one') }], { x: 300, y: 300 })"); t.ask("wait 300", "click item-one", "wait 300"); ok("  nor one that takes an item", js(t, "said.splice(0)") == ["one"], js(t, "said"))
js(t, "void (globalThis.ask = i => { const b = ui.button('Go', { id: 'go', does: () => { d.close(); if (i < 2) ask(i + 1); } }), d = ui.dialog({ title: 'Step ' + i, body: [b] }); b.on('click', () => said.push(i)); })(1)"); t.ask("wait 300", "click go", "wait 300")
ok("a click that opens the next dialog goes to the button that was pressed, not to the new one with its id", js(t, "said.splice(0)") == [1], js(t, "said")); t.ask("click go", "wait 300"); ok("  and the next click to the new one", js(t, "said.splice(0)") == [2], js(t, "said"))
t.ask("click 900,700"); ok("  and one on the ground still reaches the application", js(t, "said.splice(0)") == ["ground"], js(t, "said")); fine(t, "  without a mistake")
t = small("const put = (id, x) => stage.add(rect({ id, x, y: 300, width: 100, height: 100, fill: '#a870ff', draggable: true })), a = put('a', 200); let b; a.on('drag', () => said.push('a')); on('drop', e => said.push('drop')); on('key', () => { a.id = 'was-a'; b = put('a', 900); b.on('drag', () => said.push('b')); });")
t.ask("down a", "move 300,350", "wait 50"); js(t, "said.length = 0"); t.ask("key x", "move 500,350", "wait 50", "up 500,350", "wait 50"); tree = "\n".join(t.ask("tree"))
ok("a drag does not go on with another node that got the id meanwhile", js(t, "[said, b.x]") == [[], 900] and re.search(r"rect a at 900", tree), (js(t, "[said, b.x]"), tree[-400:]))
js(t, "void (said.length = 0, stage.on('pointerdown', () => { b.remove(); b = put('a', 900); b.on('click', () => said.push('new')); }))"); t.ask("click a", "wait 50"); ok("a node that is made anew with its id during the press has the click, as before", js(t, "said") == ["new"], js(t, "said")); fine(t, "  without a mistake")
t = small("let b, made = 0; const all = () => { const i = ++made; stage.children = []; b = stage.add(rect({ id: 'a', x: 900, y: 300, width: 100, height: 100, fill: '#a870ff', draggable: true })); b.on('click', () => said.push('click ' + i)); b.on('drag', () => said.push('drag ' + i)); }; all(); stage.on('pointerdown', all);")
t.ask("click a", "wait 50"); ok("  also if all is drawn anew by children = []", js(t, "said.splice(0)") == ["click 2"], js(t, "said"))
t.ask("down a", "wait 50", "move 1000,350", "wait 50", "up 1000,350", "wait 50"); ok("  and a drag moves the one that is seen", js(t, "[[...new Set(said)], b.x > 900]") == [["drag 3"], True], js(t, "[said, b.x]"))
js(t, "void (said.length = 0, on('pointerdown', () => { stage.children = null; }))"); t.ask("click a", "wait 50"); ok("  and children = null is no mistake", js(t, "said") == ["click 3"], js(t, "said")); fine(t, "  without a mistake")
end()
