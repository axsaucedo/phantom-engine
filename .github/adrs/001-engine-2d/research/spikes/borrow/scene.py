"""Writes scene.json, the one scene that every renderer draws: python3 scene.py > scene.json. Fixed seed, so it is always the same."""
import json, math, random

random.seed(7)
W, H = 2352, 1518
hexa = lambda v: "#%06x" % v
cards = []
for i in range(12):
    c, r = i % 4, i // 4
    cards.append(dict(x=90 + c * 570, y=100 + r * 440, w=440, h=230, r=28, top="#2a1548", bottom="#140a26",
                      title="Agent %02d renders" % (i + 1), body="waits for a frame, 60fps"))
mid = lambda i: (cards[i]["x"], cards[i]["y"] + 115)
links = []
for a, b in [(0, 1), (1, 2), (2, 3), (4, 5), (5, 6), (6, 7), (8, 9), (9, 10), (10, 11), (0, 5), (5, 10), (1, 6), (6, 11), (8, 5)]:
    (x0, y0), (x1, y1) = mid(a), mid(b)
    x0 += 440
    d = max(60, (x1 - x0) / 2)
    links.append([x0, y0, x0 + d, y0, x1 - d, y1, x1, y1])
dots = [dict(x=round(random.uniform(0, W), 1), y=round(random.uniform(0, H), 1), r=round(random.uniform(4, 26), 1),
             fill=random.choice(["#00b0ff", "#ff5e87", "#a870ff"]), alpha=round(random.uniform(.1, .5), 2)) for _ in range(200)]
path = []
for i in range(500):
    a = i / 500 * 2 * math.pi
    r = 300 + 60 * math.sin(9 * a) + 18 * math.sin(41 * a)
    path.append([round(1180 + r * 1.7 * math.cos(a), 1), round(760 + r * math.sin(a), 1)])
print(json.dumps(dict(
    w=W, h=H, ground="#0d0718", cards=cards, links=links, dots=dots,
    path=dict(points=path, fill="#a870ff", alpha=.16, stroke="#ff5e87", width=3, dash=[18, 10]),
    picture=dict(size=256, x=1960, y=1200, scale=1.4, turn=.35),
    line=dict(text="日本語のテキスト  مرحبا بالعالم  नमस्ते दुनिया  🙂🚀👩‍💻", x=640, y=1480, size=44, fill="#f1eaff"),
), ensure_ascii=False, indent=None, separators=(",", ":")).replace('],"', '],\n"').replace("},{", "},\n{"))
