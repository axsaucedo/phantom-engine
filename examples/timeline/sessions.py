#!/usr/bin/env python3
"""What the sessions of Claude Code did, as times and names: sessions.py [--home DIR] [--days N] [--cache DIR]

It reads the session files and never writes to them. For each it keeps a summary in the cache with how far it has read, so that the next time only
what is new is read. Of what was said it keeps the first 80 characters of what the person asked, and nothing else."""
import argparse, concurrent.futures, glob, hashlib, json, os, re, sys, time
from calendar import timegm

VERSION = 5
# A session that was silent for longer than this, with no call running, was not at work.
PAUSE = 300
# Calls that wait for the person.
WAITS = {"AskUserQuestion", "ExitPlanMode"}
STAMP = re.compile(rb'"timestamp":"(\d{4}-\d\d-\d\dT[\d:.]+)')
CALL = re.compile(rb'"type":"tool_use","id":"([^"]+)","name":"([^"]+)"')
RESULT = re.compile(rb'"tool_use_id":"([^"]+)"')
TAG = re.compile(r"</?[a-z][\w-]*([^<>]*>|$)", re.I)


def seconds(s):
    """Seconds since 1970 of "2026-12-25T21:55:25.180Z"."""
    whole = timegm((int(s[:4]), int(s[5:7]), int(s[8:10]), int(s[11:13]), int(s[14:16]), int(s[17:19])))
    return round(whole + float("0." + (s[20:].rstrip("Z") or "0")), 1) if len(s) > 20 else whole


def fresh():
    return {"v": VERSION, "at": 0, "cwd": "", "title": "", "asks": [], "calls": [], "open": {}, "seen": []}


def event(s, t):
    """A sign of life. Stretches that touch become one."""
    if s["seen"] and t - s["seen"][-1][1] <= PAUSE:
        s["seen"][-1][1] = max(t, s["seen"][-1][1])
    else:
        s["seen"].append([t, t])


def close(s, id, t, failed):
    if id in s["open"]:
        began, name = s["open"].pop(id)
        s["calls"].append([began, round(max(0, t - began), 1), name, failed, id])
        # It was at work all the time that the call ran, unless the call waited for the person.
        if name not in WAITS and s["seen"]:
            s["seen"][-1][1] = max(s["seen"][-1][1], began)
            if t - s["seen"][-1][1] > PAUSE:
                s["seen"][-1][1] = t


def fault(e, b):
    """1 for a call that failed, 2 for one that said no: it was declined, forbidden or stopped, or a search ended with 1 and no word since nothing matched."""
    if not b.get("is_error"):
        return 0
    said = b.get("content")
    if isinstance(said, list):
        said = " ".join(str(x.get("text", "")) for x in said if isinstance(x, dict))
    return 2 if e.get("toolDenialKind") or str(said).strip() == "Exit code 1" else 1


def small(s, e):
    kind, t = e.get("type"), e.get("timestamp")
    if e.get("forkedFrom"):
        return   # a session that goes on from another begins with a copy of it, which was not done twice
    a = e.get("attachment") or {}
    if a.get("type") == "queued_command" and (a.get("origin") or {}).get("kind") == "human":
        # What he typed while the agent was at work stands only here.
        kind, t, e = "user", a.get("timestamp") or t, {"message": {"content": a.get("prompt")}, "origin": a["origin"], "cwd": e.get("cwd")}
    if kind == "custom-title":
        s["title"] = str(e.get("customTitle") or "")[:80]
    if kind not in ("user", "assistant") or not isinstance(t, str):
        return
    t, content = seconds(t), (e.get("message") or {}).get("content")
    s["cwd"] = s["cwd"] or e.get("cwd") or ""
    blocks = content if isinstance(content, list) else [{"type": "text", "text": content or ""}]
    blocks = [b for b in blocks if isinstance(b, dict)]
    for b in blocks:
        if b.get("type") == "tool_result":
            close(s, b.get("tool_use_id"), t, fault(e, b))
        elif b.get("type") == "tool_use" and kind == "assistant":
            s["open"][b.get("id")] = [t, str(b.get("name"))]
    if kind == "user" and not e.get("isMeta") and not e.get("isSidechain") and not any(b.get("type") == "tool_result" for b in blocks):
        by = (e.get("origin") or {}).get("kind")
        text = " ".join(str(b.get("text", "")) for b in blocks if b.get("type") == "text")
        # Older files do not say who spoke. What a program put there begins with a tag.
        if by == "human" or (by is None and text.strip() and not text.lstrip().startswith(("<", "[Request interrupted", "This session is being continued", "Caveat:"))):
            s["asks"].append([t, " ".join(TAG.sub(" ", text).split())[:80]])
    event(s, t)


def large(s, line):
    """A line with a whole file in it. Only the few words that matter are looked for, since text in it has its quotes escaped."""
    stamps = STAMP.findall(line)
    if not stamps or b'"forkedFrom":{' in line:
        return
    # Results can have times of their own. The line's is the first that does not go back.
    times = [seconds(x.decode()) for x in stamps]
    last = s["seen"][-1][1] if s["seen"] else 0
    t = min((x for x in times if x >= last), default=times[-1])
    if b'"type":"assistant"' in line:
        for id, name in CALL.findall(line):
            s["open"][id.decode()] = [t, name.decode()]
    for id in RESULT.findall(line):
        close(s, id.decode(), t, 0 if b'"is_error":true' not in line else 2 if b'"toolDenialKind":' in line else 1)
    event(s, t)


