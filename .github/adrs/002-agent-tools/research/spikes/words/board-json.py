#!/usr/bin/env python3
"""A board of tasks for e2d: board.py FILE"""
import json, os, sys

STATES = ["todo", "doing", "done"]
NAMES = {"todo": "To do", "doing": "Doing", "done": "Done"}
COLOR = {"todo": "#a870ff", "doing": "#00b0ff", "done": "#ff5e87"}
INK, DIM, BG = "#f1eaff", "#a596c4", "#0d0718"

path = sys.argv[1]
tasks, selected, top, error = [], None, None, ""
width, height = 1600, 1000


def load():
    """Read anew before each event, so a change by someone else is not overwritten."""
    global tasks, error
    try:
        with open(path, encoding="utf-8") as f:
            found = json.load(f)["tasks"]
        for t in found:
            t["id"], t["title"], t["size"] = str(t["id"]), str(t["title"]), int(t["size"])
            if t["state"] not in STATES:
                raise ValueError(f"unknown state {t['state']!r}")
        tasks, error = found, ""
    except FileNotFoundError:
        tasks, error = [], ""
    except (OSError, ValueError, KeyError, TypeError) as e:
        error = f"Cannot read {os.path.basename(path)}: {e}"


def save():
    global error
    try:
        with open(path + ".new", "w", encoding="utf-8") as f:
            json.dump({"tasks": tasks}, f, indent=1)
        os.replace(path + ".new", path)
    except OSError as e:
        error = f"Cannot write {os.path.basename(path)}: {e}"


def layout():
    k = max(1.0, min(1.35, width / 2400))
    margin, gap = 28 * k, 24 * k
    cw = (width - 2 * margin - 2 * gap) / 3
    return k, margin, gap, cw


def clean(s):
    return "".join(c if c.isprintable() else " " for c in s)


def label(x, y, s, size, fill, **more):
    return {"type": "text", "x": x, "y": y, "text": s, "fontSize": size, "fill": fill, **more}


def card(t, x, y, w, h, k, lines):
    on, color = t["id"] == selected, COLOR[t["state"]]
    pad, badge = 18 * k, 21 * k
    title, room = clean(t["title"]), w - pad * 2 - badge * 2 - 14 * k
    short = lines == 1 or len(title) * 14 * k < room  # surely one line: put it in the middle
    ty = (h - 32 * k) / 2 if short else 14 * k
    box = {"type": "rect", "width": w, "height": h, "radius": 14 * k,
           "fill": "#2c1650" if on else "#1d1035",
           "stroke": color if on else "#3d2766", "strokeWidth": 3 if on else 1.5}
    if on:
        box["glow"] = {"size": 24 * k, "color": color, "strength": 0.8}
    parts = [box,
             {"type": "rect", "x": 8 * k, "y": 12 * k, "width": 5 * k, "height": h - 24 * k,
              "radius": 2.5 * k, "fill": color},
             label(pad + 8 * k, ty, title, 24 * k, INK,
                   width=room, maxLines=lines, lineHeight=32 / 24),
             {"type": "circle", "x": w - pad - badge, "y": h / 2, "r": badge,
              "fill": color if on else "#0d0718", "stroke": color, "strokeWidth": 2},
             label(w - pad - badge, h / 2 - 14 * k, str(t["size"]), 24 * k, BG if on else INK,
                   align="center", fontWeight=700)]
    return {"type": "group", "id": t["id"], "x": x, "y": y, "interactive": True,
            "draggable": True, "transition": 200, "children": parts}


