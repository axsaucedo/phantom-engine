#!/usr/bin/env python3
"""Shows a run of make as a graph that lights up: monitor.py [--log FILE] [arguments of make], in a terminal, or behind "e2d run python3".

steps.py runs make and knows its steps, graph.py says where they stand, words.py what fits. Here is only what is seen and what the hand does."""
import json, os, pathlib, re, select, shlex, shutil, signal, subprocess, sys, tempfile, threading, time

sys.dont_write_bytecode = True
import steps as facts
from graph import HIGH, place
from words import clean, fold, progress, short, span, wide

GROUND, PANEL, CARD, EDGE, INK, DIM, PALE = "#0d0718", "#130a22", "#1a0f30", "#3b2663", "#f1eaff", "#b3a3d6", "#8d7db3"
PURPLE, BLUE, PINK, GREEN, RED = "#a870ff", "#00b0ff", "#ff5e87", "#2ee6a0", "#ff3b4e"
SIDE, TOP, FOOT, BETWEEN = 24, 92, 48, 72
MOVE = 200


def text(words, x, y, size, fill, room=None, **more):
    return {"type": "text", "x": x, "y": y, "text": words, "fontSize": size, "fill": fill} | ({"width": max(room, size), "maxLines": 1} if room else {}) | more


class Monitor:
    def __init__(self, args, log):
        self.args, self.log, self.pane = args, log, None
        self.chosen = None          # a step, "" for make itself, or None for whatever runs
        self.hand = False           # the hand has moved the graph, so it stays
        self.middle = [0, 0]        # of the view, as a place in the graph
        self.wheel = None           # the size that the wheel gave the graph
        self.big, self.top, self.whole = False, None, False
        self.at = {}
        self.make = None

    def start(self):
        self.make = facts.Make(self.args, log=self.log)
        self.known, self.far = None, {}
        if self.chosen and self.chosen not in self.make.steps:
            self.chosen = None

    # ---- what is so
    def focus(self):
        """The step to look at: the chosen one, or what began last of what runs, or what failed, or what ended last."""
        steps = self.make.steps
        if self.chosen in steps:
            return self.chosen
        for state in ("working", "error"):
            those = [n for n in steps if steps[n]["state"] == state]
            if those:
                return max(those, key=lambda n: steps[n]["began"] or 0) if state == "working" else min(those, key=lambda n: steps[n]["ended"] or 0)
        if self.make.code:   # it failed at no step, so only its own words say why
            return None
        those = [n for n in steps if steps[n]["began"]]
        return max(those, key=lambda n: steps[n]["ended"] or 0) if those else None

    def says(self, name):
        """The state of a step in words, and its colour."""
        s = self.make.steps[name]
        took = span((s["ended"] or time.time()) - s["began"]) if s["began"] and not s["state"] == "working" else ""
        if s["state"] == "working":
            return f"running {int(time.time() - s['began'])} s" if time.time() - s["began"] < 60 else f"running {span(time.time() - s['began'])}", BLUE
        if s["state"] == "error":
            return ("failed" + (f" with {s['code']}" if s["code"] else "") + (f", {took}" if took else "")), RED
        if s["state"] == "done":
            return ("done in " + took if took else "done"), GREEN
        return ("up to date" if s["fresh"] else "not reached") if s["state"] == "skipped" else "waiting", PALE if s["state"] == "skipped" else DIM

    def words(self, last):
        """The output of the step in focus, or what make itself says, which is all there is when it came to no step."""
        name = "" if self.chosen == "" else self.focus()
        return fold(self.make.text.get(name or None, "")[last:], self.size, self.at_output[2] - 2 * SIDE - 16)

    # ---- where things are
    def layout(self):
        w, h = self.pane
        full = h - FOOT - TOP
        # The output has letters as large as those of the terminal where there is room, and 15 lines or more.
        self.size = round(min(26, max(22, min(w / 76, h / 50))))
        self.line = round(self.size * 1.36)
        lines = lambda high: int((high - 34 - self.line) / self.line)
        high = lambda rows: (rows + 1) * self.line + 34
        rows = max(2, min(max(15, lines(full * 0.4)), lines(full * 0.45)))
        # What stands in the middle stays there when the cards get new places, as in a pane of another size.
        centre = lambda n: [(a + b) / 2 for a, b in zip(self.box(n)[:2], self.box(n)[2:])]
        near = min(self.at, key=lambda n: sum((a - b) ** 2 for a, b in zip(centre(n), self.middle)), default=None)
        was = near and centre(near)
        names = [clean(n) for n in self.make.steps]
        known = len(names), sum(len(s["needs"]) for s in self.make.steps.values()), self.pane
        if known != self.known:
            self.known, best = known, -1
            self.card = min(max([216, *(wide(n, 24) + 74 for n in names)]), 400, max(216, (w - 2 * SIDE - BETWEEN) / 2))
            beside = max(1100, int(w * 0.36))
            # The output stands below, or beside the graph in a wide pane, and a column has more cards or fewer: whichever lets the graph be larger.
            for room in ((w, full - high(rows) - 12), *([(w - beside, full)] if w >= 2300 else [])):
                for scale in (1, 1.25, 1.5, 1.75) if len(names) < 200 else (1,):
                    at, links, columns = place(self.make.steps, max(2, int((room[1] - 56) / scale / (HIGH + 20))))
                    long = columns * (self.card + BETWEEN) - BETWEEN
                    tall = max([y + HIGH / 2 for _, y in at.values()] + [b[1] + 8 for _, b, *_ in links], default=0)
                    fit = min((room[0] - 2 * SIDE) / max(1, long), (room[1] - 56) / max(1, tall), 1.75)
                    if (fit if fit >= 0.9 else 0) > best:
                        best = fit if fit >= 0.9 else 0
                        self.at, self.links, self.long, self.tall, (self.across, self.view) = at, links, long, tall, room
                        self.own = fit if best else self.size / 22
        # A graph that has no room at a size that can be read goes out of the view, until f asks for all of it.
        # Below a seventh the cards are specks, and the numbers of a very long one grow too large for e2d.
        self.least = min(self.own, max(0.15, self.across / 22000, min((self.across - 2 * SIDE) / max(1, self.long), (self.view - 56) / max(1, self.tall))))
        self.scale = self.least if self.whole else self.own
        beside = self.across < w
        # What a low graph leaves free is for the output.
        self.rows = lines(full) if self.big or beside else max(rows, lines(full - 12 - max(full * 0.3, self.tall * self.scale + 80)))
        low = high(self.rows)
        self.view = full if beside else full - (high(rows) if self.big else low) - 12
        # Its place: x, y, width and height.
        self.at_output = (0, TOP, w, full) if self.big else (self.across, TOP, w - self.across, full) if beside else (0, h - FOOT - low, w, low)
        # The wheel changes only the graph, and the output keeps its place.
        if self.wheel:
            self.scale = self.wheel
        if near in self.at:
            self.middle = [m + b - a for m, a, b in zip(self.middle, was, centre(near))]
        self.look_at()

    def look_at(self):
        """Moves the view as little as it takes to have in it what matters, and never away from the graph."""
        steps, room = self.make.steps, (self.across / self.scale, self.view / self.scale)
        name = self.focus()
        # A chosen step is brought into view by the key that chose it, so that the hand can move on from there.
        if not self.hand and name in self.at:
            those = [n for n in steps if steps[n]["state"] == "working"] if self.chosen is None else [name]
            for near in (those or [name], [name]):   # all that runs if it fits, and then for certain what is in focus
                for i in (0, 1):
                    low, high = min(self.box(n)[i] for n in near), max(self.box(n)[i + 2] for n in near)
                    free = min(30, max(0, (room[i] - high + low) / 2))
                    low, high = low - free, high + free
                    if high - low <= room[i] and not (self.middle[i] - room[i] / 2 <= low and high <= self.middle[i] + room[i] / 2):
                        self.middle[i] = (low + high) / 2
        for i, size in enumerate((self.long, self.tall)):
            edge = (SIDE if i == 0 else 16) / self.scale
            low, high = room[i] / 2 - edge, size - room[i] / 2 + edge
            self.middle[i] = size / 2 if low >= high else min(max(self.middle[i], low), high)

    def box(self, name):
        column, y = self.at[name]
        x = column * (self.card + BETWEEN)
        return x, y - HIGH / 2, x + self.card, y + HIGH / 2

    # ---- what is seen
    def scene(self):
        self.layout()
        (w, h), across = self.pane, self.across
        # No number may be over 100000, and a long graph is, so it is drawn from a place near what is seen.
        self.base = [m // 50000 * 50000 for m in self.middle]
        near = [m - b for m, b in zip(self.middle, self.base)]
        x, y = across / 2 - near[0] * self.scale, TOP + self.view / 2 - near[1] * self.scale
        graph = {"type": "group", "id": "graph", "x": round(x, 1), "y": round(y, 1), "scale": round(self.scale, 4), "draggable": True, "interactive": True, "transition": MOVE, "children": [
            {"type": "rect", "x": near[0] - 2 * across / self.scale, "y": near[1] - 2 * h / self.scale, "width": 4 * across / self.scale, "height": 4 * h / self.scale, "fill": "#0d071801"}, *([] if self.big else [*self.lines(), *self.cards()])]}
        fade = [{"type": "rect", "x": x, "y": y, "width": wide, "height": high, "fill": {"type": "linear", "x1": a, "y1": b, "x2": c, "y2": d, "stops": [[0, GROUND], [1, GROUND + "00"]]}}
                for x, y, wide, high, a, b, c, d in ((0, TOP, SIDE, self.view, 0, 0, 1, 0), (across - SIDE, TOP, SIDE, self.view, 1, 0, 0, 0), (0, TOP, across, 14, 0, 0, 0, 1), (0, TOP + self.view - 14, across, 14, 0, 1, 0, 0))]
        if not self.at:
            graph = text("make begins" if self.make.code is None else "make has done nothing" if self.make.code == 0 else "make came to no step", across / 2 - 200, TOP + self.view / 2 - 24, 34, DIM, 400, align="center")
        return {"width": w, "height": h, "background": GROUND, "children": [
            {"type": "group", "y": 0, "width": across, "height": TOP + self.view, "clip": True, "children": [graph, *fade]}, *self.header(), *self.output(), *self.footer()]}

    def cards(self):
        out, steps, focus = [], self.make.steps, self.focus()
        room = self.across / self.scale, self.view / self.scale
        for name in self.at:
            x, y, right, low = self.box(name)
            if right < self.middle[0] - room[0] * 1.5 or x > self.middle[0] + room[0] * 1.5 or low < self.middle[1] - room[1] * 1.5 or y > self.middle[1] + room[1] * 1.5:
                continue
            state, id = steps[name]["state"], clean(name)
            words, colour = self.says(name)
            line = {"working": {"type": "linear", "x1": 0, "y1": 0, "x2": 1, "y2": 1, "stops": [[0, BLUE], [1, PINK]]}, "done": GREEN + "70", "error": RED}.get(state, EDGE if state == "idle" else EDGE + "90")
            light = {"working": {"size": 26, "color": PURPLE}, "error": {"size": 22, "color": RED}}.get(state)
            card = [{"type": "rect", "width": self.card, "height": HIGH, "radius": 14, "fill": CARD if state in ("working", "error", "done") else PANEL, "stroke": line, "strokeWidth": 3 if light else 1.5} | ({"glow": light} if light else {}),
                    *self.mark(state, steps[name]["fresh"], id),
                    text(short(id, 24, self.card - 72), 54, 8, 24, INK if state in ("working", "error", "done") else PALE if state == "skipped" else DIM, self.card - 64, fontWeight=600),
                    text(words if wide(words, 20) < self.card - 64 else words.partition(",")[0], 54, 41, 20, colour, self.card - 60)]
            far = self.far.get(name) if state == "working" else None
            if far:
                card[-1] |= {"text": words.removeprefix("running "), "width": self.card - 180}
                card += [text(far[1], self.card - 120, 41, 20, INK, 106, align="right"),
                         {"type": "rect", "x": 14, "y": HIGH - 7, "width": self.card - 28, "height": 4, "radius": 2, "fill": EDGE},
                         {"type": "rect", "id": "far:" + id, "x": 14, "y": HIGH - 7, "width": max(4, (self.card - 28) * far[0]), "height": 4, "radius": 2, "fill": BLUE, "transition": MOVE}]
            if name == self.chosen:
                card.insert(0, {"type": "rect", "x": -7, "y": -7, "width": self.card + 14, "height": HIGH + 14, "radius": 20, "stroke": INK, "strokeWidth": 2.5})
            out.append({"type": "group", "id": "step:" + id, "x": round(x - self.base[0], 1), "y": round(y - self.base[1], 1), "interactive": True, "transition": MOVE, "children": card})
        return out

    def mark(self, state, fresh, id):
        at = {"x": 29, "y": HIGH / 2}
        if state == "working":
            return [{"type": "circle", **at, "r": 11, "stroke": EDGE, "strokeWidth": 3},
                    {"type": "arc", "id": "turns:" + id, **at, "r": 11, "start": 0, "end": 110, "stroke": BLUE, "strokeWidth": 3, "animate": {"rotation": {"from": 0, "to": 360, "duration": 1100, "repeat": True, "ease": "linear"}}}]
        if state == "idle":
            return [{"type": "circle", **at, "r": 6, "stroke": PALE + "a0", "strokeWidth": 2}]
        d, colour = {"done": ("M -9 0 L -3 6 L 9 -7", GREEN), "error": ("M -7 -7 L 7 7 M 7 -7 L -7 7", RED), "skipped": ("M -8 0 L -3 5 L 8 -6" if fresh else "M -7 0 L 7 0", PALE)}[state]
        return [{"type": "path", **at, "d": d, "stroke": colour, "strokeWidth": 3.5 if state != "skipped" else 2.5}]

    def lines(self):
        """All links of one kind are one path, which is much cheaper than one for each."""
        steps, ways = self.make.steps, {}
        half = self.across / self.scale * 1.5, self.view / self.scale * 1.5
        for (a, ya), (b, yb), lane, those, to in self.links:
            x, end = a * (self.card + BETWEEN) + self.card, b * (self.card + BETWEEN)
            if end < self.middle[0] - half[0] or x > self.middle[0] + half[0] or max(ya, yb) < self.middle[1] - half[1] or min(ya, yb) > self.middle[1] + half[1]:
                continue
            kind = "chosen" if self.chosen in those or self.chosen in to else "runs" if any(steps[n]["state"] == "working" for n in to) else "done" if all(steps[n]["state"] == "done" for n in those) else "waits"
            m, x, end, ya, yb = BETWEEN / 2, x - self.base[0], end - self.base[0], ya - self.base[1], yb - self.base[1]
            ways.setdefault(kind, []).append(f"M {x:.0f} {ya:.1f} C {x + m:.0f} {ya:.1f} {end - m:.0f} {yb:.1f} {end:.0f} {yb:.1f}" + (f" H {end + self.card:.0f}" if lane else ""))
        out = []
        for kind, colour, width in (("waits", EDGE, 2), ("done", PURPLE + "90", 2), ("runs", BLUE + "80", 2.5), ("chosen", INK, 2.5)):
            if kind in ways:
                d = " ".join(ways[kind])
                out.append({"type": "path", "id": "links:" + kind, "d": d, "stroke": colour, "strokeWidth": width})
                if kind == "runs":
                    out.append({"type": "path", "id": "links:light", "d": d, "stroke": PINK, "strokeWidth": 3, "dash": [16, 44], "animate": {"dashOffset": {"from": 60, "to": 0, "duration": 900, "repeat": True, "ease": "linear"}}})
        return out

    def header(self):
        w, m, steps = self.pane[0], self.make, self.make.steps.values()
        took = (m.ended or time.time()) - m.began
        if m.code is None:
            how, colour = "Running " + (f"{int(took)} s" if took < 60 else span(took)), INK
        else:
            how, colour = ("Done in ", GREEN) if m.code == 0 else (f"Failed with {m.code} after ", RED)
            how += span(took)
        if wide(how, 28) > w * 0.55:   # what is run has to be read too
            how = how.partition(" after")[0]
        states = [s["state"] for s in steps]
        over = sum(s in ("done", "skipped", "error") for s in states)
        count = "" if not states else f"{over} of {len(states)}" if m.code is None else f"{states.count('error')} of {len(states)} failed" if "error" in states else f"{states.count('done')} of {len(states)} ran"
        right = wide(how, 28) + 10
        out = [{"type": "rect", "width": w, "height": TOP, "fill": GROUND}, text(how, w - SIDE - right, 18, 28, colour, right, fontWeight=600, align="right", id="how")]
        room = w - 2 * SIDE - right - 24
        if count and room > 260 + wide(count, 22):
            room -= wide(count, 22) + 28
            out.append(text(count, SIDE + room, 24, 22, DIM, wide(count, 22) + 16, align="right"))
        name = short(clean(shlex.join(["make", *self.args])), 28, room)
        out.append(text(name, SIDE, 18, 28, INK, room, fontWeight=600, id="name"))
        left, folder = room - wide(name, 28) - 16, "" if "-C" in self.args else "in " + clean(os.path.basename(m.cwd))
        if folder and left > wide(folder, 22):
            out.append(text(folder, SIDE + room - left, 23.5, 22, PALE, left))
        # One piece for each step in the order of the graph, or of each state its share when they would be too thin.
        colours = {"done": GREEN, "skipped": GREEN + "50", "error": RED, "working": BLUE, "idle": EDGE}
        order = [colours[m.steps[n]["state"]] if m.steps[n]["fresh"] or m.steps[n]["state"] != "skipped" else EDGE for n in self.at]
        each = (w - 2 * SIDE + 4) / max(1, len(order))
        if each < 8:
            pieces = [(c, order.count(c) * each) for c in (GREEN, GREEN + "50", RED, BLUE, EDGE) if c in order]
        else:
            pieces = [(c, each) for c in order]
        x = SIDE
        for c, long in pieces:
            out.append({"type": "rect", "x": round(x, 1), "y": 68, "width": round(max(1, long - 4), 1), "height": 6, "radius": 3, "fill": c})
            x += long
        return out

    def output(self):
        w, h = self.pane
        left, high, across, tall = self.at_output
        name = "" if self.chosen == "" else self.focus() or ""
        size, line, x, room = self.size, self.line, SIDE + 8, across - 2 * SIDE - 16
        lines = self.words(-24000 if self.top is None else None)
        self.most = max(0, len(lines) - self.rows)
        if self.top is not None and self.top >= self.most:
            self.top = None
        first = self.most if self.top is None else self.top
        words, colour = self.says(name) if name else ("its own words", DIM)
        side = wide(words, 22) + 8
        title = short(clean(name) or "make", 24, room - side - 16)
        out = [{"type": "rect", "y": -12, "width": across, "height": h, "fill": GROUND},
               {"type": "rect", "id": "paper", "transition": MOVE, "x": 12, "width": across - 24, "height": tall - 8, "radius": 14, "fill": PANEL, "stroke": EDGE, "strokeWidth": 1.5},
               text(title, x, 10, 24, INK, room - side - 8, fontWeight=600, id="title"), text(words, x + room - side, 12, 22, colour, side, align="right", id="state")]
        for i, l in enumerate(lines[first:first + self.rows]):
            if l.strip():
                out.append(text(l, x, 18 + line + i * line, size, DIM, fontFamily="mono"))
        if not lines:
            state = self.make.steps[name]["state"] if name else "working" if self.make.code is None else ""
            out.append(text({"idle": "It has not begun.", "working": "No words yet."}.get(state, "It said nothing."), x, 18 + line, 22, PALE, room))
        if self.most:
            track = self.rows * line - 8
            bar = max(24, track * self.rows / len(lines))
            out.append({"type": "rect", "id": "bar", "x": across - 21, "y": round(20 + line + (track - bar) * first / self.most, 1), "width": 4, "height": round(bar, 1), "radius": 2, "fill": PURPLE if self.top is not None else EDGE})
        return [{"type": "group", "id": "output", "x": left, "y": high, "interactive": True, "transition": MOVE, "children": out}, {"type": "rect", "y": h - FOOT, "width": w, "height": FOOT, "fill": GROUND}]

    def keys(self):
        m = self.make
        return [("arrows", "choose", None), *([("Backspace", "follow", "Backspace")] if self.hand or self.chosen is not None or self.top is not None or self.whole or self.wheel else []), *([("r", "again", "r")] if m.code is not None else []),
                ("q", "end", "q"), ("Enter", "graph" if self.big else "all output", "Enter"), ("m", "make's output", "m"), ("f", "all", "f"),
                *([("Tab", "next that runs" if m.code is None else "next that failed", "Tab")] if any(s["state"] == ("working" if m.code is None else "error") for s in m.steps.values()) else [])]

    def footer(self):
        w, h = self.pane
        out, x, size = [], SIDE, self.size - 2
        for key, what, id in self.keys():
            a, b = wide(key, size), wide(what, size)
            if x + a + b + 8 > w - SIDE:
                break
            out.append({"type": "group", "x": round(x, 1), "y": h - FOOT + 4, "children": [{"type": "rect", "x": -8, "width": a + b + 26, "height": 38, "fill": GROUND},
                        text(key, 0, 4, size, PURPLE, a + 4, fontWeight=600), text(what, a + 8, 4, size, DIM, b + 6)]} | ({"id": "key:" + id, "interactive": True} if id else {}))
            x += a + b + 36
        return out

    # ---- what the hand does
    def hear(self, e):
        """True if the picture may be another."""
        kind, id = e["type"], e.get("id") or ""
        if kind == "resize":
            if self.chosen in self.at:   # still to be seen after it if it is now
                x, y, right, low = self.box(self.chosen)
                self.hand = self.hand and not (abs((x + right) / 2 - self.middle[0]) < self.across / self.scale / 2 and abs((y + low) / 2 - self.middle[1]) < self.view / self.scale / 2)
            self.pane = e["width"], e["height"]
        elif kind == "key":
            self.key(e["key"])
        elif kind == "click" and id.startswith("key:"):
            self.key(id[4:])
        elif kind == "click" and id.startswith("step:"):
            self.choose(next((n for n in self.at if clean(n) == id[5:]), None))
        elif kind == "click" and id == "output":
            self.key("Enter")
        elif kind == "drop" and id == "graph":
            self.middle = [self.base[0] + (self.across / 2 - e["nodeX"]) / self.scale, self.base[1] + (TOP + self.view / 2 - e["nodeY"]) / self.scale]
            self.hand = True
        elif kind == "wheel" and id == "output":
            self.scroll(3 * e["deltaY"])
        elif kind == "wheel":
            across = e["deltaX"] or (e["deltaY"] if e.get("shift") else 0)
            self.middle[0] += across * 80
            if not across:   # what is under the pointer stays there
                was, self.wheel = self.scale, min(max(self.scale * 1.25 ** -e["deltaY"], self.least), max(self.own, 3))
                self.scale = self.wheel
                for i, off in enumerate((e["x"] - self.across / 2, e["y"] - TOP - self.view / 2)):
                    self.middle[i] += off / was - off / self.scale
            self.hand = True
        else:
            return False
        return True

    def key(self, key):
        steps = self.make.steps
        key = {"h": "ArrowLeft", "j": "ArrowDown", "k": "ArrowUp", "l": "ArrowRight"}.get(key, key)
        if key == "q":
            raise SystemExit
        if key == "r" and self.make.code is not None:
            self.make.end()
            self.hand, self.top = False, None
            self.start()
        elif key == "Backspace":
            self.chosen, self.hand, self.top, self.big, self.whole, self.wheel = None, False, None, False, False, None
        elif key == "Enter":
            self.big = not self.big
        elif key in ("f", "F"):
            self.whole, self.big, self.wheel = True, False, None
        elif key == "m":
            self.choose(None if self.chosen == "" else "")
        elif key in ("PageUp", "PageDown"):
            self.scroll((self.rows - 1) * (1 if key == "PageDown" else -1))
        elif key == "Tab":
            those = [n for n in self.at if steps[n]["state"] == ("working" if self.make.code is None else "error")]
            if those:
                self.choose(those[(those.index(self.chosen) + 1) % len(those) if self.chosen in those else 0], True)
        elif key.startswith("Arrow") and self.at:
            now = self.chosen or self.focus()
            if now not in self.at or self.chosen is None:
                return self.choose(now if now in self.at else next(iter(self.at)), True)
            x, y = self.at[now]
            if key in ("ArrowUp", "ArrowDown"):
                way = 1 if key == "ArrowDown" else -1
                those = [n for n, (a, b) in self.at.items() if a == x and (b - y) * way > 0]
            else:
                way = 1 if key == "ArrowRight" else -1
                # Along a link if there is one, and else to the next column.
                those = steps[now]["needs"] if way < 0 else [n for n in self.at if now in steps[n]["needs"]]
                those = [n for n in those if (self.at[n][0] - x) * way > 0] or [n for n, (a, _) in self.at.items() if a == x + way]
            if those:
                self.choose(min(those, key=lambda n: (abs(self.at[n][0] - x), abs(self.at[n][1] - y))), True)

    def choose(self, name, bring=False):
        self.chosen, self.top, self.hand = name, None, False
        if bring:
            self.look_at()
        self.hand = name is not None

    def scroll(self, lines):
        # Following, only the last of it is folded, so where it stands in the whole has to be found first.
        if self.top is None:
            if lines > 0:
                return
            self.top = 0
            self.output()
            self.top = self.most
        self.top = max(0, self.top + int(lines))


def inside(args, log):
    """Behind e2d: scenes go out and events come in, until q or the end of e2d."""
    m, rest, was, tick, asked = Monitor(args, log), b"", "", None, False
    for s in (signal.SIGTERM, signal.SIGHUP, signal.SIGINT):
        signal.signal(s, lambda *_: sys.exit())

    def events(wait):
        nonlocal rest
        if not select.select([0], [], [], wait)[0]:
            return []
        got = os.read(0, 65536)
        if not got:
            sys.exit()
        *lines, rest = (rest + got).split(b"\n")
        return map(json.loads, lines)

    def show(scene):
        nonlocal was
        now = json.dumps(scene)
        if now != was:
            print(now, flush=True)
        was = now

    try:
        # A makefile can take long to be read, since it may ask the shell for much, and q has to work meanwhile.
        reads, began = threading.Thread(target=m.start, daemon=True), time.time()
        reads.start()
        while reads.is_alive():
            for e in events(0.02):
                if e["type"] == "resize":
                    m.pane = e["width"], e["height"]
                elif e.get("key") == "q":
                    sys.exit()
            if m.pane and time.time() - began > 0.5:
                w, h = m.pane
                show({"width": w, "height": h, "background": GROUND, "children": [text("make reads its files", w / 2 - 200, h / 2 - 24, 34, DIM, 400, align="center")]})
        while True:
            for e in events(None if m.pane and m.make.code is not None and not asked else 0.1):
                asked = m.hear(e) or asked
            if m.make.code is None and m.make.look():
                asked = True
                m.far = {n: progress(m.make.text.get(n, "")) for n, s in m.make.steps.items() if s["state"] == "working"}
            # Between two events of make only the seconds go on.
            if m.pane and (asked or m.make.code is None and tick != int(time.time() - m.make.began)):
                asked, tick = False, int(time.time() - m.make.began)
                show(m.scene())
    finally:
        code = 1
        if m.make:
            m.make.end()
            code = m.make.code or 0
        code = code if code >= 0 else 128 - code
        if os.environ.get("E2D_CODE"):
            pathlib.Path(os.environ["E2D_CODE"]).write_text(str(code))
        try:
            print(json.dumps({"quit": code}), flush=True)
        except OSError:
            pass
        os._exit(0)


def main():
    args, log = sys.argv[1:], None
    if "--log" in args[:-1]:
        i = args.index("--log")
        log = os.path.abspath(args[i + 1])
        del args[i:i + 2]
        open(log, "a").close()
    if not sys.stdin.isatty():
        return inside(args, log)
    e2d = os.environ.get("E2D") or shutil.which("e2d") or str(facts.HERE.parent.parent / "tmp/target/release/e2d")
    # At ctrl-c e2d ends with 0 and does not hear our code any more, so that comes back in a file.
    with tempfile.TemporaryDirectory(prefix="e2d-code-") as t:
        code = pathlib.Path(t, "code")
        p = subprocess.Popen([e2d, "--fps", "30", "run", sys.executable, __file__, *sys.argv[1:]], env=os.environ | {"E2D_CODE": str(code)})
        for s in (signal.SIGTERM, signal.SIGHUP, signal.SIGINT):   # who ends us means e2d, which has the terminal to give back
            signal.signal(s, lambda *_: p.terminate())
        p.wait()
        sys.exit(int(code.read_text()) if code.exists() else 130)


if __name__ == "__main__":
    main()
