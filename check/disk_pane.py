#!/usr/bin/env python3
"""examples/disk in a terminal of our own, with a scanner that takes its time: what a test cannot try, since a scan is over there before the next key."""
import os, pathlib, signal, sys, time
ROOT = pathlib.Path(__file__).resolve().parent.parent
os.environ.setdefault("E2D", str(ROOT / "tmp/target/release/e2d"))
sys.path.insert(0, str(ROOT / "check"))
from lib import *
APP = os.environ.get("APP", str(ROOT / "examples/disk/disk.js"))
T = folder()
pid, data = T / "pid", T / "data.json"
export = lambda *files: "[1,2,{\"progname\":\"x\"},\n" + "[" + ",\n".join(json.dumps(f) for f in ({"name": "/a", "dsize": 0},) + files) + "]]"
slow = T / "slow.sh"
slow.write_text(f'#!/bin/sh\necho $$ > {pid}\nsleep "$(cat {T}/wait)"\ncat {data}\n')
slow.chmod(0o755)
os.environ["PHOOTPRINT"] = str(slow)

(T / "wait").write_text("0")
data.write_text(export({"name": "b.js", "dsize": 4096}))
p = Pane(APP, str(T), cols=100, rows=30, cell=(16, 33))
p.go(2.5)
(T / "wait").write_text("1")
data.write_text(export())
p.type("r"); p.go(0.4); p.type("c"); p.go(0.4)
p.go(2)
pid.unlink()
p.type("r"); p.go(2)
ok("a path that is open closes when the scan finds nothing, so the next key is heard", pid.exists())

# A scan that goes on when the pane ends must end with it, however it ends.
(T / "wait").write_text("60")
for how in "ctrl-c", "SIGTERM", "a closed terminal":
    pid.unlink(missing_ok=True)
    if p.code is not None:
        p = Pane(APP, str(T), cols=100, rows=30, cell=(16, 33))
        p.go(2)
    else:
        p.type("r"); p.go(1)
    p.size(60, 41); p.go(0.5); p.size(100, 30); p.go(0.5)
    n = int(pid.read_text())
    began = there(n)
    if how == "ctrl-c": p.type("\x03")
    elif how == "SIGTERM": os.kill(p.pid, signal.SIGTERM)
    else: os.close(p.fd)
    if how == "a closed terminal":
        gone = False
        for _ in range(80):
            if os.waitpid(p.pid, os.WNOHANG)[0]: gone, p.code = True, 0; break
            time.sleep(0.1)
    else:
        gone = p.gone()
        ok(f"{how}: the terminal is given back", b"\x1b[?1049l" in p.got[-4000:] and b"\x1b[?25h" in p.got[-4000:], p.got[-300:])
    time.sleep(0.5)
    ok(f"{how}: it ends, and the scan with it", began and gone and not there(n), (began, gone, there(n)))
p.kill()
end()
