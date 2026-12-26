#!/usr/bin/env python3
"""Whether the pointer hits what is drawn, under turning, scaling, mirroring, pivots, groups and clipping. Expected: worked out here with the formulas of
the shapes, from the same numbers that the scene has. What lies nearer than 2 pixels to an edge is left out, since both sides round."""
import math, random
from lib import *

random.seed(7)
K = 1.47  # pixels for one unit of the stage: 2352 by 1470 for 1600 by 1000
def m(x=0, y=0, rot=0, sx=1, sy=1, px=0, py=0):
    c, s = math.cos(math.radians(rot)), math.sin(math.radians(rot))
    a, b, d, e = sx * c, sx * s, -sy * s, sy * c
    return (a, b, d, e, x - a * px - d * py, y - b * px - e * py)
def mul(o, i):
    return (o[0] * i[0] + o[2] * i[1], o[1] * i[0] + o[3] * i[1], o[0] * i[2] + o[2] * i[3], o[1] * i[2] + o[3] * i[3], o[0] * i[4] + o[2] * i[5] + o[4], o[1] * i[4] + o[3] * i[5] + o[5])
def back(t, x, y):
    k = t[0] * t[3] - t[1] * t[2]
    x, y = x - t[4], y - t[5]
    return ((t[3] * x - t[2] * y) / k, (t[0] * y - t[1] * x) / k)
def near(p, a, b):
    d = (b[0] - a[0], b[1] - a[1])
    t = max(0, min(1, ((p[0] - a[0]) * d[0] + (p[1] - a[1]) * d[1]) / ((d[0] ** 2 + d[1] ** 2) or 1)))
    return math.hypot(p[0] - a[0] - d[0] * t, p[1] - a[1] - d[1] * t)

# Each: the fields, and how far inside a place is, in units of the shape. Less than 0 is outside.
def rect(w, h):
    return f"rect({{ width: {w}, height: {h}, ", lambda x, y: min(x, w - x, y, h - y)
def ellipse(a, b):
    return f"ellipse({{ rx: {a}, ry: {b}, ", lambda x, y: (1 - math.hypot(x / a, y / b)) * min(a, b)
def circle(r):
    return f"circle({{ r: {r}, ", lambda x, y: r - math.hypot(x, y)
def triangle(*p):
    def f(x, y):
        s = [(b[0] - a[0]) * (y - a[1]) - (b[1] - a[1]) * (x - a[0]) for a, b in zip(p, p[1:] + p[:1])]
        d = min(near((x, y), a, b) for a, b in zip(p, p[1:] + p[:1]))
        return d if all(v > 0 for v in s) or all(v < 0 for v in s) else -d
    return f"polygon({{ points: {[list(q) for q in p]}, ", f
# Only the line itself, with 4 pixels more on each side, which is our own rule.
def line(x, y, wide):
    return f"line({{ x1: 0, y1: 0, x2: {x}, y2: {y}, strokeWidth: {wide}, stroke: '#fff', ", lambda u, v, grow: wide / 2 + 4 / grow - near((u, v), (0, 0), (x, y))

def look(what, make, t, extra="", group=None, clip=None, n=40):
    head, inside = make
    code = head + "id: 'a', interactive: true, x: %r, y: %r, rotation: %r, scale: [%r, %r], pivot: [%r, %r]%s })" % (*t, extra)
    whole = m(*t)
    if group:
        code = "group({ x: %r, y: %r, rotation: %r, scale: [%r, %r], pivot: [%r, %r]%s }, [%s])" % (*group, f", width: {clip[0]}, height: {clip[1]}, clip: true" if clip else "", code)
        whole = mul(m(*group), whole)
    s = Test(script(f"stage.add({code});"))
    grow = math.sqrt(abs(whole[0] * whole[3] - whole[1] * whole[2]))
    bad, seen, commands, want = [], [0, 0], [], []
    while len(want) < n:
        # Around where the shape lies, half of them near its edge.
        u, v = random.uniform(-260, 260), random.uniform(-260, 260)
        x, y = whole[0] * u + whole[2] * v + whole[4], whole[1] * u + whole[3] * v + whole[5]
        if not (0 < x < 1600 and 0 < y < 1000):
            continue
        x, y = round(x, 1), round(y, 1)
        u, v = back(whole, x, y)
        d = inside(u, v, grow * K) if inside.__code__.co_argcount == 3 else inside(u, v)
        if clip:
            p = back(m(*group), x, y)
            d = min(d, p[0], p[1], clip[0] - p[0], clip[1] - p[1])
        small = min(math.hypot(whole[0], whole[1]), math.hypot(whole[2], whole[3])) * K
        if abs(d) * small < 2 or (abs(d) < 60 / small) != (len(want) % 2 == 0) and random.random() > 0.05:
            continue
        want.append((x, y, d > 0))
        commands.append(f"click {x},{y}")
    got = [e["id"] == "a" for e in s.events(*commands) if e["type"] == "click"]
    bad = [w for w, g in zip(want, got) if w[2] != g]
    ok(f"{what}: {sum(w[2] for w in want)} inside, {sum(not w[2] for w in want)} outside", len(got) == n and not bad and not s.wrong(), (len(got), bad[:4], s.wrong()[:2]))
    s.end()

