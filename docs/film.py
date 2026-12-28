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

# A film is a list of scenes: the arguments of e2d test, and steps of (what the line says, commands, how long to watch in ms).
FILMS = {
    "film": [
        (["docs/ball.js"], [
            ("docs/ball.js, twelve lines: a ball falls and bounces", [], 2600),
            ("A click throws it up and counts", ["click ball"], 1500),
            ("It follows the hand, since it is draggable", ["drag ball 420,300"], 2200),
        ]),
        (["apps/home/home.js", "--data", "apps/home/agents/12.json"], [
            ("home: one agent as an orb, drawn by a shader", [], 3000),
            ("Space opens the map of all twelve", ["key Space"], 2200),
            ("A click on a card shows what that agent says", ["click card-shader"], 2200),
            ("Tab goes to the next one that waits", ["key Tab"], 2200),
        ]),
    ],
    "towers": [
        (["apps/towers/towers.js", "--save", "tmp/film/save.json", "--seed", "3"], [
            ("towers: a tower defence game, in JavaScript", [], 1200),
            ("The first level", ["key 1"], 1000),
            ("A click places a tower beside the road", ["click 228,355"], 1000),
            ("and two more", ["click 468,355", "wait 300", "key 2", "click 228,595"], 1200),
            ("The first wave, at double speed", ["key n", "key f"], 9000),
            ("The next wave comes early", ["key n"], 6000),
        ]),
    ],
    "apps": [
        (["apps/disk/disk.js", "apps/disk/made.json"], [
            ("disk: where the space of a folder goes", [], 1500),
            ("Arrows walk the blocks", ["key ArrowRight"], 1200),
            ("Enter glides into a folder", ["key Enter"], 1600),
            ("and Backspace out again", ["key Backspace"], 1400),
        ]),
        (["apps/timeline/timeline.js", "--data", "apps/timeline/sample.json"], [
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
