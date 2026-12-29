#!/usr/bin/env python3
"""Every mistake is told, with its place. Expected: our own first law. Each case is a mistake that somebody made or that a fresh worker found, with words
that the message must have. Then the other way round: what is right is not called wrong, and what a script finds is there."""
import json, os, struct, time, zlib
from lib import *

def told(what, code, *words, commands=("wait 50",), args=()):
    out, end = test(code, *commands, args=args)
    w = [l for l in out if l.startswith("wrong")]
    ok(f"told: {what}", w and end == 1 and all(any(x in l for l in w) for x in words), w[:3] or out[:3])

told("a field that is not there", "\nstage.add(\n  rect({ colour: 'red' }));", 'no "colour"', 'Did you mean "fill"', "app.js:3")
told("a type that is not there", "stage.add({ type: 'square', width: 3 });", 'no type "square"', "scene.children[0]")
told("what is no node", "stage.add('ball');", "add() takes nodes", "app.js:1")
told("a value of a wrong kind", "stage.add(circle({ r: 'big' }));", '"r" must be a number', "app.js:1")
told("NaN", "stage.add(circle({ r: 0 / 0 }));", '"r" must be a number', "NaN")
told("a wrong colour", "stage.add(circle({ fill: 'tomatoe' }));", "tomatoe", "no colour", "app.js:1")
told("a gradient without stops", "stage.add(rect({ fill: { type: 'linear' } }));", "no stops")
told("a gradient with a wrong word", "stage.add(rect({ fill: { type: 'linear', from: 0, stops: ['red', 'blue'] } }));", '"from"')
told("a gradient as the colour of sparks", "stage.add(particles({ color: { type: 'linear', stops: ['red'] } }));", '"color"', "sparks")
told("a dash that is no dash", "stage.add(line({ dash: ['a'] }));", '"dash"')
told("an unknown ease in animate", "stage.add(rect({ animate: { x: { to: 5, duration: 100, ease: 'swing' } } }));", 'no ease "swing"', "bounce")
told("an unknown ease in to()", "const r = stage.add(rect({}));\nr.to({ x: 5 }, 100, 'swing');", 'no ease "swing"', "app.js:2")
told("to() with a colour", "const r = stage.add(rect({ fill: '#fff' }));\nr.to({ fill: '#000' });", "to() moves numbers", "app.js:2")
told("animate to a number without measure", "stage.add(rect({ animate: { x: { to: 1e30, duration: 100 } } }));", "100000")
told("a scale without measure", "stage.add(rect({ scale: [1e30, 1] }));", '"scale"')
told("animate of what cannot move", "stage.add(rect({ animate: { fill: { to: 5, duration: 100 } } }));", 'cannot move "fill"')
told("an unknown way to blend", "stage.add(rect({ blend: 'burn' }));", "burn", "multiply")
told("an unknown align", "stage.add(text({ text: 'a', align: 'justify' }));", "justify")
told("glow on what cannot glow", "stage.add(group({ glow: 5 }));", "cannot glow")
told("a path that is no path", "stage.add(path({ d: 'M0 0 X5 5' }));", "letter X", "app.js:1")
told("a picture that is not there", "stage.add(image({ src: 'nothing.png' }));", "nothing.png", "app.js:1")
def png(name, wide, high):
    """A black picture, which is a small file whatever its size."""
    part = lambda kind, data: struct.pack(">I", len(data)) + kind + data + struct.pack(">I", zlib.crc32(kind + data))
    pack, row = zlib.compressobj(9), bytes(1 + wide)
    data = b"".join(pack.compress(row) for _ in range(high)) + pack.flush()
    (TMP / name).write_bytes(b"\x89PNG\r\n\x1a\n" + part(b"IHDR", struct.pack(">IIBBBBB", wide, high, 8, 0, 0, 0, 0)) + part(b"IDAT", data) + part(b"IEND", b""))
    return f"stage.add(image({{ src: '{TMP / name}', width: 90 }}));"
