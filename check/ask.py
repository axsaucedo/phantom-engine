#!/usr/bin/env python3
"""The command js of e2d test: any question to a running script. Expected: the scripts are made here, so each answer is known."""
from lib import *

APP = """const ball = stage.add(circle({ id: "ball", x: 100, y: 100, r: 40, fill: "#ff5e87" }));
let hits = 0; const seen = new Map([["a", 1]]); function twice(n) { return 2 * n; }
ball.on("click", () => { hits++; ball.x += 50; });
"""
def js(*commands, code=APP):
    t = Test(script(code)); out = t.ask("wait 50", *commands); t.end()
    return [l for l in out if l.startswith(("js:", "wrong:"))], out
def asks(what, code, *want):
    got, _ = js("js " + code); ok(what, got == list(want), got)

asks("a value", "hits", "js: 0")
asks("what const and let hold, and a field of a node", "[ball.x, ball.id]", 'js: [100,"ball"]')
asks("a function of the script", "twice(21)", "js: 42")
asks("spaces and quotes stay as they are", """ "a  b" + 'c d' """, 'js: "a  bc d"')
asks("a Map and a Set are told as lists", "({ seen, s: new Set([1, 2]) })", 'js: {"seen":[["a",1]],"s":[1,2]}')
asks("nothing is told as such", "undefined", "js: undefined")
asks("NaN is not told as null", "[0 / 0, 1 / 0]", 'js: ["NaN","Infinity"]')
asks("what refers to itself has an end", "const a = { b: 1 }; a.a = a; a", 'js: {"b":1,"a":"(again)"}')
asks("what is there twice is told twice", "const e = { hp: 3 }; [{ aim: e }, { aim: e }]", 'js: [{"aim":{"hp":3}},{"aim":{"hp":3}}]')
asks("a Map in itself has an end too", "const m = new Map(); m.set(1, m); m", 'js: [[1,"(again)"]]')
asks("a function and a promise are named", "[twice, Promise.resolve(1)]", 'js: ["(function twice)","(a promise)"]')
got, _ = js("js stage"); ok("the stage with its nodes", got and '"id":"ball"' in got[0], got)
got, _ = js("js 'x'.repeat(100000)"); ok("a very long answer is cut, and says so", got and len(got[0]) < 6000 and "more" in got[0][-40:], got and (len(got[0]), got[0][-60:]))

got, out = js("click ball", "js hits", "js hits = 7; ball.x = 300", "expect ball x 300", "js hits")
ok("it hears what the hand did, and what it changes is in the picture", got == ["js: 1", "js: 300", "js: 7"] and "ok: ball x 300" in "\n".join(out), out)
got, _ = js("js nothing.here", "js )", "js throw 5", "js hits")
ok("a mistake is told, and the session goes on", len(got) == 4 and all(g.startswith("wrong:") for g in got[:3]) and "nothing" in got[0] and got[3] == "js: 0", got)
ok("  without a place in a file that nobody has", not any(".js" in g for g in got), got)
got, _ = js("js while (true) {}", "js hits"); ok("one without an end is stopped, and after that it says that nobody is left to ask", "2 seconds" in got[0] and "start the test again" in got[-1], got)
t = Test("run", "sh", "-c", """echo '{"children":[]}'; sleep 5"""); out = t.ask("wait 100", "js 1"); t.end()
ok("a program is no script, and that is said", any(l.startswith("wrong:") and "JavaScript" in l for l in out), out)
out, code = test(APP, "wait 50", "js"); ok("without a question it says how", code == 1 and any("js CODE" in l for l in out), out)
end()
