#!/usr/bin/env python3
"""The tab that is always on, in the smallest form: an agent's pane and the map beside it, in a ph of our own. tab.py STAGE
The agent is made up: a shell that says its state as ph is told by OSC 7501. Ends with what was seen."""
import os, pathlib, re, shutil, sys, time
HERE = pathlib.Path(__file__).resolve().parent
sys.path.insert(0, str(HERE.parent / "shared"))
import measure

bad = 0
def ok(what, is_ok, more=""):
    global bad
    bad += not is_ok
    print(("ok    " if is_ok else "FAIL  ") + what, "" if is_ok else more)

with measure.ph_window() as (ph, t, daemon):
    env = f"PH_BIN={measure.PH} "
    app = measure.TMP / "map.py"
    shutil.copy(HERE / "map.py", app)
    agent = ph("new", "-n", "conductor", "--", "/bin/sh")
    log = measure.TMP / "said"
    # A program that writes down each scene on its way, so that what was shown can be read.
    tee = measure.TMP / "tee.sh"
    tee.write_text(f"#!/bin/sh\nexport {env}\n/usr/bin/python3 {app} | /usr/bin/tee -a {log}\n")
    tee.chmod(0o755)
    side = ph("new", "--right", agent, "--", sys.argv[1], "run", "--every", "1", "--watch", str(app), str(tee))
    time.sleep(2)
    print("panes:", agent, side)
    scenes = lambda: log.read_text().splitlines() if log.exists() else []
    said = measure.TMP / "state.sh"
    said.write_text("printf '\\033]7501;state=%s\\033\\\\' $1\n")
    say = lambda s: ph("send", agent, f"/bin/sh {said} {s}", "--enter")
    before = len(scenes())
    start = time.time()
    say("working")
    while time.time() - start < 5 and not any('"live": true' in s for s in scenes()[before:]):
        time.sleep(0.02)
    ok(f"the map shows the state of the agent beside it, after {time.time() - start:.1f} s", any('"live": true' in s for s in scenes()[before:]), (scenes()[-1:], ph("ls", "--json")[:600]))
    # The agent changes the picture: it edits the program from its own pane.
    before, start = len(scenes()), time.time()
    ph("send", agent, f"/usr/bin/sed -i '' 's/ agents\"/ agents, seen by conductor\"/' {app}", "--enter")
    while time.time() - start < 5 and not any("seen by conductor" in s for s in scenes()[before:]):
        time.sleep(0.02)
    ok(f"the agent changes the program and the picture follows, after {time.time() - start:.1f} s", any("seen by conductor" in s for s in scenes()[before:]), scenes()[-1:])
    ok("the picture stands beside the shell in one tab", b"\x1b_G" in b"".join(b for _, b in t.all))
sys.exit(bad > 0)
