// A tower defence game. The rules are in sim.js, the map in view.js; here are the hand and the clock.
load("sim.js");
load("view.js");
const seedAt = args.indexOf("--seed");
let seed = seedAt >= 0 ? Number(args[seedAt + 1]) || 1 : Date.now() % 1000000, opened = false;
begin(seed);
load("store.js");
readKept();

let pick = "spark", sel = null, cur = { x: 3, y: 4 }, at = { x: 3, y: 4, r: 0 }, paused = false, speed = 1, preview = null;
const KINDS = Object.keys(TOWERS);
const under = () => g.towers.find(t => t.x === cur.x && t.y === cur.y);

function layout() {
  const w = stage.width = screen.width, h = stage.height = screen.height;
  k = Math.min(1.5, Math.max(1, Math.min(w / 1600, h / 990)));
  const playing = home.visible = view !== "game";
  for (const n of [land0, reachIn, panel]) n.visible = !playing;
  if (playing) { if (stop) { stop(); stop = null; } ctx.clearRect(0, 0, w, h); buildHome(w, h); return; }
  const u = n => n * k, pad = u(14), side = u(350), longest = tall(KEYLINE, w - side - 3 * pad), lower = tall(KEYLINE, w - 2 * pad);
  // Beside the map, or under it in one or two columns: whatever leaves the larger map.
  const two = w >= 2 * side + 3 * pad, under = two ? u(440) : u(890);
  const tile = (wide, high) => Math.floor(Math.min(wide / COLS, high / ROWS));
  const headOf = wide => wide < u(860) ? u(98) : u(64);
  const s1 = tile(w - side - 3 * pad, h - headOf(w - side - 3 * pad) - longest), s2 = tile(w - 2 * pad, h - headOf(w - 2 * pad) - lower - under - 2 * pad);
  const beside = s1 >= s2;
  s = Math.max(8, s1, s2);
  const wide = COLS * s, head = headOf(wide), foot = beside ? longest : lower;
  // All of it stays together in the middle, whatever the shape of the pane.
  const high = beside ? Math.min(h, Math.max(head + ROWS * s + foot, u(930))) : head + ROWS * s + 2 * pad + under + foot, top = Math.max(0, Math.round((h - high) / 2));
  mx = Math.round((w - wide - (beside ? pad + side : 0)) / 2); my = Math.round(top + head);
  const low = top + high - foot, y0 = my + ROWS * s + pad, x0 = (w - (two ? 2 * side + pad : side)) / 2;
  const at = beside ? { shop: [mx + wide + pad, my], one: [mx + wide + pad, my + u(334)], next: [mx + wide + pad, low - u(184)], two: [mx + wide + pad, top + u(10)], menu: [mx + wide + pad, low - u(238)] }
    : two ? { two: [x0, y0], shop: [x0, y0 + u(58)], one: [x0 + side + pad, y0], next: [x0 + side + pad, y0 + u(256)], menu: [x0, y0 + u(392)] }
    : { two: [x0, y0], shop: [x0, y0 + u(58)], one: [x0, y0 + u(392)], menu: [x0, y0 + u(646)], next: [x0, y0 + u(706)] };
  drawLand(); build(at, side, top, low, beside ? wide : w - 2 * pad, beside ? mx : pad); wake();
}
const KEYLINE = "1-4 tower   arrows move   enter place or select   u i improve   t aim   x sell   n wave   p pause   f speed   m levels   q quit";
const tall = (words, width) => textHeight(words, 20 * k, width) + 18 * k;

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

let stop = null, left = 0, byTimer = false;
function frame(t, dt) {
  dt = Math.min(dt, 0.1); seenAt = Date.now(); byTimer = false;
  const runs = !paused && !g.over && g.wave > 0;
  if (runs) { left += dt * speed; while (left >= STEP) { step(); left -= STEP; } }
  const told = g.news.some(n => n.what === "wave" || n.what === "clear" || n.what === "over");
  g.news.forEach(show); g.news.length = 0;
  if (told) keep();
  moveFx(dt);
  const glides = glide(dt);
  draw(drawCursor);
  const counts = refresh(dt);
  // Nothing is drawn while nothing moves.
  if (!runs && !glides && !counts && !fx.length && !shake) { stop(); stop = null; }
}
function wake() { if (view !== "game") return; stage.fps = 60; if (!stop) { seenAt = Date.now(); stop = onFrame(frame); } }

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
// What belongs to the hand and not to the game starts anew with each game.
function fresh() { sel = null; pick = "spark"; fx = []; shake = 0; paused = false; left = 0; cur = { x: 3, y: 4 }; at = { x: 3, y: 4, r: 0 }; field = { text: kept.name, at: kept.name.length }; }
function play(i) { begin(seed++, i); fresh(); opened = true; kept.game = null; go("game"); }
const KEYS = {
  Enter: use, Space: use, Escape: () => { if (sel) sel = null; else pick = null; },
  n: call, p: () => { paused = !paused && !g.over; }, f: () => { speed = 3 - speed; }, q: () => { keep(); quit(0); }, m: () => { keep(); paused = g.wave > 0; go("start"); },
  u: () => better(0), i: () => better(1), x: () => drop(sel),
  t: () => { const t = sel; if (t) t.aim = AIMS[(AIMS.indexOf(t.aim) + 1) % 3]; },
};
KINDS.forEach((kind, i) => { KEYS[i + 1] = () => choose(kind); });
const WAYS = { ArrowUp: [0, -1], ArrowDown: [0, 1], ArrowLeft: [-1, 0], ArrowRight: [1, 0] };
on("key", e => {
  if (view !== "game") return homeKey(e.key);
  if (g.over) return e.key === "Enter" ? enterName() : e.key === "Escape" ? leave(-1) : fieldKey(e.key);
  if (WAYS[e.key]) { const n = e.shift ? 4 : 1; sel = null; cur = { x: Math.max(0, Math.min(COLS - 1, cur.x + WAYS[e.key][0] * n)), y: Math.max(0, Math.min(ROWS - 1, cur.y + WAYS[e.key][1] * n)) }; }
  else if (KEYS[e.key]) KEYS[e.key]();
  if (view === "game") { keep(); wake(); }
});
const tileAt = e => { const x = Math.floor((e.x - mx) / s), y = Math.floor((e.y - my) / s); return x >= 0 && y >= 0 && x < COLS && y < ROWS ? { x, y } : null; };
on("pointermove", e => { hover(e); if (view !== "game" || g.over) return; const c = tileAt(e); if (c && !(c.x === cur.x && c.y === cur.y)) { cur = c; wake(); } });
on("click", e => { if (view !== "game" || g.over) return; const c = tileAt(e); if (c) { cur = c; use(); keep(); wake(); } });
load("panel.js");
load("field.js");
load("screens.js");
// e2d stops the frames after a minute without a hand, but timers go on. Who watches a wave is not to be stopped, so a timer then takes the place of the frames.
let seenAt = Date.now();
setInterval(() => { const gap = Date.now() - seenAt; if (stop && (gap > 600 || byTimer)) { byTimer = true; frame(0, gap / 1000); byTimer = true; } }, 33);
on("resize", layout);
layout();
