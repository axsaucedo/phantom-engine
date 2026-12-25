import json, math, random, sys

SKY = """
float hash(vec2 p) { return fract(sin(dot(p, vec2(127.1, 311.7))) * 43758.5453); }
float noise(vec2 p) {
    vec2 i = floor(p), f = fract(p);
    f = f * f * (3.0 - 2.0 * f);
    return mix(mix(hash(i), hash(i + vec2(1.0, 0.0)), f.x),
               mix(hash(i + vec2(0.0, 1.0)), hash(i + vec2(1.0, 1.0)), f.x), f.y);
}
float fbm(vec2 p) {
    float v = 0.0, a = 0.5;
    for (int i = 0; i < 5; i++) { v += a * noise(p); p = p * 2.03 + vec2(17.0, 9.0); a *= 0.5; }
    return v;
}
float rain(vec2 p, float columns, float speed) {
    p.x = (p.x + p.y * 0.14) * columns;
    float id = floor(p.x), h = hash(vec2(id, columns));
    float y = fract(p.y * 0.6 + iTime * speed * (0.8 + 0.4 * h) + h * 17.0);
    return step(0.45, fract(h * 91.7)) * exp(-y * 14.0) * smoothstep(0.0, 0.02, y) * smoothstep(0.14, 0.04, abs(fract(p.x) - 0.5));
}
void mainImage(out vec4 fragColor, in vec2 fragCoord) {
    vec2 uv = fragCoord / iResolution.xy;
    vec2 p = vec2(uv.x * 1.6, uv.y) * 2.6;
    float t = iTime * 0.12;
    vec2 q = vec2(fbm(p + vec2(t, 0.0)), fbm(p + vec2(5.2, 1.3 - t)));
    float n = fbm(p + 2.6 * q + vec2(t * 1.5, t * 0.4));
    vec3 c = mix(vec3(0.03, 0.015, 0.07), vec3(0.32, 0.13, 0.62), smoothstep(0.3, 0.8, n));
    c = mix(c, vec3(0.0, 0.42, 0.75), smoothstep(0.45, 0.8, q.x) * 0.55);
    c += vec3(1.0, 0.25, 0.5) * pow(max(n, 0.0), 5.0) * 1.6;
    c *= 0.45 + 0.75 * uv.y;
    // far lightning inside the clouds, now and then
    float beat = floor(iTime * 1.3);
    float on = step(0.72, hash(vec2(beat, 3.0))) * exp(-6.0 * fract(iTime * 1.3));
    vec2 at = vec2(hash(vec2(beat, 7.0)), 0.6 + 0.4 * hash(vec2(beat, 9.0)));
    c += vec3(0.55, 0.45, 1.0) * on * n * 1.6 * exp(-7.0 * dot(uv - at, uv - at));
    vec2 d = (uv - vec2(hitx, hity)) * vec2(1.6, 1.0);
    c += vec3(0.8, 0.5, 1.0) * hit * n * 1.3 * exp(-5.0 * dot(d, d));
    vec2 r = vec2(uv.x * 1.6, uv.y);
    c += vec3(0.5, 0.75, 1.0) * (0.5 * rain(r, 45.0, 1.1) + 0.3 * rain(r, 80.0, 0.8) + 0.2 * rain(r, 130.0, 0.6));
    fragColor = vec4(c, 1.0);
}
"""

bursts, count = [], 0


def fade(ms):
    return {"from": 1, "to": 0, "duration": ms, "ease": "ease-out"}


def burst(n, x, y):
    # particles has no single burst, and a changed rate wipes those that fly, so the sparks are circles
    sparks = []
    for i in range(32):
        a, far, ms = random.uniform(0, 2 * math.pi), random.uniform(60, 420), random.uniform(700, 1900)
        sparks.append({"type": "circle", "id": f"spark{n}-{i}", "r": random.uniform(4, 10), "blend": "add",
                       "fill": random.choice(["#ffd9e4", "#ff5e87", "#a870ff", "#00b0ff"]),
                       "animate": {"x": {"from": 0, "to": far * math.cos(a), "duration": ms, "ease": "ease-out"},
                                   "y": {"from": 0, "to": far * math.sin(a), "duration": ms, "ease": "ease-out"},
                                   "scale": {"from": 1, "to": 0, "duration": ms, "ease": "ease-in"}}})
    return {"type": "group", "id": f"burst{n}", "children": [
        {"type": "polyline", "id": f"bolt{n}", "points": bolt(x, y), "stroke": "#f1eaff", "strokeWidth": 5,
         "glow": {"size": 40, "color": "#a870ff", "strength": 1}, "animate": {"alpha": fade(600)}},
        {"type": "circle", "id": f"flash{n}", "x": x, "y": y, "r": 130, "blend": "add",
         "fill": {"type": "radial", "cx": 0.5, "cy": 0.5, "r": 0.5,
                  "stops": [[0, "#ffffff"], [0.3, "#ff5e87"], [1, "#ff5e8700"]]},
         "animate": {"alpha": fade(700), "scale": {"from": 0.3, "to": 1.6, "duration": 700, "ease": "ease-out"}}},
        {"type": "circle", "id": f"ring{n}", "x": x, "y": y, "r": 260, "stroke": "#00b0ff", "strokeWidth": 6, "glow": 30,
         "animate": {"alpha": fade(1100), "scale": {"from": 0.05, "to": 1, "duration": 1100, "ease": "ease-out"}}},
        {"type": "group", "id": f"sparks{n}", "x": x, "children": sparks,
         "animate": {"y": {"from": y, "to": y + 260, "duration": 1900, "ease": "ease-in"}}},
    ]}


def show():
    last = bursts[-1] if bursts else {"x": 0, "y": 0, "age": 9}
    print(json.dumps({"fps": 30 if bursts else 0, "background": "#0d0718", "children": [
        {"type": "shader", "id": "sky", "code": SKY,
         "values": {"hit": max(0, 1 - last["age"]) ** 2, "hitx": last["x"] / 1600, "hity": 1 - last["y"] / 1000}},
        {"type": "particles", "id": "embers", "x": 0, "y": 1010, "width": 1600, "height": 10, "rate": 22,
         "life": [4000, 8000], "speed": [50, 150], "direction": -80, "spread": 50, "size": [3, 7], "sizeEnd": 0,
         "color": "#ff5e87", "colorEnd": "#a870ff", "blend": "add"},
    ] + [b["node"] for b in bursts]}), flush=True)


def bolt(x, y):
    points, at = [[x, y]], x
    for i in range(1, 13):
        at += random.uniform(-45, 45)
        points.append([at, y * (1 - i / 12)])
    return points


show()
for line in sys.stdin:
    e = json.loads(line)
    if e["type"] == "pointerdown":   # empty ground, and a shader is that, gives no click
        count += 1
        bursts.append({"x": e["x"], "y": e["y"], "age": 0, "born": None, "node": burst(count, e["x"], e["y"])})
        show()
    elif e["type"] == "frame":
        for b in bursts:
            if b["born"] is None:
                b["born"] = e["t"]
            b["age"] = e["t"] - b["born"]
        bursts = [b for b in bursts if b["age"] < 3]
        show()