def scene():
    k, margin, gap, cw = layout()
    foot = 54 * k
    ch = height - margin - foot
    back, cards = [], []
    for i, state in enumerate(STATES):
        x = margin + i * (cw + gap)
        mine = [t for t in tasks if t["state"] == state]
        total = sum(t["size"] for t in mine)
        back += [
            {"type": "rect", "id": "col-" + state, "x": x, "y": margin, "width": cw, "height": ch,
             "radius": 20 * k, "fill": "#150b29", "stroke": "#2b1a4d", "strokeWidth": 1.5,
             "interactive": True},
            label(x + 22 * k, margin + 18 * k, NAMES[state], 32 * k, COLOR[state], fontWeight=700),
            label(x + cw - 22 * k, margin + 25 * k,
                  f"{len(mine)} task{'' if len(mine) == 1 else 's'} · size {total}",
                  22 * k, DIM, align="right"),
            {"type": "rect", "x": x + 22 * k, "y": margin + 68 * k, "width": cw - 44 * k,
             "height": 2, "fill": COLOR[state], "alpha": 0.5}]

        first_y = margin + 86 * k
        room = margin + ch - first_y - 12 * k
        step, h, lines = 108 * k, 96 * k, 2
        if len(mine) * step > room:          # many tasks: one line each
            step, h, lines = 66 * k, 56 * k, 1
        start, shown = 0, len(mine)
        if len(mine) * step > room:          # still too many: a window round the selected one
            shown = max(1, int((room - 34 * k) // step))
            at = next((n for n, t in enumerate(mine) if t["id"] == selected), 0)
            start = min(max(0, at - shown // 2), len(mine) - shown)
            more = [f"{start} above"] if start else []
            if len(mine) - start - shown:
                more.append(f"{len(mine) - start - shown} below")
            back.append(label(x + cw / 2, margin + ch - 36 * k, " · ".join(more), 20 * k, DIM,
                              align="center"))
        for n, t in enumerate(mine[start:start + shown]):
            cards.append(card(t, x + 14 * k, first_y + n * step, cw - 28 * k, h, k, lines))
        if not mine:
            back.append(label(x + cw / 2, first_y + 30 * k, "Nothing here", 22 * k, "#776797",
                              align="center"))

    cards.sort(key=lambda c: c["id"] == top)  # the card in the hand lies over the others
    help_text = "←→ move   ↑↓ select   +/− size   n new   ⌫ remove   drag to another column"
    line = label(width / 2, height - 40 * k, clean(error) or help_text, 20 * k,
                 "#ff3b4e" if error else DIM, align="center")
    if error:
        line.update(x=margin, width=width - 2 * margin, maxLines=1, align="left")
    print(json.dumps({"width": width, "height": height, "background": BG,
                      "children": back + cards + [line]}), flush=True)


def handle(e):
    """Change what an event asks for. True if the tasks are another now."""
    global selected, top
    kind = e["type"]
    by_id = {t["id"]: t for t in tasks}
    task = by_id.get(selected)

    if kind == "pointerdown":
        top = e.get("id") if e.get("id") in by_id else top
    elif kind == "click":
        selected = e.get("id") if e.get("id") in by_id else None
    elif kind == "drop" and e.get("id") in by_id:
        selected = top = e["id"]
        k, margin, gap, cw = layout()
        middle = e["nodeX"] + (cw - 28 * k) / 2
        col = min(2, max(0, int((middle - margin + gap / 2) // (cw + gap))))
        if by_id[selected]["state"] != STATES[col]:
            by_id[selected]["state"] = STATES[col]
            return True
    elif kind == "key":
        key = e["key"]
        if key == "n":
            number = 1
            while f"t{number}" in by_id:
                number += 1
            selected = top = f"t{number}"
            tasks.append({"id": selected, "title": "New task", "state": "todo", "size": 1})
            return True
        if key in ("ArrowUp", "ArrowDown"):
            step = 1 if key == "ArrowDown" else -1
            if task:
                mine = [t["id"] for t in tasks if t["state"] == task["state"]]
                selected = mine[min(len(mine) - 1, max(0, mine.index(selected) + step))]
            else:
                ordered = [t["id"] for s in STATES for t in tasks if t["state"] == s]
                selected = ordered[0 if step == 1 else -1] if ordered else None
        elif task and key in ("ArrowLeft", "ArrowRight"):
            old = STATES.index(task["state"])
            new = min(2, max(0, old + (1 if key == "ArrowRight" else -1)))
            task["state"], top = STATES[new], selected
            return new != old
        elif task and key in ("+", "=", "-"):
            old = task["size"]
            task["size"] = min(9, max(1, old + (-1 if key == "-" else 1)))
            return task["size"] != old
        elif task and key == "Backspace":
            mine = [t["id"] for t in tasks if t["state"] == task["state"]]
            at = mine.index(selected)
            mine.remove(selected)
            tasks.remove(task)
            selected = mine[min(at, len(mine) - 1)] if mine else None
            return True
    return False


load()
for line in sys.stdin:
    event = json.loads(line)
    if event["type"] == "resize":
        width, height = event["width"], event["height"]
    load()
    if not error and handle(event):
        save()
    scene()
