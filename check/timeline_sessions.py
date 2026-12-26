#!/usr/bin/env python3
"""Checks apps/timeline/sessions.py on sessions that we made ourselves, so every expected number is known, and holds its large and its small way
of reading a line against each other."""
import json, os, pathlib, shutil, subprocess, sys, tempfile, time
ROOT = pathlib.Path(__file__).resolve().parent.parent
bad = 0
def ok(what, is_ok, more=""):
    global bad; bad += not is_ok
    print(("ok    " if is_ok else "FAIL  ") + what + ("" if is_ok else f"  {str(more)[:400]}"), flush=True)
(ROOT / "tmp").mkdir(exist_ok=True)
T = pathlib.Path(tempfile.mkdtemp(dir=ROOT / "tmp"))
NOW = 1798200000.0
stamp = lambda t: time.strftime("%Y-%m-%dT%H:%M:%S", time.gmtime(t)) + ".500Z"
P = T / ".claude/projects/-work-shop"; P.mkdir(parents=True)
def line(kind, t, content, **k): return json.dumps({"type": kind, "timestamp": stamp(t), "cwd": "/work/shop", "message": {"role": kind, "content": content}, **k}, separators=(",", ":"), ensure_ascii=False) + "\n"
human = dict(origin={"kind": "human"})
def use(t, id, name): return line("assistant", t, [{"type": "tool_use", "id": id, "name": name, "input": {"a": 'fake "type":"tool_use","id":"no","name":"No"'}}])
def result(t, id, bad=False, size=0): return line("user", t, [{"tool_use_id": id, "type": "tool_result", "content": 'x "timestamp":"2020-01-01T00:00:00.000Z" "is_error":true ' + "y" * size, "is_error": bad}])
def run(*more, now=NOW):
    a = time.time(); r = subprocess.run([sys.executable, str(ROOT / "apps/timeline/sessions.py"), "--home", str(T), "--cache", str(T / "cache"), "--now", str(now), *more], capture_output=True, text=True, timeout=120)
    return (json.loads(r.stdout) if r.returncode == 0 else r), time.time() - a
try:
    t = NOW - 7200
    for size, name in ((0, "small"), (200000, "large")):
        s = line("user", t, "عربي 🚀 " + "please do this " * 20, **human) + use(t + 10, "c1", "Bash") + result(t + 20, "c1", size=size) + use(t + 21, "c2", "Edit") + result(t + 22, "c2", True, size)
        s += line("user", t + 23, [{"type": "text", "text": "<task-notification> no person"}], origin={"kind": "task-notification"})
        s += use(t + 30, "c3", "Bash") + result(t + 1230, "c3", size=size)                       # twenty minutes at work in one call
        s += line("assistant", t + 1240, [{"type": "text", "text": "done"}]) + "{broken\n" + line("user", t + 4000, "and now this", **human) + use(t + 4010, "c4", "AskUserQuestion")
        (P / f"{name}.jsonl").write_text(s)
    d, _ = run()
    by = {s["id"]: s for s in d["sessions"]}
    a, b = by["small"], by["large"]
    calls = lambda s: [[round(c[0] - t, 1), c[1], d["names"][c[2]], c[3]] for c in s["calls"]]
    ok("the calls with their times, names and faults", calls(a) == [[10.5, 10.0, "Bash", 0], [21.5, 1.0, "Edit", 1], [30.5, 1200.0, "Bash", 0]], calls(a))
    ok("a line with a large file is read like a small one", calls(b) == calls(a), calls(b))
    ok("only a person's words, cut at 80", [len(x[1]) for x in a["asks"]] == [80, 12] and a["asks"][0][1].startswith("عربي 🚀 please"), a["asks"])
    ok("a long call is work and a long silence is not", [[round(x - t) for x in w] for w in a["work"]] == [[0, 1240], [4000, 4010]] and a["work"] == b["work"], a["work"])
    ok("what still runs is told", [[round(r[0] - t), d["names"][r[1]]] for r in a["running"]] == [[4010, "AskUserQuestion"]], a["running"])
    before = json.dumps(run()[0]); ok("a second time says the same", before == json.dumps(run()[0]))
    with open(P / "small.jsonl", "a") as f: f.write(result(t + 4100, "c4") + use(t + 4101, "c5", "Read")[:50])
    n = {s["id"]: s for s in run()[0]["sessions"]}["small"]
    ok("what is new is added, and half a line waits", len(n["calls"]) == 4 and n["calls"][3][1] == 90.0 and not n["running"], n)
    with open(P / "small.jsonl", "a") as f: f.write(use(t + 4101, "c5", "Read")[50:])
    ok("the other half completes it", len({s["id"]: s for s in run()[0]["sessions"]}["small"]["running"]) == 1)
    h = P / "small/subagents"; h.mkdir(parents=True); (h / "agent-1.jsonl").write_text(use(t + 40, "s1", "Bash") + result(t + 50, "s1"))
    ok("helpers are counted with their session", [round(x - t) for x in {s["id"]: s for s in run()[0]["sessions"]}["small"]["helpers"][0][:2]] == [40, 50])
    ok("days are kept to", run("--days", "0.01")[0]["sessions"] == [])
    ok("no folder is no fault", run("--home", str(T / "none"))[0]["sessions"] == [])
    big = "".join(use(t + i, f"b{i}", "Bash") + result(t + i + 0.5, f"b{i}", size=20000) for i in range(6000)); (P / "big.jsonl").write_text(big)
    _, first = run(); _, again = run()
    ok(f"{len(big) >> 20} MB take {first:.1f} s and then {again:.1f} s", first < 20 and again < 3)
finally:
    shutil.rmtree(T, ignore_errors=True)
print(f"{bad} failed"); sys.exit(bad > 0)
