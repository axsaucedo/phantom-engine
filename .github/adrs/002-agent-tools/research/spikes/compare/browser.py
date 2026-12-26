#!/usr/bin/env python3
"""The same moving dots in a browser: plain canvas, SVG, and PixiJS. browser.py CHROMIUM PIXI.min.js     Nothing is shown, and the profile is empty.
Each frame ends with one pixel read back, so that the card has really finished, as e2d waits for its card. So it is time a frame and not frames shown."""
import sys, statistics, pathlib
from playwright.sync_api import sync_playwright
DOTS = """
const W = 2352, H = 1470, INK = ["#a870ff", "#00b0ff", "#ff5e87"]; let s = 7; const rnd = () => (s = s * 16807 % 2147483647) / 2147483647;
window.make = N => Array.from({ length: N }, (_, i) => ({ x: rnd() * W, y: rnd() * H, vx: rnd() * 4 - 2, vy: rnd() * 4 - 2, c: i % 3 }));
window.step = d => { d.x += d.vx; d.y += d.vy; if (d.x < 0 || d.x > W) d.vx = -d.vx; if (d.y < 0 || d.y > H) d.vy = -d.vy; };
window.W = W; window.H = H; window.INK = INK;
window.time = async frame => { const t = []; for (let i = 0; i < 40; i++) { await new Promise(requestAnimationFrame); const a = performance.now(); frame(); t.push(performance.now() - a); if (t.reduce((x, y) => x + y) > 15000) break; } const l = t.slice(Math.min(10, t.length - 1)).sort((x, y) => x - y); return l[l.length >> 1]; }; 0;
"""
HOW = {
 "canvas, one by one": """async N => { const c = document.createElement("canvas"); c.width = W; c.height = H; document.body.append(c); const g = c.getContext("2d"), dots = make(N);
   const r = await time(() => { g.fillStyle = "#0d0718"; g.fillRect(0, 0, W, H); for (const d of dots) { step(d); g.fillStyle = INK[d.c]; g.beginPath(); g.arc(d.x, d.y, 6, 0, 6.2832); g.fill(); } g.getImageData(0, 0, 1, 1); }); c.remove(); return r; }""",
 "PixiJS, a Graphics each": """async N => { const r = await pixi(N, (P, box, dots) => dots.map(d => box.addChild(new P.Graphics(window.shapes ??= new P.GraphicsContext().circle(0, 0, 6).fill("#ffffff"))))); return r; }""",
 "PixiJS, a Sprite each": """async N => await pixi(N, (P, box, dots, app) => { const t = app.renderer.generateTexture({ target: new P.Graphics().circle(0, 0, 6).fill("#ffffff"), antialias: true, resolution: 2 }); return dots.map(d => { const s = new P.Sprite(t); s.anchor.set(.5); return box.addChild(s); }); })""",
 "PixiJS, particles": """async N => await pixi(N, (P, box, dots, app) => { const t = app.renderer.generateTexture({ target: new P.Graphics().circle(0, 0, 6).fill("#ffffff"), antialias: true, resolution: 2 }); const c = new P.ParticleContainer({ dynamicProperties: { position: true } }); box.addChild(c); return dots.map(d => { const p = new P.Particle({ texture: t, anchorX: .5, anchorY: .5 }); c.addParticle(p); return p; }); })""",
}
PIXI = """window.pixi = async (N, fill) => { const P = PIXI, app = new P.Application(); await app.init({ width: W, height: H, background: "#0d0718", preference: "webgl", antialias: true, autoStart: false, sharedTicker: false }); document.body.append(app.canvas);
  window.shapes = undefined; const dots = make(N), all = fill(P, app.stage, dots, app); dots.forEach((d, i) => all[i].tint = INK[d.c]); const gl = app.renderer.gl, px = new Uint8Array(4);
  const r = await time(() => { for (let i = 0; i < N; i++) { const d = dots[i], n = all[i]; step(d); n.x = d.x; n.y = d.y; } app.renderer.render(app.stage); gl.readPixels(0, 0, 1, 1, gl.RGBA, gl.UNSIGNED_BYTE, px); }); app.destroy(true, true); return r; }; 0;"""
with sync_playwright() as p:
    b = p.chromium.launch(executable_path=sys.argv[1], headless=True, args=["--use-angle=metal", "--enable-gpu", "--ignore-gpu-blocklist"])
    try:
        g = b.new_page(viewport={"width": 2352, "height": 1470}); g.set_default_timeout(120000); g.on("pageerror", lambda e: print("page:", e)); g.set_content("<body style='margin:0'></body>")
        print("card:", g.evaluate("(() => { const g = document.createElement('canvas').getContext('webgl'); const e = g.getExtension('WEBGL_debug_renderer_info'); return e ? g.getParameter(e.UNMASKED_RENDERER_WEBGL) : 'unknown'; })()"), "| browser", b.version)
        g.evaluate(DOTS); g.add_script_tag(content=pathlib.Path(sys.argv[2]).read_text()); g.evaluate(PIXI)
        print(f"{'':26}{'N':>8}{'ms a frame':>12}{'a second':>10}")
        for name, how in HOW.items():
            for n in (100, 1000, 5000, 10000, 20000, 50000, 100000):
                ms = g.evaluate(how, n); print(f"{name:26}{n:8}{ms:12.1f}{1000 / max(ms, 0.01):10.0f}", flush=True)
                if ms > 700: break
    finally: b.close()
