#!/usr/bin/env python3
"""Ten scenes that stand still, beside the pictures that the spike made of the same scripts: check/pictures/*.png, a quarter as large. They were made once with
the spike's play: pictures.py make /path/of/play. The spike's own picture was judged good by eye.
What may differ: the edge of a shape by a pixel, the weight of letters, and the falling off of light, since Skia draws them now. What may not: where a thing is,
its size, its colour, what lies over what. So each small pixel is the mean of 16, a tenth of a line is no fault, and an area is."""
from lib import *
import numpy as np
from PIL import Image

HERE = ROOT / "check/pictures"
SCENES = {
    "shapes": """stage.add(rect({ x: 80, y: 80, width: 300, height: 200, radius: 40, fill: '#a870ff' }), circle({ x: 560, y: 180, r: 110, fill: '#00b0ff', stroke: '#fff', strokeWidth: 12 }),
        ellipse({ x: 850, y: 180, rx: 140, ry: 70, fill: '#ff5e87' }), arc({ x: 1200, y: 200, r: 110, start: -90, end: 140, stroke: '#2ee6a0', strokeWidth: 30 }),
        polygon({ points: [[100, 400], [400, 420], [330, 640], [60, 600]], fill: '#ffb020' }), polyline({ points: [[500, 400], [650, 640], [800, 400], [950, 640]], stroke: '#a870ff', strokeWidth: 24 }),
        line({ x1: 1050, y1: 400, x2: 1500, y2: 640, stroke: '#ff5e87', strokeWidth: 16 }), path({ d: 'M100 900 C 300 650 500 1000 700 750 S 1000 700 1100 900 Z', fill: '#370d4d', stroke: '#b82cff', strokeWidth: 8 }));""",
    "turned": """const g = stage.add(group({ x: 800, y: 500, rotation: 30, scale: [1.3, 0.8] }));
        for (let i = 0; i < 8; i++) g.add(group({ rotation: i * 45 }, [rect({ x: 150, y: -40, width: 200, height: 80, fill: i % 2 ? '#00b0ff' : '#ff5e87', rotation: 10 })]));
        g.add(rect({ x: 0, y: 0, width: 160, height: 160, pivot: [80, 80], rotation: 45, fill: '#a870ff' }));""",
    "paints": """stage.background = { type: 'linear', x1: 0, y1: 0, x2: 1, y2: 1, stops: ['#0d0718', '#370d4d'] };
        stage.add(rect({ x: 100, y: 100, width: 600, height: 350, fill: { type: 'linear', x1: 0, y1: 0, x2: 1, y2: 0, stops: ['#00b0ff', '#a870ff', '#ff5e87'] } }),
        rect({ x: 850, y: 100, width: 600, height: 350, fill: { type: 'radial', cx: 0.5, cy: 0.5, r: 0.5, stops: [[0, '#ffffff'], [0.4, '#ff5e87'], [1, 'rgba(255,94,135,0)']] } }),
        circle({ x: 400, y: 720, r: 180, fill: { type: 'linear', x1: 0, y1: 0, x2: 0, y2: 1, stops: [[0, '#2ee6a0'], [1, '#0d0718']] } }), rect({ x: 850, y: 550, width: 600, height: 350, fill: 'hsla(200, 100%, 50%, 0.4)' }));""",
    "strokes": """for (let i = 0; i < 7; i++) stage.add(line({ x1: 100, y1: 100 + i * 60, x2: 1500, y2: 130 + i * 60, stroke: '#a870ff', strokeWidth: 2 + i * 4, dash: [40, 10 + i * 8], dashOffset: i * 9 }));
        stage.add(rect({ x: 150, y: 600, width: 400, height: 300, stroke: '#00b0ff', strokeWidth: 20 }), path({ d: 'M700 900 L 900 600 L 1100 900 Z', stroke: '#ff5e87', strokeWidth: 30 }), circle({ x: 1350, y: 750, r: 140, stroke: '#fff', strokeWidth: 10, dash: [30, 20] }));""",
    "blends": """stage.add(rect({ x: 0, y: 0, width: 1600, height: 500, fill: '#5533aa' }), rect({ x: 0, y: 500, width: 1600, height: 500, fill: '#ffb020' }));
        ['normal', 'add', 'screen', 'multiply', 'overlay', 'darken', 'lighten', 'difference'].forEach((blend, i) => stage.add(rect({ x: 40 + i * 195, y: 200, width: 160, height: 600, fill: '#2ea0c0', alpha: 0.8, blend })));""",
    "groups": """const g = stage.add(group({ x: 200, y: 150, width: 500, height: 600, clip: true }, [rect({ x: -100, y: -100, width: 400, height: 400, fill: '#a870ff' }), circle({ x: 450, y: 500, r: 200, fill: '#00b0ff' })]));
        stage.add(group({ x: 900, y: 200, alpha: 0.5 }, [rect({ width: 400, height: 400, fill: '#ff5e87' }), rect({ x: 50, y: 50, width: 100, height: 100, fill: '#fff', visible: false }), rect({ x: 450, y: 0, width: 100, height: 400, fill: '#2ee6a0' })]));""",
    "words": """stage.add(text({ x: 100, y: 80, text: 'Neon on dark purple', fontSize: 120, fontWeight: 700, fill: '#f1eaff' }), text({ x: 100, y: 300, width: 600, fontSize: 44, fill: '#a870ff', text: 'A longer text that is wrapped in the width that it has, over a few lines.' }),
        text({ x: 1100, y: 300, text: 'in the middle', align: 'center', fontSize: 60, fill: '#00b0ff' }), text({ x: 1500, y: 450, text: 'at the right', align: 'right', fontSize: 60, fill: '#ff5e87' }), text({ x: 800, y: 700, text: 'turned', rotation: -20, fontSize: 160, fontWeight: 300, fill: '#2ee6a0' }));""",
    "light": """stage.background = '#0d0718'; stage.add(circle({ x: 400, y: 500, r: 120, fill: '#ff5e87', glow: 80 }), rect({ x: 700, y: 380, width: 240, height: 240, radius: 30, fill: '#1c1030', stroke: '#a870ff', strokeWidth: 4, glow: { size: 60, color: '#a870ff', strength: 1 } }), line({ x1: 1100, y1: 300, x2: 1450, y2: 700, stroke: '#00b0ff', strokeWidth: 10, glow: 50 }));""",
    "shader": """for (let i = 0; i < 10; i++) stage.add(rect({ x: i * 160, y: 0, width: 80, height: 1000, fill: '#a870ff' }));
        stage.add(shader({ x: 200, y: 200, width: 1200, height: 600, values: { bend: 0.05 }, code: 'void mainImage(out vec4 c, in vec2 p) { vec2 uv = p / iResolution.xy; vec3 under = texture(iChannel0, uv + vec2(sin(uv.y * 20.0) * bend, 0.0)).rgb; c = vec4(under * 0.5 + vec3(uv, 0.5) * 0.5, step(length(uv - 0.5), 0.45)); }' }));""",
    "canvas": """const c = canvas(); onFrame(() => { c.clearRect(0, 0, 1600, 1000); c.fillStyle = '#a870ff'; c.fillRect(100, 100, 300, 200); c.save(); c.translate(800, 300); c.rotate(0.4); c.strokeStyle = '#00b0ff'; c.lineWidth = 14; c.strokeRect(-150, -100, 300, 200); c.restore();
        c.beginPath(); c.moveTo(100, 900); c.quadraticCurveTo(500, 400, 900, 900); c.closePath(); c.fillStyle = '#ff5e87'; c.fill(); c.beginPath(); c.arc(1250, 650, 180, 0.3, 5); c.lineTo(1250, 650); c.fillStyle = '#2ee6a0'; c.fill(); c.fillStyle = '#fff'; c.font = '80px sans-serif'; c.fillText('canvas', 1050, 200); });""",
}

