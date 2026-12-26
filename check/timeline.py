#!/usr/bin/env python3
"""Checks apps/timeline from outside with data that we make: timeline.test on its sample, then no, broken and much data, a file that changes, the
whole way from session files to the picture, and round hours over both changes of summer time. The program is E2D or tmp/judge/e2d of the main checkout."""
import json, os, pathlib, re, shutil, subprocess, sys, tempfile, time
from datetime import datetime, timezone
from zoneinfo import ZoneInfo
ROOT = pathlib.Path(__file__).resolve().parent.parent
APP = ROOT / "apps/timeline"
bad = 0
def ok(what, is_ok, more=""):
    global bad; bad += not is_ok
    print(("ok    " if is_ok else "FAIL  ") + what + ("" if is_ok else f"  {str(more)[:900]}"), flush=True)
main = pathlib.Path(subprocess.run(["git", "-C", str(ROOT), "rev-parse", "--path-format=absolute", "--git-common-dir"], capture_output=True, text=True).stdout.strip()).parent
E2D = os.environ.get("E2D") or str(main / "tmp/judge/e2d")
def test(script, *args, zone="Europe/Berlin"):
    r = subprocess.run([E2D, "test", str(APP / "timeline.js"), *map(str, args)], input=script, capture_output=True, text=True, timeout=120, env={**os.environ, "TZ": zone})
    return r.returncode, "\n".join(l for l in r.stdout.splitlines() if not l.startswith("event:")) + r.stderr
