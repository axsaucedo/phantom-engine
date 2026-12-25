import json, math, random, sys

LEFT, RIGHT, TOP = 30, 1570, 30
R, SPEED = 16, 760
PW, PH, PY = 230, 24, 900
BW, BH, GAP = 170, 52, 14
COLORS = ["#ff5e87", "#a870ff", "#00b0ff"]


def brick(i):
    return 71 + (i % 8) * (BW + GAP), 150 + (i // 8) * (BH + GAP)


left = set(range(24))
shards = {}   # brick -> its pieces, seconds since it broke
paddle = goal = 800
trail = []
x = y = vx = vy = wait = 0


def serve():
    global x, y, vx, vy, wait
    a = random.uniform(-0.5, 0.5)
    x, y, vx, vy, wait = paddle, PY - R - 2, SPEED * math.sin(a), -SPEED * math.cos(a), 0.7
    trail.clear()


def shatter(i):
    bx, by = brick(i)
    pieces = []
    for n in range(16):
        px, py, ms = random.uniform(0, BW), random.uniform(0, BH), random.uniform(500, 900)
        pieces.append({"type": "rect", "id": f"piece{i}-{n}", "width": 22, "height": 14, "radius": 3, "pivot": [11, 7],
                       "fill": random.choice([COLORS[i // 8], COLORS[i // 8], "#f1eaff"]),
                       "animate": {"x": {"from": px, "to": px + (px - BW / 2) * 1.6, "duration": ms, "ease": "ease-out"},
                                   "y": {"from": py, "to": py + random.uniform(-110, 70), "duration": ms, "ease": "ease-out"},
                                   "rotation": {"from": 0, "to": random.uniform(-400, 400), "duration": ms},
                                   "scale": {"from": 1.2, "to": 0, "duration": ms, "ease": "ease-in"}}})
    return {"type": "group", "id": f"pieces{i}", "x": bx, "children": pieces,
            "animate": {"y": {"from": by, "to": by + 170, "duration": 900, "ease": "ease-in"}}}


def bounce(bx, by, w, h):
    """Turns the ball round if it touches the box."""
    global vx, vy
    dx, dy = x - min(max(x, bx), bx + w), y - min(max(y, by), by + h)
    if dx * dx + dy * dy > R * R:
        return False
    if abs(dx) > abs(dy):
        vx = math.copysign(vx, dx)
    else:
        vy = math.copysign(vy, dy or -vy)
    return True


def move(dt):
    global x, y, vx, vy, wait
    if wait > 0:
        wait -= dt
        x = paddle
        return
    x, y = x + vx * dt, y + vy * dt
    if x < LEFT + R:
        x, vx = LEFT + R, abs(vx)
    if x > RIGHT - R:
        x, vx = RIGHT - R, -abs(vx)
    if y < TOP + R:
        y, vy = TOP + R, abs(vy)
    for i in left:
        if bounce(*brick(i), BW, BH):
            left.remove(i)
            shards[i] = shatter(i), 0
            break
    if vy > 0 and PY - R <= y <= PY + PH and abs(x - paddle) < PW / 2 + R:
        a = (x - paddle) / (PW / 2) * 1.0 + random.uniform(-0.08, 0.08)
        vx, vy, y = SPEED * math.sin(a), -SPEED * math.cos(a), PY - R
    if y > 1000 + R:
        serve()


def show():
    nodes = [{"type": "polyline", "points": [[LEFT, 1000], [LEFT, TOP], [RIGHT, TOP], [RIGHT, 1000]],
              "stroke": "#5a2fa0", "strokeWidth": 4, "glow": 24},
             {"type": "text", "id": "score", "x": 800, "y": 440, "text": str(24 - len(left)), "fontSize": 220,
              "fontWeight": 800, "align": "center", "fill": "#3d2270"},
             {"type": "text", "x": 800, "y": 690, "text": "of 24" if left else "all gone, click to play again",
              "fontSize": 36, "align": "center", "fill": "#7a55b8" if left else "#f1eaff"},
             {"type": "text", "x": 800, "y": 955, "text": "press where the paddle should go, or use A and D",
              "fontSize": 22, "align": "center", "fill": "#7a55b8"}]
    for i in sorted(left):
        bx, by = brick(i)
        c = COLORS[i // 8]
        nodes.append({"type": "rect", "id": f"b{i}", "x": bx, "y": by, "width": BW, "height": BH, "radius": 12,
                      "fill": {"type": "linear", "x1": 0, "y1": 0, "x2": 0, "y2": 1, "stops": [[0, c], [1, c + "88"]]},
                      "glow": {"size": 16, "color": c, "strength": 0.6}})
    for node, _ in shards.values():
        nodes.append(node)
    for n, (tx, ty) in enumerate(trail):
        nodes.append({"type": "circle", "x": tx, "y": ty, "r": R * (n + 1) / 37, "fill": "#ff5e87", "alpha": n / 180})
    nodes.append({"type": "rect", "id": "paddle", "x": paddle - PW / 2, "y": PY, "width": PW, "height": PH, "radius": 12,
                  "fill": {"type": "linear", "x1": 0, "y1": 0, "x2": 1, "y2": 0, "stops": [[0, "#a870ff"], [1, "#00b0ff"]]},
                  "glow": 30})
    nodes.append({"type": "circle", "id": "ball", "x": x, "y": y, "r": R, "fill": "#f1eaff",
                  "glow": {"size": 34, "color": "#ff5e87", "strength": 1}})
    print(json.dumps({"fps": 60, "background": {"type": "radial", "cx": 0.5, "cy": 0.4, "r": 0.8,
                                                "stops": [[0, "#1c0d38"], [1, "#0d0718"]]}, "children": nodes}), flush=True)


serve()
show()
for line in sys.stdin:
    e = json.loads(line)
    if e.get("x") is not None:   # play tells nothing of a pointer that only moves, so every press counts
        goal = e["x"]
    if e["type"] == "key":
        goal += {"a": -200, "d": 200}.get(e["key"], 0)
    goal = min(max(goal, LEFT + PW / 2), RIGHT - PW / 2)
    if e["type"] == "pointerdown" and not left:
        left, shards = set(range(24)), {}
        serve()
    if e["type"] == "frame":
        dt = min(e["dt"], 0.1)
        paddle += (goal - paddle) * (1 - math.exp(-25 * dt))
        for step in range(8):   # small steps, so that nothing is flown through
            if step % 3 == 0:
                trail = (trail + [(x, y)])[-36:]
            move(dt / 8)
        shards = {i: (node, age + dt) for i, (node, age) in shards.items() if age < 1}
        show()
