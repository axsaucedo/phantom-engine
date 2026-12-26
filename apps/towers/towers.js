// A tower defence game. The rules are in sim.js, the map in view.js; here are the hand and the clock.
load("sim.js");
load("view.js");
const seedAt = args.indexOf("--seed");
begin(seedAt >= 0 ? Number(args[seedAt + 1]) || 1 : Date.now() % 1000000);

let pick = "spark", sel = null, cur = { x: 3, y: 4 }, at = { x: 3, y: 4, r: 0 }, paused = false, speed = 1, preview = null;
const KINDS = Object.keys(TOWERS);
const under = () => g.towers.find(t => t.x === cur.x && t.y === cur.y);

function layout() {
  const w = stage.width = screen.width, h = stage.height = screen.height;
  k = Math.min(1.5, Math.max(1, Math.min(w / 1600, h / 990)));
  const head = 64 * k, foot = 44 * k, side = 350 * k, pad = 14 * k;
  s = Math.floor(Math.min((w - side - 3 * pad) / COLS, (h - head - foot) / ROWS));
  // The map and the panel stay together in the middle, whatever the shape of the pane.
  const high = Math.min(h, Math.max(head + ROWS * s + foot, 880 * k)), top = Math.round((h - high) / 2);
  mx = Math.round((w - COLS * s - pad - side) / 2); my = Math.round(top + head);
  drawLand(); build(mx + COLS * s + pad, side, top, high, head, foot); wake();
}

function drawCursor() {
  const x = X(at.x), y = Y(at.y), t = sel || under(), kind = t ? t.kind : pick, ok = t || (kind && free(cur.x, cur.y) && g.coins >= TOWERS[kind].price);
  const c = kind && ok ? TOWERS[kind].color : DIM;
  ctx.lineWidth = 2 * k;
  to(reach, { x: x - mx, y: y - my, r: at.r * s, fill: c + "14", stroke: c + "88", visible: at.r > 0.1 });
  ctx.strokeStyle = c; ctx.strokeRect(x - s * 0.47, y - s * 0.47, s * 0.94, s * 0.94);
  // With a tower chosen the hand can be elsewhere, and Enter builds there.
  preview = pick && free(cur.x, cur.y) && g.coins >= TOWERS[pick].price ? { x: sel ? cur.x : at.x, y: sel ? cur.y : at.y } : null;
  if (!preview) return;
  const c2 = TOWERS[pick].color, px = X(preview.x), py = Y(preview.y);
  if (sel) { ctx.strokeStyle = c2 + "88"; ctx.strokeRect(px - s * 0.47, py - s * 0.47, s * 0.94, s * 0.94); }
  ctx.globalAlpha = 0.5; shape(SHAPES[pick], px, py, s * 0.86, -Math.PI / 2, c2); ctx.globalAlpha = 1;
}
// The cursor and its circle glide, fast and then settling, in about 200 ms.
function glide(dt) {
  const t = sel || under(), to = sel || cur, r = t ? t.range : pick && free(cur.x, cur.y) ? TOWERS[pick].range : 0, f = 1 - Math.exp(-dt * 18);
  const off = Math.abs(to.x - at.x) + Math.abs(to.y - at.y) + Math.abs(r - at.r);
  if (off < 0.01) { at = { x: to.x, y: to.y, r }; return false; }
  at.x += (to.x - at.x) * f; at.y += (to.y - at.y) * f; at.r += (r - at.r) * f;
  return true;
}

let stop = null, left = 0;
function frame(t, dt) {
  dt = Math.min(dt, 0.1); seenAt = Date.now();
  const runs = !paused && !g.over && g.wave > 0;
  if (runs) { left += dt * speed; while (left >= STEP) { step(); left -= STEP; } }
  g.news.forEach(show); g.news.length = 0;
  moveFx(dt);
  const glides = glide(dt);
  draw(drawCursor);
  const counts = refresh(dt);
  // Nothing is drawn while nothing moves.
  if (!runs && !glides && !counts && !fx.length && !shake) { stop(); stop = null; }
}
function wake() { stage.fps = 60; if (!stop) stop = onFrame(frame); }

function refuse(says) { fx.push({ what: "word", ...(sel || cur), says, t: 0, life: 1.2 }); }
const lacks = price => refuse(price - g.coins + " coins short");
function better(i) {
  const t = sel;
  if (t && !t.has.includes(i) && !improve(t, i) && !g.over) lacks(TOWERS[t.kind].better[i].price);
}
function choose(kind) { pick = kind; sel = null; }
function use() {
  const t = under();
  if (t) { sel = sel === t ? null : t; return; }
  sel = null;
  if (!pick || g.over) return;
  if (!free(cur.x, cur.y)) refuse("not here");
  else if (!place(pick, cur.x, cur.y)) lacks(TOWERS[pick].price);
}
function drop(t) { if (!t) return; sell(t); sel = null; }
const mine = () => sel || under();
const KEYS = {
  Enter: use, Space: use, Escape: () => { if (sel) sel = null; else pick = null; },
  n: call, p: () => { paused = !paused && !g.over; }, f: () => { speed = 3 - speed; }, q: () => quit(0),
  u: () => better(0), i: () => better(1), x: () => drop(sel),
  t: () => { const t = sel; if (t) t.aim = AIMS[(AIMS.indexOf(t.aim) + 1) % 3]; },
  r: () => { if (g.over) { begin(g.seed + 1); paused = false; sel = null; fx = []; } },
};
KINDS.forEach((kind, i) => { KEYS[i + 1] = () => choose(kind); });
const WAYS = { ArrowUp: [0, -1], ArrowDown: [0, 1], ArrowLeft: [-1, 0], ArrowRight: [1, 0] };
on("key", e => {
  if (WAYS[e.key]) { const n = e.shift ? 4 : 1; sel = null; cur = { x: Math.max(0, Math.min(COLS - 1, cur.x + WAYS[e.key][0] * n)), y: Math.max(0, Math.min(ROWS - 1, cur.y + WAYS[e.key][1] * n)) }; }
  else if (KEYS[e.key]) KEYS[e.key]();
  wake();
});
const tileAt = e => { const x = Math.floor((e.x - mx) / s), y = Math.floor((e.y - my) / s); return x >= 0 && y >= 0 && x < COLS && y < ROWS ? { x, y } : null; };
on("pointermove", e => { hover(e); const c = tileAt(e); if (c && !(c.x === cur.x && c.y === cur.y)) { cur = c; wake(); } });
on("click", e => { const c = tileAt(e); if (c) { cur = c; use(); wake(); } });
load("panel.js");
// e2d stops the picture after a minute without a hand. Then the game says that it waits, and does not just stand still.
let seenAt = Date.now();
setInterval(() => { if (stop && !paused && Date.now() - seenAt > 3000) { paused = true; refresh(0); } }, 1000);
on("resize", layout);
layout();
