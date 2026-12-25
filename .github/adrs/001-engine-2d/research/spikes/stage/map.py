#!/usr/bin/env python3
"""The map of the agents as an application of stage: stage run python3 map.py [FILE with what "ph ls --json" prints]"""
import json, os, selectors, subprocess, sys

def agents():
    if len(sys.argv) > 1:
        panes = json.load(open(sys.argv[1]))
    else:
        panes = json.loads(subprocess.run([os.environ.get("PH_BIN", "ph"), "ls", "--json"], capture_output=True, text=True, check=True).stdout)
    return [p for p in panes if p["state"] not in ("none", "")]

def card(a):
    waits = a["state"] in ("blocked", "error")
    return {"id": a["pane"], "card": True, "w": 380, "state": a["state"], "live": a["state"] == "working", "quiet": a["state"] == "idle", "click": True, "children": [
        {"flow": "right", "align": "center", "children": [
            {"kind": "sign", "state": a["state"]},
            {"kind": "text", "text": a["pane"], "bold": True, "size": 28, "w": 300}]},
        {"kind": "text", "text": a["message"] or a["program"], "size": 20, "w": 340, "color": "ink" if waits else "dim"}]}

def scene(all):
    names = {a["pane"] for a in all}
    links = [{"kind": "link", "from": a["parent"], "to": a["pane"], "state": a["state"], "live": a["state"] == "working"} for a in all if a["parent"] in names]
    waiting = [a["pane"] for a in all if a["state"] == "blocked"]
    return {"gap": 40, "children": [
        {"kind": "text", "size": 32, "bold": True, "text": f"{len(all)} agents", "color": "ink"},
        {"kind": "text", "text": "Waiting for you: " + ", ".join(waiting) if waiting else "Nobody waits for you", "color": "amber" if waiting else "dim"},
        {"flow": "graph", "children": [card(a) for a in all] + links}]}

last = None
wait = selectors.DefaultSelector()
wait.register(sys.stdin, selectors.EVENT_READ)
while True:
    now = scene(agents())
    if now != last:
        print(json.dumps(now), flush=True)
        last = now
    if wait.select(1):
        line = sys.stdin.readline()
        if not line:
            break
        e = json.loads(line)
        if e["event"] == "click" and len(sys.argv) == 1:
            subprocess.run([os.environ.get("PH_BIN", "ph"), "focus", e["id"]])