def small(engine, code):
    global E2D
    import lib
    lib.E2D, keep = engine, lib.E2D
    t = Test(script(code))
    lib.E2D = keep
    t.ask("wait 100")
    f = str(TMP / f"shot-{os.getpid()}.png")
    t.shot(f)
    t.end()
    if t.wrong(): ok("nothing is wrong with it", False, t.wrong())
    return Image.open(f).convert("RGB").reduce(4)

if sys.argv[1:2] == ["make"]:
    HERE.mkdir(exist_ok=True)
    for name, code in SCENES.items(): small(sys.argv[2], code).save(HERE / f"{name}.png", optimize=True)
    sys.exit(print("made", len(SCENES)))
for name, code in SCENES.items():
    now, then = small(E2D, code), Image.open(HERE / f"{name}.png").convert("RGB")
    d = np.abs(np.asarray(now).astype(float) - np.asarray(then)).max(2)
    # A square of 6 small pixels, 24 real ones: what is thin or at an edge is little in it, and what is another area is much. Letters may stand up to
    # 5 real pixels further at the end of a line, and text.py asks for their widths by itself. So with words the square is larger, and its mean colour counts.
    n = 24 if name in ("words", "canvas") else 6
    h, w = d.shape[0] // n * n, d.shape[1] // n * n
    block = lambda a: a[:h, :w].reshape(h // n, n, w // n, n, -1).mean((1, 3))
    worst = np.abs(block(np.asarray(now).astype(float)) - block(np.asarray(then).astype(float))).max(2) if n == 24 else block(d)[..., 0]
    y, x = np.unravel_index(worst.argmax(), worst.shape)
    if not ok(f"{name}: {d.mean():.2f} of 255 apart on average, {worst.max():.0f} in the worst place", d.mean() < 1.5 and worst.max() < 14, f"near {x * n * 4}, {y * n * 4} pixels"):
        now.save(TMP / f"{name}-now.png")
end()
