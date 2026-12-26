#!/usr/bin/env python3
"""Whether a board does what the brief asks, from outside: board.py E2D BOARD.py TMP. Expected answers are from the brief."""
import json, pathlib, subprocess, sys
e2d, app, tmp = sys.argv[1], sys.argv[2], pathlib.Path(sys.argv[3]); tmp.mkdir(parents=True, exist_ok=True); f = tmp / "board.json"; bad = 0
tasks = [("t1", "Write the parser", "todo", 3), ("t2", "Draw the icons for the side panel and check them at each size, please", "todo", 2), ("t3", "Try it", "todo", 5), ("t4", "Mend the scroll", "doing", 1), ("t5", "Read", "done", 2)]
def go(*c):
    f.write_text(json.dumps({"tasks": [dict(zip(("id", "title", "state", "size"), t)) for t in tasks]}))
    o = subprocess.run([e2d, "--in", str(tmp), "test", "run", "python3", app, str(f)], input="\n".join(("wait 600", *c, "wait 500")) + "\n", capture_output=True, text=True, timeout=60).stdout
    return {t["id"]: t for t in json.loads(f.read_text())["tasks"]}, o
def ok(what, good, more=""):
    global bad; bad += not good; print(("ok    " if good else "FAIL  ") + what, "" if good else str(more)[:300])
t, o = go("click t1", "key ArrowRight"); ok("right moves it", t["t1"]["state"] == "doing", t)
t, o = go("click t1", "key ArrowLeft"); ok("left at the first column stays", t["t1"]["state"] == "todo", t)
t, o = go("click t1", "key ArrowDown", "key ArrowRight"); ok("down selects the one below", t["t2"]["state"] == "doing" and t["t1"]["state"] == "todo", t)
t, o = go("click t3", "key ArrowUp", "key +"); ok("up selects the one above, + makes it larger", t["t2"]["size"] == 3, t)
t, o = go("click t1", *["key +"] * 9); ok("9 is the most", t["t1"]["size"] == 9, t)
t, o = go("click t4", *["key -"] * 3); ok("1 is the least", t["t4"]["size"] == 1, t)
t, o = go("key n"); n = [x for x in t.values() if x["title"] == "New task"]; ok("n makes one", len(t) == 6 and n and n[0]["state"] == "todo" and n[0]["size"] == 1, t)
t, o = go("click t5", "key Backspace"); ok("Backspace removes it", "t5" not in t and len(t) == 4, t)
t, o = go("click t1", "click 4,4", "key ArrowRight"); ok("empty ground lets go", t["t1"]["state"] == "todo", t)
t, o = go("drag t3 col-doing"); ok("a card is dragged into another column", t["t3"]["state"] == "doing", t)
t, o = go("expect text 3", "expect text 10"); ok("number and sum of todo", "wrong" not in o, o)
for s in ("100x31", "149x50", "211x64"):
    t, o = go("size " + s, "wait 300", "hints", f"shot {tmp}/{s}.png"); ok("no hints at " + s, "hints: none" in o, [l for l in o.splitlines() if "hint" in l])
print(bad, "failed")