T = (700, 480, 0, 1, 1, 0, 0)
look("rect", rect(200, 120), T)
look("rect, turned about its middle", rect(200, 120), (700, 480, 33, 1, 1, 100, 60))
look("ellipse, turned and stretched", ellipse(150, 60), (700, 480, -50, 1.4, 0.7, 0, 0))
look("circle, mirrored", circle(120), (700, 480, 10, -1, 1, 30, 0))
look("triangle: not the box round it", triangle((0, -140), (150, 110), (-150, 110)), (700, 480, 20, 1, 1.2, 0, 0))
look("a thin line from corner to corner", line(220, 180, 2), (650, 420, 0, 1, 1, 0, 0))
look("a thick line in a small group", line(220, 180, 30), (100, 60, 15, 1, 1, 0, 0), group=(700, 400, 40, 0.6, 0.6, 0, 0))
look("in a group that is turned, mirrored and stretched", rect(200, 120), (60, 40, 25, 1.2, 0.8, 0, 0), group=(700, 480, 70, -1.3, 0.9, 50, 20))
look("only what the group leaves of it", rect(300, 300), (-50, -50, 0, 1, 1, 0, 0), group=(650, 420, 30, 1, 1, 0, 0), clip=(160, 90))

# What is not seen is not there, and what is seen through is.
def one(what, code, at, want):
    out, _ = test(code, f"click {at}")
    got = [json.loads(l[7:]) for l in out if l.startswith("event") and '"click"' in l]
    ok(what, got and got[0]["id"] == want, out[:4])
R = "rect({ id: 'back', width: 400, height: 400, interactive: true })"
one("a node with alpha 0 is not hit", f"stage.add({R}, rect({{ id: 'top', width: 400, height: 400, interactive: true, alpha: 0 }}));", "200,200", "back")
one("nor one in a group with alpha 0", f"stage.add({R}, group({{ alpha: 0 }}, [rect({{ id: 'top', width: 400, height: 400, interactive: true }})]));", "200,200", "back")
one("nor one that is not visible", f"stage.add({R}, rect({{ id: 'top', width: 400, height: 400, interactive: true, visible: false }}));", "200,200", "back")
one("a clear fill is hit, which makes a place to click", f"stage.add({R}, rect({{ id: 'top', width: 400, height: 400, interactive: true, fill: 'transparent' }}));", "200,200", "top")
one("a ring is hit inside, as a button without a fill", f"stage.add({R}, circle({{ id: 'top', x: 200, y: 200, r: 150, interactive: true, stroke: '#fff' }}));", "200,200", "top")
one("an open path is hit only on its line", f"stage.add({R}, path({{ id: 'top', d: 'M0 0 Q200 400 400 0', interactive: true, stroke: '#fff' }}));", "200,100", "back")
one("and there it is hit", f"stage.add({R}, path({{ id: 'top', d: 'M0 0 Q200 400 400 0', interactive: true, stroke: '#fff' }}));", "200,200", "top")
one("one that nobody listens to lets the hand through", f"stage.add({R}, rect({{ id: 'top', width: 400, height: 400 }}));", "200,200", "back")
end()
