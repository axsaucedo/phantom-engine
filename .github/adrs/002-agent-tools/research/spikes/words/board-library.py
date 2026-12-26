"""A board of tasks: board.py FILE"""
import json, os, sys
from e2d import *

FILE = sys.argv[1]
COLUMNS = [("todo", "TO DO", "#00b0ff"), ("doing", "DOING", "#a870ff"), ("done", "DONE", "#2ee6a0")]
STATES = [c[0] for c in COLUMNS]
INK, DIM, PINK = "#f1eaff", "#9d8fc4", "#ff5e87"
EDGE, TOP, HEAD, CARD, STEP, GLIDE = 24, 92, 104, 120, 132, 200

try:
    with open(FILE) as f:
        board = json.load(f)
except FileNotFoundError:
    board = {"tasks": []}
tasks = board["tasks"]
selected = None
first = dict.fromkeys(STATES, 0)  # the first card shown in each column
width = height = 0  # of the pane, kept for drops

def save():
    # Replaced in one step, so that nobody reads half a file.
    with open(FILE + ".new", "w") as f:
        json.dump(board, f, indent=1)
    os.replace(FILE + ".new", FILE)

def column(state):
    return [t for t in tasks if t["state"] == state]

def find(key):
    return next((t for t in tasks if t["id"] == key), None)

def total(some):
    return f"{len(some)} task{'' if len(some) == 1 else 's'} · size {sum(t['size'] for t in some)}"

def card(t, x, y, w, colour):
    on = t["id"] == selected
    pips = [rect(x=20 + i * 18, y=95, width=12, height=8, radius=4, fill=colour if i < t["size"] else "#3a2a5c") for i in range(9)]
    return group(
        rect(width=w, height=CARD, radius=16, fill="#2c1650" if on else "#1c1036",
             stroke=PINK if on else "#3d2870", strokeWidth=3 if on else 2, glow=22 if on else None),
        text(x=20, y=12, width=w - 40, maxLines=2, text=" ".join(t["title"].split()), fontSize=28, lineHeight=1.2, fill=INK),
        pips,
        text(x=w - 20, y=86, text=f"size {t['size']}", align="right", fontSize=22, fill=PINK if on else DIM),
        id=t["id"], x=x, y=y, interactive=True, draggable=True, transition=GLIDE)

def view(size):
    global width, height
    if not size.cols:
        # The pane is not known yet: cards drawn now would glide in from wrong places.
        return stage(background="#0d0718")
    width, height = size.width, size.height
    w = (width - 4 * EDGE) / 3
    tall = height - TOP - 62
    room = max(1, int((tall - HEAD - 34) // STEP))
    nodes = [text(x=EDGE, y=22, text="Task board", fontSize=40, fontWeight=800, fill=INK, glow={"size": 12, "color": "#a870ff", "strength": 0.6}),
             text(x=width - EDGE, y=34, text=total(tasks), align="right", fontSize=28, fill=DIM)]
    cards, lifted = [], []
    for i, (state, name, colour) in enumerate(COLUMNS):
        x = EDGE + i * (w + EDGE)
        own = column(state)
        at = next((n for n, t in enumerate(own) if t["id"] == selected), None)
        start = min(first[state], max(0, len(own) - room))
        if at is not None:
            start = min(at, max(start, at - room + 1))
        first[state] = start
        below = len(own) - start - room
        nodes.append(group(
            rect(width=w, height=tall, radius=22, fill="#140b28", stroke="#2c1d55", strokeWidth=2),
            rect(x=22, width=w - 44, height=4, radius=2, fill=colour, glow=14),
            text(x=22, y=20, text=name, fontSize=32, fontWeight=800, fill=colour),
            text(x=22, y=62, text=total(own), fontSize=26, fill=DIM),
            text(x=w - 22, y=28, text=f"↑ {start} more", align="right", fontSize=22, fill=DIM) if start else None,
            text(x=w / 2, y=HEAD + room * STEP - 6, text=f"↓ {below} more", align="center", fontSize=22, fill=DIM) if below > 0 else None,
            text(x=w / 2, y=HEAD + 40, text="Nothing here", align="center", fontSize=28, fill=DIM) if not own else None,
            id="col-" + state, x=x, y=TOP, interactive=True))
        for n, t in enumerate(own[start:start + room]):
            (lifted if t["id"] == selected else cards).append(card(t, x + 14, TOP + HEAD + n * STEP, w - 28, colour))
    keys = "← → move   ↑ ↓ select   + − size   n new   Backspace remove   drag to move"
    nodes.append(text(x=width / 2, y=height - 42, text=keys, align="center", fontSize=22, fill=DIM))
    # The selected card is last, so that it glides over the others.
    return stage(nodes, cards, lifted, width=width, height=height, background="#0d0718")

def move(t, state):
    if t["state"] != state:
        t["state"] = state
        save()

def on(e):
    global selected
    t = find(selected)
    if e.type in ("click", "pointerdown"):
        if find(e.id):
            selected = e.id
        elif e.type == "click":
            selected = None
    elif e.type == "drop" and find(e.id):
        w = (width - 4 * EDGE) / 3
        middle = e.nodeX + (w - 28) / 2
        i = min(2, max(0, int((middle - EDGE / 2) // (w + EDGE))))
        selected = e.id
        move(find(e.id), STATES[i])
    elif e.type == "key":
        if e.key == "n":
            number = 1
            while find(f"t{number}"):
                number += 1
            selected = f"t{number}"
            tasks.append({"id": selected, "title": "New task", "state": "todo", "size": 1})
            save()
        elif e.key in ("ArrowUp", "ArrowDown"):
            if t:
                own = column(t["state"])
                step = 1 if e.key == "ArrowDown" else -1
                selected = own[min(len(own) - 1, max(0, own.index(t) + step))]["id"]
            else:
                # With nothing selected, start at the first card there is.
                selected = next((c["id"] for s in STATES for c in column(s)), None)
        elif not t:
            return
        elif e.key in ("ArrowLeft", "ArrowRight"):
            i = STATES.index(t["state"]) + (1 if e.key == "ArrowRight" else -1)
            move(t, STATES[min(2, max(0, i))])
        elif e.key in ("+", "=", "-"):
            size = min(9, max(1, t["size"] + (-1 if e.key == "-" else 1)))
            if size != t["size"]:
                t["size"] = size
                save()
        elif e.key == "Backspace":
            own = column(t["state"])
            at = own.index(t)
            tasks.remove(t)
            own.remove(t)
            selected = own[min(at, len(own) - 1)]["id"] if own else None
            save()

run(view, on)