def summary(path, cache):
    """The summary of one file, from the cache as far as it goes. None if the file cannot be read."""
    kept = os.path.join(cache, hashlib.sha1(path.encode("utf-8", "surrogateescape")).hexdigest() + ".json")
    try:
        with open(kept) as f:
            s = json.load(f)
        if s.get("v") != VERSION:
            s = fresh()
    except (OSError, ValueError):
        s = fresh()
    try:
        size = os.path.getsize(path)
        if size < s["at"]:
            s = fresh()   # another file under the old name
        at = s["at"]
        if size > at:
            with open(path, "rb") as f:
                f.seek(s["at"])
                for line in f:
                    if not line.endswith(b"\n"):
                        break   # still being written
                    s["at"] += len(line)
                    if b'"type":"user"' in line or b'"type":"assistant"' in line or b'"type":"custom-title"' in line[:400] or b'"customTitle"' in line[:400] or b'"queued_command"' in line:
                        # A request can be as large, by a picture that was put into it.
                        if len(line) > 60000 and (b'"tool_use_id":"' in line or b'"type":"assistant"' in line):
                            large(s, line)
                        else:
                            try:
                                small(s, json.loads(line))
                            except (ValueError, TypeError, AttributeError):
                                pass   # one line that is broken does not spoil the rest
    except OSError:
        return None
    if s["at"] > at:
        try:
            with open(kept + f".{os.getpid()}", "w") as f:
                json.dump(s, f, separators=(",", ":"))
            os.replace(kept + f".{os.getpid()}", kept)
        except OSError:
            pass   # a full disk costs time, not the sessions
    return s


def open_now(home):
    """The sessions that a running Claude Code has open, by its own word: id and "busy" or "idle"."""
    said = {}
    for f in glob.glob(os.path.join(glob.escape(home), ".claude/sessions/*.json")):
        try:
            with open(f) as g:
                d = json.load(g)
            os.kill(int(d["pid"]), 0)   # asks only whether it is there
            said[d["sessionId"]] = d.get("status")
        except (OSError, ValueError, KeyError, TypeError):
            pass
    return said


def files(home, since):
    """The session files that changed since then, and those of their helpers."""
    try:
        projects = [p for p in os.scandir(os.path.join(home, ".claude/projects")) if p.is_dir()]
    except OSError:
        return
    for p in projects:
        try:
            for f in os.scandir(p.path):
                if f.name.endswith(".jsonl") and f.stat().st_mtime >= since:
                    yield f.path, None
                    try:
                        for a in os.scandir(os.path.join(p.path, f.name[:-6], "subagents")):
                            if a.name.endswith(".jsonl") and a.stat().st_mtime >= since:
                                yield a.path, f.path
                    except OSError:
                        pass
        except OSError:
            pass


def main():
    p = argparse.ArgumentParser(description="What the sessions of Claude Code did, as times and names.")
    p.add_argument("--home", default=os.path.expanduser("~"))
    p.add_argument("--days", type=float, default=7)
    p.add_argument("--cache", default=os.path.expanduser("~/Library/Caches/e2d-timeline"))
    p.add_argument("--now", type=float, default=0, help=argparse.SUPPRESS)
    a = p.parse_args()
    now = a.now or time.time()
    since = now - a.days * 86400
    os.makedirs(a.cache, exist_ok=True)
    found = sorted(files(a.home, since))
    # Two at once: more would only crowd the disk and the owner's other work.
    with concurrent.futures.ProcessPoolExecutor(2) as pool:
        all = dict(zip([f for f, _ in found], pool.map(summary, [f for f, _ in found], [a.cache] * len(found), chunksize=4)))
    names, sessions, helpers, held, counted = {}, {}, {}, open_now(a.home), set()
    # A session that goes on from another can begin with a copy of it that says nothing of that. The one that ended first is where a call was made.
    for path, parent in sorted(found, key=lambda f: all[f[0]]["seen"][-1][1] if all[f[0]] and all[f[0]]["seen"] else 0):
        s = all[path]
        if not s or not s["seen"]:
            continue
        if parent:
            helpers.setdefault(parent, []).append([s["seen"][0][0], s["seen"][-1][1], len(s["calls"])])
            continue
        calls = [[t, d, names.setdefault(n, len(names)), bad] for t, d, n, bad, id in s["calls"] if t + d >= since and id not in counted]
        counted.update(c[4] for c in s["calls"])
        running = [[t, names.setdefault(n, len(names))] for t, n in s["open"].values() if t >= since]
        last = s["seen"][-1][1]
        if last >= since:
            id = os.path.basename(path)[:-6]
            sessions[path] = {"id": id, "project": s["cwd"], "title": s["title"], "work": [w for w in s["seen"] if w[1] >= since], "asks": sorted(x for x in s["asks"] if x[0] >= since),
                "calls": calls, "running": running if id in held or now - last < 3600 else [], "live": held[id] == "busy" if held.get(id) else now - s["seen"][-1][1] < 120}
    for path, s in sessions.items():
        s["helpers"] = sorted(h for h in helpers.get(path, []) if h[1] >= since)
    out = sorted(sessions.values(), key=lambda s: -s["work"][-1][1])
    json.dump({"now": round(now, 1), "since": round(since, 1), "names": list(names), "waits": sorted(WAITS), "sessions": out}, sys.stdout, separators=(",", ":"))


if __name__ == "__main__":
    main()