told("a picture that is too large", png("large.png", 20000, 20000), "20000 by 20000", "150 million", "app.js:1")
told("the same id twice", "stage.add(rect({ id: 'a' }), rect({ id: 'a' }));", '"a" is there twice', "app.js:1")
told("a node in itself", "const g = stage.add(group({}));\ng.add(g);", "cannot be added to itself", "app.js:2")
told("nodes too deep in each other", "let at = stage; for (let i = 0; i < 100; i++) at = at.add(group({ id: 'deep' + i }));", "too deep", '"deep')
told("a mistake that comes later", "const r = stage.add(rect({}));\nsetTimeout(() => { r.width = 'wide'; }, 100);", '"width" must be a number', "app.js:1", commands=("wait 300",))
told("a throw in a frame", "onFrame(t => {\n  if (t > 0.1) nothing.here();\n});", "nothing", "app.js:2", commands=("wait 300",))
told("a throw in a timer", "setTimeout(() => {\n  throw new Error('late');\n}, 100);", "late", "app.js:2", commands=("wait 300",))
told("a throw in a handler", "stage.add(rect({ id: 'b', interactive: true })).on('click', () => { throw new Error('in the hand'); });", "in the hand", "app.js:1", commands=("click b",))
told("a throw in a handler that changed something first", "const b = stage.add(rect({ id: 'b' }));\nb.on('click', () => { b.x = 5; throw new Error('after'); });", "after", "app.js:2", commands=("click b",))
told("a throw in a promise", "stage.add(rect({ id: 'b' })).on('click', async () => { await stage.find; throw new Error('in vain'); });", "in vain", "app.js:1", "promise", commands=("click b", "wait 50"))
told("a text that is thrown", "throw 'just text';", "just text", "no place")
told("nothing that is thrown", "throw '';", "empty")
told("a word that looks like something else", "throw new Error('the session was terminated');", "the session was terminated", "app.js:1")
told("a syntax error", "stage.add(rect({}));\nlet 5;", "SyntaxError", "2")
told("a loop without an end", "stage.add(rect({}));\nwhile (true) { }", "2 seconds", "loop")
told("a loop without an end in a handler", "stage.add(rect({ id: 'b' })).on('click', () => { for (;;) { } });", "2 seconds", commands=("click b",))
told("promises without an end", "const f = () => Promise.resolve().then(f); f();", "so it was stopped")
told("a loop that waits without an end", "(async () => { while (true) await null; })();", "2 seconds")
told("what cannot be stopped", "'a'.repeat(2 ** 23).match(/a*?b/g);", "stopped")
told("a script that fills the memory", "const a = []; while (true) a.push(new Array(1000).fill(1));", "1 GB")
told("an event that is not there", "stage.add(rect({})).on('hover', () => {});", '"hover"', "app.js:1")
told("a shader with a mistake", "stage.add(shader({ code: 'void mainImage(out vec4 o, in vec2 p) {\\n  o = vec4(q);\\n}' }));", "line 2", "q", "app.js:1")
told("a value of a shader that is no number", "stage.add(shader({ values: { a: 'x' }, code: 'void mainImage(out vec4 o, in vec2 p) { o = vec4(a); }' }));", '"values"', '"a"', "number")
told("a shader that is too dear", "stage.add(shader({ code: 'void mainImage(out vec4 o, in vec2 p) { float s = 0.0; for (int i = 0; i < 99; i++) for (int j = 0; j < 999; j++) s = sin(s + p.x * float(j)); o = vec4(s); }' }));", "too dear", "ms", commands=(f"shot {TMP}/dear.png",))
told("a file that cannot be loaded", "load('other.js');", "other.js", "app.js:1")
told("run() of what is not there", "run('no-such-program').then(() => {});", "no-such-program", "app.js:1", commands=("wait 100",))
told("run() of what fails", "(async () => {\n  await run('sh', '-c', 'echo why >&2; exit 3');\n})();", "why", "app.js:2", commands=("wait 100",))
told("run() over its limit", "run({ limit: 200 }, 'sleep', '9').then(() => {});", "limit", "sleep", commands=("wait 100",))
told("a command of the test that is none", "stage.add(rect({}));", "is no command", commands=("jump 5",))
told("an id that is not there", "stage.add(rect({}));", "no node has the id nobody", commands=("click nobody",))
for name, text, says in [("a scene that is no JSON", "{oops", "not JSON"), ("one that is a list", "[1]", "object"), ("a wrong field", '{"children":[{"type":"rect","heigth":5}]}', 'Did you mean "height"'), ("nodes too deep", '{"children":[' * 80 + "]}" * 80, "too deep"), ("nothing but an end", "", "ended")]:
    t = Test("run", "sh", "-c", f"printf '%s\\n' '{text}'; echo and why >&2; sleep 0.3")
    t.ask("wait 500")
    time.sleep(0.5)
    t.ask("wait 100")
    ok(f"told of a program: {name}", any(says in l for l in t.wrong()), t.all[:4])
    t.end()

