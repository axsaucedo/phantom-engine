"""Makes the films of the README from the real program.

Each film is a story of keys, clicks and waits that is given to `e2d test`. That draws without a screen and on a clock of its own, so a film takes seconds to make and never opens a window. A picture is kept every 50 ms of that clock, a line below it says what happens, and all of them become one animated WebP.

    python3 docs/film.py            all films
    python3 docs/film.py towers     one of them
"""
import os, pathlib, shutil, subprocess, sys
from PIL import Image, ImageDraw, ImageFont

ROOT = pathlib.Path(__file__).resolve().parents[1]
E2D = os.environ.get("E2D", str(ROOT / "tmp/target/release/e2d"))
TMP = ROOT / "tmp/film"
STEP, WIDTH, BAR = 50, 800, 34

PILOT = r"""js globalThis.pilot = () => { const key = c => c[0] + "," + c[1], W4 = [[1,0],[-1,0],[0,1],[0,-1]], open = (c, b) => c[0] >= 0 && c[1] >= 0 && c[0] < g.cols && c[1] < g.rows && !b.has(key(c)); const start = g.body[0], body = new Set(g.body.slice(0, -1).map(key)); const from = came(); const fill = c => { const seen = new Set([key(c)]), q = [c]; while (q.length && seen.size < g.body.length * 2 + 20) { const x = q.shift(); for (const w of W4) { const n = [x[0] + w[0], x[1] + w[1]]; if (open(n, body) && !seen.has(key(n))) { seen.add(key(n)); q.push(n); } } } return seen.size; }; const far = new Map([[key(g.berry), 0]]), q = [g.berry]; while (q.length) { const x = q.shift(); for (const w of W4) { const n = [x[0] + w[0], x[1] + w[1]]; if (!far.has(key(n)) && open(n, body)) { far.set(key(n), far.get(key(x)) + 1); q.push(n); } } } let bestW = null, least = 1e9; for (const w of W4) { if (w[0] === -from[0] && w[1] === -from[1]) continue; const n = [start[0] + w[0], start[1] + w[1]]; if (!open(n, body)) continue; const room = fill(n), cost = (far.get(key(n)) ?? 500) + (room < g.body.length ? 1000 - room : 0); if (cost < least) { least = cost; bestW = w; } } if (bestW) { g.way = bestW; queue = []; } }, globalThis.lastHead = "", onFrame(() => { if (mode === "play" && part < 0.3 && g.body[0].join() !== lastHead) { lastHead = g.body[0].join(); pilot(); } }), 0"""

# A film is a list of scenes: the arguments of e2d test, and steps of (what the line says, commands, how long to watch in ms).
FILMS = {
    "film": [
        (["docs/ball.js"], [
            ("docs/ball.js, twelve lines: a ball falls and bounces", [], 2600),
            ("A click throws it up and counts", ["click ball"], 1500),
            ("It follows the hand, since it is draggable", ["drag ball 420,300"], 2200),
        ]),
        # Nobody plays in a film, so the way to the berry is found by a few lines. A person has the arrows.
        (["apps/snake/snake.js", "--alone", "--seed", "5", "--save", "tmp/film/snake.json"], [
            ("snake: a game beside agents that work", [], 1400),
            ("It runs on curves, and the ground is lit", ["key ArrowRight", PILOT], 9000),
            ("Space stops it, and the game is kept", ["key Space"], 1800),
        ]),
    ],
    "towers": [
        (["examples/towers/towers.js", "--save", "tmp/film/save.json", "--seed", "3"], [
            ("towers: a tower defence game, in JavaScript", [], 1200),
            ("The first level", ["key 1"], 1000),
            ("A click places a tower beside the road", ["click 228,355"], 1000),
            ("and two more", ["click 468,355", "wait 300", "key 2", "click 228,595"], 1200),
            ("The first wave, at double speed", ["key n", "key f"], 9000),
            ("The next wave comes early", ["key n"], 6000),
        ]),
    ],
    "apps": [
        (["examples/disk/disk.js", "examples/disk/made.json"], [
            ("disk: where the space of a folder goes", [], 1500),
            ("Arrows walk the blocks", ["key ArrowRight"], 1200),
            ("Enter glides into a folder", ["key Enter"], 1600),
            ("and Backspace out again", ["key Backspace"], 1400),
        ]),
        (["examples/timeline/timeline.js", "--data", "examples/timeline/sample.json"], [
            ("timeline: what agents did over two days", [], 1800),
            ("The wheel zooms in", ["wheel 800,500 -1", "wait 150", "wheel 800,500 -1", "wait 150", "wheel 800,500 -1"], 1800),
        ]),
        (["apps/dashboard/dashboard.js", "--data", "apps/dashboard/data/27.json"], [
            ("dashboard: sessions as a map, and who waits", [], 2400),
            ("n goes to the one that waits longest", ["key n"], 2000),
            ("A drag moves the map", ["drag 700,700 500,450"], 1800),
            ("Backspace goes back one step: it closes the card", ["key Backspace"], 1400),
            ("and once more, it brings the map back", ["key Backspace"], 1600),
        ]),
    ],
}

def font(size):
    for f in ("/System/Library/Fonts/SFNS.ttf", "/System/Library/Fonts/Helvetica.ttc"):
        if os.path.exists(f):
            return ImageFont.truetype(f, size)
    return ImageFont.load_default(size)

def scene(args, steps, at):
    """Runs one scene and gives its pictures with their lines."""
    lines, shots = ["size 100x31"], []
    for says, commands, ms in steps:
        lines += commands
        for _ in range(ms // STEP):
            f = at / f"{len(shots):04}.png"
            lines += [f"wait {STEP}", f"shot {f}"]
            shots.append((f, says))
    # The made list of the dashboard has its ages from this moment.
    r = subprocess.run([E2D, "test", *args], input="\n".join(lines) + "\n", text=True, capture_output=True, cwd=ROOT, env={**os.environ, "DASHBOARD_NOW": "1798300000"})
    wrong = [l for l in r.stdout.splitlines() if l.startswith("wrong")]
    if wrong or r.returncode:
        sys.exit(f"{args}: {wrong or r.stdout[-500:] + r.stderr[-500:]}")
    return shots

def film(name):
    at = TMP / name
    shutil.rmtree(at, ignore_errors=True)
    frames, letters = [], font(18)
    for i, (args, steps) in enumerate(FILMS[name]):
        (at / str(i)).mkdir(parents=True)
        for f, says in scene(args, steps, at / str(i)):
            # What lets the terminal through stands on its dark ground here.
            shot = Image.open(f).convert("RGBA")
            shot = Image.alpha_composite(Image.new("RGBA", shot.size, "#0d0718"), shot).convert("RGB")
            height = WIDTH * shot.height // shot.width
            frame = Image.new("RGB", (WIDTH, height + BAR), "#0d0718")
            frame.paste(shot.resize((WIDTH, height), Image.LANCZOS))
            ImageDraw.Draw(frame).text((14, height + 6), says, font=letters, fill="#f1eaff")
            frames.append(frame)
    out = ROOT / "docs" / f"{name}.webp"
    frames[0].save(out, save_all=True, append_images=frames[1:], duration=STEP, loop=0, quality=70, method=6)
    print(f"{out.relative_to(ROOT)}: {len(frames)} pictures, {out.stat().st_size // 1024} KB")

for name in sys.argv[1:] or FILMS:
    film(name)
