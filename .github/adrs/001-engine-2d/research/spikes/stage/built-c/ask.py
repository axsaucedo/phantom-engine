"""Shows the questions agents have for their owner. Run: stage run --every 1 python3 app/ask.py"""
import json, os, sys, textwrap

FILE = os.path.join(os.path.dirname(os.path.abspath(__file__)), "questions.json")
WIDTH = 1100
data = {"questions": []}
last = None

def load():
    global data
    try:
        with open(FILE) as f:
            data = json.load(f)
    except (OSError, ValueError):
        pass  # half written by another program: keep what we have, try next tick

def save():
    with open(FILE + ".tmp", "w") as f:
        json.dump(data, f, indent=1)
    os.replace(FILE + ".tmp", FILE)

def text(s, **kw):
    return {"kind": "text", "text": s, **kw}

def lines(s, **kw):
    return [text(l, **kw) for l in textwrap.wrap(s, 70) or [""]]

def card(q):
    done = q["answer"] is not None
    kids = [text(q["from"], size=20, color="dim" if done else "blue", bold=True),
            {"gap": 4, "children": lines(q["text"], size=22 if done else 28)}]
    if done:
        kids.append(text("Answered: " + q["answer"], size=22, color="purple", bold=True))
    else:
        kids.append({"flow": "right", "gap": 16, "children": [
            {"id": q["id"] + "/" + a, "card": True, "click": True, "pad": 14, "w": 140, "align": "center",
             "children": [text(a, size=24, bold=True, color="neon")]} for a in q["answers"]]})
    c = {"id": q["id"], "card": True, "w": WIDTH, "pad": 20 if done else 28, "gap": 10 if done else 16,
         "quiet": done, "children": kids}
    if not done:
        c["state"] = "blocked"
    return c

def show():
    global last
    qs = data["questions"]
    waiting = [q for q in qs if q["answer"] is None]
    answered = [q for q in qs if q["answer"] is not None]
    scene = [text("Questions for you", size=36, bold=True),
             text(f"{len(waiting)} waiting" if waiting else "Nothing waits on you", size=24,
                  color="amber" if waiting else "dim"),
             *map(card, waiting)]
    if answered:
        scene += [text("Answered", size=26, color="dim"), *map(card, answered)]
    out = json.dumps({"gap": 20, "pad": 30, "children": scene})
    if out != last:
        print(out, flush=True)
        last = out

load()
show()
for line in sys.stdin:
    e = json.loads(line)
    load()
    if e["event"] == "click" and "/" in e["id"]:
        qid, answer = e["id"].split("/", 1)
        for q in data["questions"]:
            if q["id"] == qid and q["answer"] is None:
                q["answer"] = answer
                save()
    show()