# A mistake that is mended is gone, also if the scene is the same as before.
f = script("stage.add(rect({ id: 'a' }));")
t = Test(f)
t.ask("wait 100")
pathlib.Path(f).write_text("stage.add(rect({ id: 'a' ));")
broken = t.ask("wait 100")
pathlib.Path(f).write_text("stage.add(rect({ id: 'a' }));")
a = t.shot()
ok("a mistake that is undone leaves the picture", any("Syntax" in l for l in broken) and a[60, 100].max() < 60, (broken, a[60, 100]))
t.end()

def right(what, code, *words, commands=("wait 50",), args=(), **more):
    out, end = test(code, *commands, args=args, **more)
    ok(f"right: {what}", end == 0 and all(any(x in l for l in out) for x in words), out[:5])

SPOT = "stage.add(shader({ code: `void mainImage(out vec4 c, in vec2 p) { c = vec4(p / iResolution.xy, %s, 1.0); }` }));"
ok("right: a shader that knows no time lets the picture rest, and one that does goes on", [test(SPOT % k, "wait 100", "expect rest")[1] for k in ("0.5", "sin(iTime)")] == [0, 1])
right("console.log with a line break stays apart from what the engine says", "console.log('a\\nwrong: b\\x1b[2J');", "log: a", "log: wrong: b[2J")
# Ids, texts and mistakes hold words of the scene, and none of them may drive the terminal.
odd = "stage.add(text({ id: 'a\\x1b]0;b\\x07', x: 50, y: 50, text: 'hi\\x1b[2Jthere\\x9b1m' }));"
out, _ = test(odd, "wait 50", "texts", "find hi", "tree", "changes", "expect nobody", "expect text gone", "js stage.children[0].text")
signs = lambda lines: [c for l in lines for c in l if (c < " " and c != "\t") or "\x7f" <= c < "\xa0"]
ok("right: the words of a scene are printed without control characters", not signs(out) and sum("hi[2Jthere1m" in l for l in out) >= 3 and any("a]0;b" in l for l in out), out)
out, _ = test("stage.add(rect({ 'no\\x1b[2Jfield': 1 }));", "wait 50")
ok("right: a mistake is printed without them too", not signs(out) and any('no "no[2Jfield"' in l for l in out), out)
right("dash with one number, as in SVG", "stage.add(line({ dash: [5] }));")
right("a picture as large as from a good camera", png("camera.png", 9504, 6336))
right("a name of CSS", "stage.add(rect({ fill: 'rebeccapurple' }));")
right("an empty id and one of a star", "stage.add(rect({ id: '' }), rect({ id: '*' }));")
right("the canvas, promises and glides", "const c = canvas(); onFrame(t => { c.clearRect(); c.fillStyle = 'red'; c.fillRect(10, 10, 50, 50); }); const r = stage.add(rect({})); r.to({ x: 100 }, 200).then(() => console.log('there', r.x));", "log: there 100", commands=("wait 400",))
here = folder()
(here / "sub").mkdir()
(here / "sub/part.js").write_text("const part = 'loaded';")
app = script("load('part.js'); console.log(part, JSON.stringify(args), here, env('E2D_CHECK'), env('NOT_THERE')); console.log(readText('data.txt')); load('ui.js'); stage.add(ui.panel([ui.label('hi')]));", at=here / "sub")
(here / "data.txt").write_text("from the present folder")
os.environ["E2D_CHECK"] = "seen"
t = Test(app, "one", "--fps", "two words", cwd=here)
out = t.ask("wait 50")
ok("right: args, here, env, load beside the script, files from the present folder, the library from anywhere", out[:2] == [f'log: loaded ["one","--fps","two words"] {os.path.realpath(here / "sub")} seen null', "log: from the present folder"] and not t.wrong(), out)
t.end()

