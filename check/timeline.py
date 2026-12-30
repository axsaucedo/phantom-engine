#!/usr/bin/env python3
"""Checks examples/timeline from outside with data that we make: timeline.test on its sample, then no, broken and much data, a file that changes, the
whole way from session files to the picture, and round hours over both changes of summer time. The program is E2D or the one that make build made."""
import json, os, pathlib, re, shutil, subprocess, sys, tempfile, time
from datetime import datetime, timezone
from zoneinfo import ZoneInfo
ROOT = pathlib.Path(__file__).resolve().parent.parent
APP = ROOT / "examples/timeline"
bad = 0
def ok(what, is_ok, more=""):
    global bad; bad += not is_ok
    print(("ok    " if is_ok else "FAIL  ") + what + ("" if is_ok else f"  {str(more)[:900]}"), flush=True)
E2D = os.environ.get("E2D") or str(ROOT / "tmp/target/release/e2d")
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
    words = (APP / "timeline.test").read_text(); code, out = test(words, "--data", APP / "sample.json"); n = len(re.findall("^expect ", words, re.M))
    ok(f"timeline.test on the sample, {n} expectations", code == 0 and 0 < n == len(re.findall("^ok: ", out, re.M)), "\n".join(l for l in out.splitlines() if not l.startswith("ok:")))
    ok("q ends it, and in a search it is a letter", test("key /\nkey q\nwait 100\nexpect text \"No session has these words in it\"\nkey Enter\nkey q\nwait 100\n", "--data", APP / "sample.json")[1].count("quit: 0") == 1)
    holds("no sessions", 'expect text "No session of Claude Code in the last 7 days"\nkey j\nkey n\nkey a\nkey Enter\nwheel 700,700 1\nexpect rest\n' + SIZES, "--data", data("none.json", []))
    (T / "torn.json").write_text('{"now": 17')
    holds("half a file", 'expect text "is no list of sessions"\nkey 0\nkey j\n' + SIZES, "--data", T / "torn.json")
    holes = [dict(id="x", work=[[NOW - 100, NOW - 50]]), dict(id="y"), None, dict(id="z", project="", work=[[NOW - 900, NOW - 800]], calls=[[NOW - 880, 1, 99, 1]], asks=[[NOW - 900, None]], running=[[NOW - 500, 3]])]
    holds("sessions with holes", 'expect text "2 sessions"\nkey j\nkey j\nkey Enter\nwait 250\nexpect text "(no words)"\n' + SIZES, "--data", data("holes.json", holes))

    lane = lambda i, **k: dict(dict(id=str(i), project="/a", title=f"lane {i}", work=[[NOW - 900, NOW - 100]]), **k)
    holds("names that are the same have the time beside them", 'expect text "twin  13:45"\nexpect text "twin  13:30"\nexpect no text "lane 3  "\n', "--data", data("twins.json", [lane(1, title="twin"), lane(2, title="twin", work=[[NOW - 1800, NOW]]), lane(3)]))
    # Which lane lies under the pointer is read from the scene itself, before the click.
    many = data("many.json", [lane(i, asks=[[NOW - 500, f"asked in lane {i}"]]) for i in range(60)]); typed = "wait 300\nkey /\nkey l\nwait 100\nwheel 100,600 1\nwait 300\n"
    _, out = test(typed + "find lane\n", "--data", many); y, name = next((int(y) + 10, n) for y, n in re.findall(r'^text \S+ from [\d.]+,(\d+) to \S+ on the stage "lane (\d+)"', out, re.M) if int(y) > 600)
    holds("a click while words are typed for finding opens the lane under the pointer", typed + f'click 100,{y}\nwait 300\nexpect text "asked in lane {name}"\n', "--data", many)
    holds("a step from mark to mark brings the lane into view", 'wait 300\nkey j\nwait 300\nexpect text "lane 0"\nwheel 100,600 9\nwait 300\nexpect no text "lane 0"\nkey a\nwait 300\nexpect text "lane 0"\n', "--data", data("far.json", [lane(f"{i} of far", title=f"lane {i}" + " of far" * (i > 0), asks=[[NOW - 500, "hello"]]) for i in range(100)]))
    asks = dict(waits=["Read"]); f = data("wait.json", [lane(1, running=[[NOW - 7200, 1]], work=[[NOW - 9000, NOW - 7200]])]); f.write_text(json.dumps({**json.loads(f.read_text()), **asks}))
    holds("who waits is here for as long as he waits", 'expect text "1 waiting for you"\n' + "key +\n" * 12 + 'wait 250\nexpect no text "‹"\nexpect no hints\n', "--data", f)
    few = [[NOW - 500 + i / 10, 0.1, 0, int(i == 50)] for i in range(100)]
    _, out = test("key 0\nwait 250\ntree\n", "--data", data("red.json", [lane(1, calls=few)])); red = re.search(r'path n\d+ at \S+ d="([^"]*)[^\n]* fill="#ff3b4e"', out)
    ok("one failure among a hundred calls is a small part of the mark", red and "v4h" in red[1], red and red[1])
    holds("what said no is not a failure", 'key Enter\nwait 250\nexpect no text "failed 1"\nkey Backspace\nwait 250\nkey n\nwait 250\nexpect text "Bash said no"\n', "--data", data("no.json", [lane(1, calls=[[NOW - 500, 1, 0, 2]])]))
    lanes = [lane(i, project=f"/a/{i % 200}", work=[[NOW - 900 - i * 200, NOW - 100 - i * 200]]) for i in range(3000)]
    holds("3,000 sessions, to the last", 'key End\nwait 250\nexpect text "lane 2999"\nexpect no hints\nsize 60x41\nkey End\nwait 250\nexpect text "lane 2999"\nkey Home\nwait 250\nexpect text "lane 0"\nexpect no text "lane 2999"\n', "--data", data("lanes.json", lanes))
    said = [lane(1, work=[[NOW - 600000, NOW]], asks=[[NOW - 600000 + i * 200, f"request {i} of many"] for i in range(3000)])]
    code, out = test('key Enter\nwait 250\nkey End\nwait 250\nexpect text "request 2999 of many"\nkey A\nwait 250\nkey a\nwait 250\nkey Home\nwait 250\nexpect text "Calls"\n'.replace('expect text "Calls"', 'expect text "What was asked"') + "size 100x31\nkey A\nwait 250\ntree\n", "--data", data("said.json", said))
    side = re.search(r"group n\d+ at ([\d.]+),\S+ clip=true height=\S+ visible=true", out); tip = re.search(r'group n\d+ at ([\d.]+),\S+ visible=true\n +rect \S+ at 0.0,0.0 fill="#1d1034"[^\n]* width=([\d.]+)', out)
    ok("3,000 requests in a story, and the tip stays off it", code == 0 and side and tip and float(tip[1]) + float(tip[2]) <= float(side[1]), (code, side and side[1], tip and tip.groups(), [l for l in out.splitlines() if l.startswith("wrong")]))
    holds("a very small pane", 'size 30x12\nexpect text "Agents"\nkey Enter\nwait 250\nexpect no hints\n', "--data", data("tiny.json", [lane(1, work=[[NOW - 500000, NOW]], calls=[[NOW - 400000 + i, 1, 0, 0] for i in range(12000)])]))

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
    # How often it reads: with a stand-in for python3 that counts, and one session at work.
    (T / "bin").mkdir(); (T / "bin/python3").write_text(f'#!/bin/sh\necho x >> {T}/reads\ncat {data("work.json", [dict(id="a", project="/work/a", title="one", live=True, work=[[NOW - 900, NOW]], calls=[], asks=[])])}\n'); (T / "bin/python3").chmod(0o755)
    was = os.environ["PATH"]; os.environ["PATH"] = f"{T}/bin:{was}"
    def reads(s): (T / "reads").write_text(""); c, out = test(s); return len((T / "reads").read_text().split())
    first, later, back = reads("wait 240000\n"), reads("wait 1200000\n"), reads("wait 1200000\nkey l\nwait 240000\n")
    os.environ["PATH"] = was
    ok("it reads four times a minute while there is a hand, and once a minute after five without", 14 <= first <= 18 and 30 <= later <= 38 and back - later >= 10, (first, later, back))
finally:
    shutil.rmtree(T, ignore_errors=True)
print(f"{bad} failed"); sys.exit(bad > 0)
