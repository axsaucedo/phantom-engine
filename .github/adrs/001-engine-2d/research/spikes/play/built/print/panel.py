import json, math, os, sys

DATA = os.path.join(os.path.dirname(os.path.abspath(__file__)), "data.json")
COLORS = ["#a870ff", "#00b0ff", "#ff5e87"]
gauges, load = {}, []   # where things are heading
shown, shown_load = {}, []   # where they are now


def read():
    global gauges, load
    try:
        with open(DATA) as f:
            data = json.load(f)
        gauges, load = ({g["name"]: float(g["value"]) for g in data["gauges"]},
                        [float(v) for v in data["load"]] or [0.0])
    except (OSError, ValueError, KeyError, TypeError):
        pass  # caught half written: the next look finds it whole


def waves():
    n = len(shown_load)
    near = [f"bump(x * {float(max(n - 1, 1))} - {float(i)})" for i in range(n)]
    code = """
float bump(float d) { return exp(-d * d * 1.5); }
float level(float x) { return (%s) / (%s); }
void mainImage(out vec4 fragColor, in vec2 fragCoord) {
    vec2 uv = fragCoord / iResolution.xy;
    float x = uv.x, l = clamp(level(x), 0.0, 1.0);
    vec3 c = vec3(0.0);
    for (int i = 0; i < 6; i++) {
        float f = float(i);
        float slow = sin(x * (6.0 + f * 1.1) + iTime * (0.9 + f * 0.13) + f * 0.9);
        float fast = sin(x * (17.0 + f * 2.3) - iTime * (3.0 + f * 0.35) + f * 1.7);
        float y = 0.45 + (0.03 + 0.24 * l) * slow + 0.2 * l * l * fast;
        float d = abs(uv.y - y);
        vec3 col = mix(vec3(0.0, 0.69, 1.0), vec3(0.66, 0.44, 1.0), min(f / 3.0, 1.0));
        col = mix(col, vec3(1.0, 0.37, 0.53), clamp(f / 2.5 - 1.2, 0.0, 1.0));
        c += col * (0.0035 / (d + 0.003)) * (0.45 + 0.7 * l);
        c += col * 0.05 * smoothstep(y, y - 0.35, uv.y) * smoothstep(0.0, 0.4, uv.y) * step(uv.y, y);
    }
    c *= smoothstep(0.0, 0.06, uv.y) * smoothstep(1.0, 0.9, uv.y);
    float a = clamp(max(c.r, max(c.g, c.b)), 0.0, 1.0);
    fragColor = vec4(c / max(a, 0.001), a);
}
""" % (" + ".join(f"l{i} * {b}" for i, b in enumerate(near)), " + ".join(near))
    return {"type": "shader", "id": "waves", "x": 0, "y": 530, "width": 1600, "height": 470,
            "code": code, "values": {f"l{i}": round(v, 4) for i, v in enumerate(shown_load)}}


def gauge(i, name, value, x, r):
    color = COLORS[i % 3]
    v = min(max(value, 0), 1)
    c = r * math.sqrt(0.5)
    arc = f"M {-c:.2f} {c:.2f} A {r} {r} 0 1 1 {c:.2f} {c:.2f}"
    length = 1.5 * math.pi * r
    tip = math.radians(135 + 270 * v)
    return {"type": "group", "id": name, "x": x, "y": 330, "children": [
        {"type": "circle", "r": r * 0.8, "fill": {"type": "radial", "cx": 0.5, "cy": 0.5, "r": 0.5,
                                                  "stops": [[0, "#2a1450"], [1, "#140a26"]]}},
        {"type": "path", "d": arc, "stroke": "#2b1a48", "strokeWidth": r * 0.12},
        {"type": "path", "d": arc, "stroke": color, "strokeWidth": r * 0.12, "glow": 30,
         "dash": [length, length], "dashOffset": length * (1 - v)},
        {"type": "circle", "x": r * math.cos(tip), "y": r * math.sin(tip), "r": r * 0.085, "fill": "#f1eaff",
         "glow": {"size": 30, "color": color, "strength": 1}},
        {"type": "text", "y": -r * 0.36, "text": f"{round(value * 100)}%", "fontSize": r * 0.48,
         "fontWeight": 700, "align": "center", "fill": "#f1eaff"},
        {"type": "text", "y": r * 0.62, "text": name, "fontSize": r * 0.2, "align": "center", "fill": color},
    ]}


def show():
    n = max(len(shown), 1)
    step = 1500 / n
    r = min(180, step * 0.36)
    print(json.dumps({"fps": 30, "background": {"type": "linear", "x1": 0, "y1": 0, "x2": 0, "y2": 1,
                                                "stops": [[0, "#0d0718"], [1, "#1a0b33"]]},
                      "children": [waves()] + [gauge(i, name, v, 50 + step * (i + 0.5), r)
                                               for i, (name, v) in enumerate(shown.items())]}), flush=True)


read()
shown, shown_load = {name: 0.0 for name in gauges}, list(load) or [0.0]
show()
last = 0
for line in sys.stdin:
    e = json.loads(line)
    if e["type"] != "frame":
        continue
    if e["t"] - last > 0.2:
        last = e["t"]
        read()
    k = 1 - math.exp(-5 * e["dt"])   # nine tenths of the way in half a second
    shown = {name: shown.get(name, 0) + (v - shown.get(name, 0)) * k for name, v in gauges.items()}
    old = shown_load + [0.0] * len(load)
    shown_load = [old[i] + (v - old[i]) * k for i, v in enumerate(load)] or [0.0]
    show()