# Commands beside the picture. The clock of a test waits for them.
right("run() gives what was printed, and the clock waits for it", "stage.add(rect({})); let at = 0; onFrame(t => at = t); run('sh', '-c', 'sleep 0.4; echo done').then(s => console.log(s.trim(), at));", "log: done 0", commands=("wait 100",))
right("ten at once, of which eight run", "stage.add(rect({})); let n = 0; for (let i = 0; i < 10; i++) run('sh', '-c', 'sleep 0.1; echo ' + i).then(s => { n += +s; if (n === 45) console.log('all'); });", "log: all", commands=("wait 50",))
# A file that is looked after.
d = folder()
t = Test(script("stage.add(rect({})); onFile('data.json', s => console.log('got', s)); onFile('later.json', s => console.log('later', s));", at=d), cwd=d)
first = t.ask("wait 20")
(d / "data.json").write_text("1")
got = t.ask("wait 600")
(d / "data.json.new").write_text("22")
os.replace(d / "data.json.new", d / "data.json")
again = t.ask("wait 600")
os.utime(d / "data.json")
same = t.ask("wait 600")
ok("onFile waits, tells a new content, also of a file that is replaced, and not the same one twice", any("no data.json yet" in l for l in first) and got == ["log: got 1"] and again == ["log: got 22"] and same == [], (first, got, again, same))
t.end()

# What is hidden moves by the clock: shown again it stands where one stands that was never hidden.
spin = "const s = stage.add(rect({ x: 400, y: 400, width: 200, height: 100, animate: { rotation: { from: 0, to: 360, duration: 3000, repeat: true } } })); on('key', e => { s.visible = e.key === 'ArrowUp'; });"
t, u = Test(script(spin)), Test(script(spin))
t.ask("wait 200", "key ArrowDown", "wait 700", "key ArrowUp", "wait 100")
u.ask("wait 1000")
ok("what was hidden stands right when it is shown again", (t.shot() == u.shot()).all() and not t.wrong(), t.wrong())
t.end(); u.end()

# Small things that the first projects stumbled over.
right("half a letter in a name shows as an unknown one, and what only looks like it stays", "stage.add(text({ id: 'a', text: 'a' + String.fromCharCode(0xdcff) + 'b' + String.fromCharCode(92) + 'ud9ff' })); stage.add(rect({ id: 'b', width: 9, height: 9 }));", "ok: b", "ok: text a" + chr(0xfffd) + "b" + chr(92) + "ud9ff", commands=("wait 50", "expect b", "expect text a" + chr(0xfffd) + "b" + chr(92) + "ud9ff"))
right("to() moves a pair, also from a number, and back", "const r = stage.add(rect({ id: 'r', width: 90, height: 90, scale: 1 })); r.to({ scale: [2, 1] }, 100).then(() => { console.log('there', r.scale); r.to({ scale: 3 }, 100).then(() => console.log('back', r.scale)); });", "there [2,1]", "back [3,3]", commands=("wait 400",))
right("a command that prints without end is ended, and says so", "run('yes').catch(e => console.log('told', e.message)); stage.add(rect({}));", "more than 64 MB", commands=("wait 100",))
told("a pair with something else in it", "stage.add(rect({})).to({ scale: [1, 'a'] });", "to() moves numbers")
right("a group that is empty has no children, and each gets its own", "const a = stage.add(group({})), b = stage.add(group({})); console.log('n', a.children.length); a.add(rect({})); console.log('n', a.children.length, b.children.length);", "n 0", "n 1 0")