def holds(what, script, *args, **k): c, out = test(script, *args, **k); ok(what, c == 0, "\n".join(l for l in out.splitlines() if not l.startswith("ok:")))
(ROOT / "tmp").mkdir(exist_ok=True)
T = pathlib.Path(tempfile.mkdtemp(dir=ROOT / "tmp"))
SIZES = "".join(f"size {s}\nwait 50\nexpect no hints\n" for s in ("149x50", "211x61", "100x31", "60x41", "40x71"))
NOW = 1792933200
def data(name, sessions, now=NOW, days=7): f = T / name; f.write_text(json.dumps(dict(now=now, since=now - days * 86400, names=["Bash", "Read"], waits=[], sessions=sessions))); return f
try:
    holds("timeline.test on the sample", (APP / "timeline.test").read_text(), "--data", APP / "sample.json")
    holds("no sessions", 'expect text "No session of Claude Code in the last 7 days"\nkey j\nkey n\nkey a\nkey Enter\nwheel 700,700 1\nexpect rest\n' + SIZES, "--data", data("none.json", []))
    (T / "torn.json").write_text('{"now": 17')
    holds("half a file", 'expect text "is no list of sessions"\nkey 0\nkey j\n' + SIZES, "--data", T / "torn.json")
    holes = [dict(id="x", work=[[NOW - 100, NOW - 50]]), dict(id="y"), None, dict(id="z", project="", work=[[NOW - 900, NOW - 800]], calls=[[NOW - 880, 1, 99, 1]], asks=[[NOW - 900, None]], running=[[NOW - 500, 3]])]
    holds("sessions with holes", 'expect text "2 sessions"\nkey j\nkey j\nkey Enter\nwait 250\nexpect text "(no words)"\n' + SIZES, "--data", data("holes.json", holes))

    # What was there stays when the file is torn for a moment, and what comes is taken in.
    f = data("live.json", [dict(id="x", project="/a/one", title="first one", work=[[NOW - 9000, NOW - 5000]])]); more = data("more.json", [dict(id="n", project="/a/two", title="second one", work=[[NOW - 300, NOW - 100]]), dict(id="x", project="/a/one", title="first one", work=[[NOW - 9000, NOW - 5000]])])
    holds("the data changes", f'expect text "first one"\ncopy {T}/torn.json {f}\nwait 800\nexpect text "first one"\nexpect text "is no list"\ncopy {more} {f}\nwait 800\nexpect text "second one"\nexpect no text "is no list"\n', "--data", f)

    a, b = (dict(id=i, project="/a/" + i, title=i + " lane", work=[[NOW - 900, NOW - 100]]) for i in ("one", "two")); new = dict(a, id="new", project="/a/new", title="new lane")
    f = data("order.json", [a, b]); more = data("more.json", [new, b, a])
    _, out = test(f"copy {more} {f}\nwait 800\ntexts\n", "--data", f)
    ok("lanes stay where they are and what is new comes to the top", re.findall(r'"(\w+) lane"', out) == ["new", "one", "two"], out)

    big = []
    for i in range(400):
        t = NOW - 9000 - i * 1450
        big.append(dict(id=f"b{i}", project=f"/work/p{i % 23}", title=f"session {i}", work=[[t, t + 9000]], asks=[[t + k * 300, f"request {k}"] for k in range(20)], calls=[[t + k * 36, 20, k % 2, int(k % 19 == 0)] for k in range(250)], live=i < 5))
    _, out = test('size 211x61\nkey 0\nwait 60\ntime\nexpect text "100,000 calls"\nexpect no hints\nwait 300\nkey j\nkey Enter\nwait 300\nexpect no hints\n', "--data", data("big.json", big))
    ms = re.search(r"time: ([\d.]+) ms", out)
    ok(f"400 sessions with 100,000 calls: {ms and ms[1]} ms a frame", ms and float(ms[1]) < 16 and "wrong:" not in out, out)

    # From a session file of Claude Code to the picture.
    P = T / "home/.claude/projects/-work-shop"; P.mkdir(parents=True); now = time.time()
    stamp = lambda t: datetime.fromtimestamp(t, timezone.utc).strftime("%Y-%m-%dT%H:%M:%S.000Z")
    line = lambda kind, t, content, **k: json.dumps({"type": kind, "timestamp": stamp(t), "cwd": "/work/shop", "message": {"role": kind, "content": content}, **k}, separators=(",", ":")) + "\n"
    (P / "one.jsonl").write_text(line("user", now - 600, "paint the shed", origin={"kind": "human"}) + line("assistant", now - 590, [{"type": "tool_use", "id": "q", "name": "AskUserQuestion", "input": {}}]))
    before = (P / "one.jsonl").stat().st_mtime_ns
    holds("a session file is read and nothing is written to it", 'wait 3000\nexpect text "paint the shed"\nexpect text "1 waiting for you"\n', "--home", T / "home", "--cache", T / "cache")
    ok("the file is as it was", (P / "one.jsonl").stat().st_mtime_ns == before and [p.name for p in P.iterdir()] == ["one.jsonl"])

    # Python's own zones say where the round hours are: 1 hour apart in half a day, and 2 in a whole one, where one that summer time leaves out has no mark.
    for zone, y, m, d in (("Europe/Berlin", 2026, 3, 29), ("Europe/Berlin", 2026, 10, 25), ("America/New_York", 2026, 3, 8), ("Asia/Kolkata", 2026, 6, 1)):
        for half, every in ((1, 1), (2, 2)):
            z = ZoneInfo(zone); end = int(datetime(y, m, d, 12, tzinfo=z).timestamp()); span = half * 43200; a = end - span * 0.96; px = (2352 - 460) / span
            _, out = test("tree\n", "--data", data("dst.json", [dict(id="x", project="/a", title="x", work=[[end - 60, end]])], now=end, days=half / 2), zone=zone)
            got = [(float(x), w) for x, w in re.findall(r'text n\d+ at ([\d.]+),[\d.]+ [^\n]*text="(\d\d:\d\d)"', out)]
            want = []
            for t in range(int(a) // 900 * 900, end + 3600, 900):
                l = datetime.fromtimestamp(t, z); x = 460 + (t - a) * px
                if l.minute == 0 and l.hour % every == 0 and (every == 1 or l.fold == 0) and 460 + 32 < x < 2352 - 32: want.append((x, l.strftime("%H:%M")))
            ok(f"{zone} {y}-{m:02}-{d:02}, every {every} h: {len(want)} marks where they belong", [w for _, w in got] == [w for _, w in want] and all(abs(g[0] + 26 - w[0]) < 6 for g, w in zip(got, want)), (got, want))
finally:
    shutil.rmtree(T, ignore_errors=True)
print(f"{bad} failed"); sys.exit(bad > 0)