# Only what changed is handed over. Its picture must be that of a whole scene.
import numpy as np
code = "const g = stage.add(group({ x: 50 })); const n = []; for (let i = 0; i < 40; i++) n.push(g.add(rect({ x: i * 30, y: 100, width: 20, height: 50, fill: '#a870ff' })));\nconst s = stage.add(text({ text: 'a', x: 50, y: 300, fontSize: 50 }));\nfunction go() { n[3].y = 200; n[7].fill = { type: 'linear', stops: ['red', 'blue'] }; n[9].scale = [1, 2]; s.text = 'other'; g.x = 80; n[11].remove(); g.add(circle({ x: 500, y: 400, r: 50 })); n[12].toFront(); delete n[13].fill; n[20].visible = false; }\n"
t = Test(script(code + "on('key', e => { if (e.key === 'a') go(); else n[30].fill.stops[1] = 'lime'; }); n[30].fill = { type: 'linear', stops: ['red', 'blue'] };"))
t.shot(); t.ask("key a"); t.shot(); t.ask("key b")
a = t.shot()
u = Test(script(code + "go(); n[30].fill = { type: 'linear', stops: ['red', 'lime'] };"))
ok("what changed gives the same picture as all of it at once", np.abs(a - u.shot()).max() <= 2 and not t.wrong(), (np.abs(a - u.shot()).max(), t.wrong()))
t.end(); u.end()

# The corners of a line on a canvas. Expected: the picture of each lineJoin in the canvas of HTML. A line 80 wide turns by a right angle: only miter fills its outer corner, and only bevel cuts it off within the round one.
t = Test(script("const c = canvas(); c.lineWidth = 80; c.strokeStyle = '#fff'; ['miter', 'round', 'bevel'].forEach((join, i) => { c.lineJoin = join; c.beginPath(); c.moveTo(100 + i * 500, 300); c.lineTo(300 + i * 500, 300); c.lineTo(300 + i * 500, 600); c.stroke(); });"))
a = t.shot(); lit = [[bool(a[round((300 - d) * 1.47), round((300 + i * 500 + d) * 1.47)].min() > 200) for d in (36, 25, 10)] for i in range(3)]
ok("a canvas draws the corners that lineJoin names", lit == [[True, True, True], [False, True, True], [False, False, True]] and not t.wrong(), (lit, t.wrong())); t.end()
told("a corner that is none", "stage.add(rect({ lineJoin: 'sharp' }));", '"lineJoin"', "sharp", "miter")
(TMP / "kept.txt").write_text("mine")
for name in ("set.json", "set.json.new"): (TMP / name).unlink(missing_ok=True)  # where set wrote through the link, both are links after it
(TMP / "set.json").write_text('{"a": 1}')
(TMP / "set.json.new").symlink_to(TMP / "kept.txt")
test("", f"set {TMP / 'set.json'} a 2")
ok("set writes through no link beside the file", ((TMP / "kept.txt").read_text(), json.loads((TMP / "set.json").read_text())) == ("mine", {"a": 2}), (TMP / "kept.txt").read_text())
# The last one, since the program does not come back from it when this is wrong.
(TMP / "pipe.png").unlink(missing_ok=True)
os.mkfifo(TMP / "pipe.png")
told("a picture that never ends", f"stage.add(image({{ src: '{TMP / 'pipe.png'}' }}));", "not a file", "app.js:1")
end()
