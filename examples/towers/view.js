// The map as nodes that rest, and all that moves on one canvas over it.
const INK = "#f1eaff", DIM = "#a99bc9", BOX = "#180e2c", EDGE = "#3a2562";
const SHAPES = {
  spark: [[0.42, 0], [0.02, 0.16], [-0.22, 0.24], [-0.1, 0], [-0.22, -0.24], [0.02, -0.16]],
  nova: [0, 1, 2, 3, 4, 5, 6, 7].map(i => [0.29 * Math.cos((i + 0.5) * Math.PI / 4), 0.29 * Math.sin((i + 0.5) * Math.PI / 4)]),
  frost: Array.from({ length: 12 }, (_, i) => [(i % 2 ? 0.14 : 0.33) * Math.cos(i * Math.PI / 6), (i % 2 ? 0.14 : 0.33) * Math.sin(i * Math.PI / 6)]),
  lance: [[0.48, 0], [0, 0.12], [-0.3, 0.07], [-0.3, -0.07], [0, -0.12]],
  quick: [[1.25, 0], [-0.8, 0.85], [-0.4, 0], [-0.8, -0.85]],
  mite: [[1.1, 0], [0, 1], [-1.1, 0], [0, -1]],
  shell: [0, 1, 2, 3, 4, 5].map(i => [Math.cos(i * Math.PI / 3), Math.sin(i * Math.PI / 3)]),
  boss: Array.from({ length: 16 }, (_, i) => [(i % 2 ? 0.78 : 1.05) * Math.cos(i * Math.PI / 8), (i % 2 ? 0.78 : 1.05) * Math.sin(i * Math.PI / 8)]),
};
const land0 = stage.add(group({ id: "land" }));
// The circle of the reach is a node, since only a group can cut off what is outside the map.
const reachIn = stage.add(group({ clip: true }));
const reach = reachIn.add(circle({ r: 1, visible: false, strokeWidth: 2 }));
const ctx = canvas();
let mx = 0, my = 0, s = 60, k = 1;
const X = x => mx + (x + 0.5) * s, Y = y => my + (y + 0.5) * s;

function drawLand() {
  reachIn.set({ x: mx, y: my, width: COLS * s, height: ROWS * s });
  for (const c of [...land0.children]) c.remove();
  land0.add(rect({ id: "map", x: mx, y: my, width: COLS * s, height: ROWS * s, radius: 14 * k, fill: "#120a22", stroke: EDGE, strokeWidth: 2 }));
  let dots = "";
  for (let y = 0; y < ROWS; y++) for (let x = 0; x < COLS; x++) if (!taken.has(x + "," + y)) dots += `M${X(x)} ${Y(y)}h0.1`;
  land0.add(path({ d: dots, stroke: "#4b3380", strokeWidth: 4 * k }));
  // The road comes in from outside, so all that is beyond the edge is cut off.
  const cut = land0.add(group({ x: mx, y: my, width: COLS * s, height: ROWS * s, clip: true })).add(group({ x: -mx, y: -my }));
  for (const [w, c, glow] of [[0.86, "#5b2f8f", 14], [0.8, "#1f1138", 0]]) {
    const bed = L.roads.map(bends => bends.map(([x, y], i) => (i ? "L" : "M") + X(x) + " " + Y(y)).join("")).join("");
    cut.add(path({ d: bed, stroke: c, strokeWidth: w * s, fill: "none", ...(glow ? { glow: glow * k } : {}) }));
  }
  let marks = "";
  for (const r of ROADS) for (let d = 1.5; d < r.long - 1.5; d += 2) {
    const p = along(d, r), a = 0.09 * s, x = X(p.x), y = Y(p.y);
    marks += `M${x - a * p.dx - a * p.dy} ${y - a * p.dy + a * p.dx}L${x + a * p.dx} ${y + a * p.dy}L${x - a * p.dx + a * p.dy} ${y - a * p.dy - a * p.dx}`;
  }
  land0.add(path({ d: marks, stroke: "#6d45ad", strokeWidth: 2.5 * k, fill: "none" }));
}

function shape(points, x, y, r, turn, fill, edge) {
  const c = Math.cos(turn), n = Math.sin(turn);
  ctx.beginPath();
  points.forEach(([a, b], i) => { const px = x + (a * c - b * n) * r, py = y + (a * n + b * c) * r; i ? ctx.lineTo(px, py) : ctx.moveTo(px, py); });
  ctx.closePath();
  if (fill) { ctx.fillStyle = fill; ctx.fill(); }
  if (edge) { ctx.strokeStyle = edge; ctx.stroke(); }
}
function disc(x, y, r, fill, edge) {
  ctx.beginPath(); ctx.arc(x, y, r, 0, 7);
  if (fill) { ctx.fillStyle = fill; ctx.fill(); }
  if (edge) { ctx.strokeStyle = edge; ctx.stroke(); }
}

// Sparks have a chance of their own, so that what is only to be seen never changes the game.
const glitter = chance(7);
let fx = [], shake = 0;
function show(n) {
  if (n.what === "burst") {
    const f = FOES[n.kind], many = n.kind === "boss" ? 40 : n.kind === "mite" ? 5 : 11;
    for (let i = 0; i < many; i++) { const a = glitter() * 6.3, v = 1 + glitter() * 3.5; fx.push({ what: "spark", x: n.x, y: n.y, vx: Math.cos(a) * v, vy: Math.sin(a) * v, color: f.color, t: 0, life: 0.35 + glitter() * 0.35 }); }
    fx.push({ what: "ring", x: n.x, y: n.y, r: f.r * 2.6, color: f.color, t: 0, life: 0.3 });
    if (n.kind === "boss") fx.push({ what: "word", x: n.x, y: n.y, says: "+" + f.coins, t: 0, life: 1.2 });
  } else if (n.what === "core") { shake = 1; fx.push({ what: "ring", x: CORE[0], y: CORE[1], r: 2.2, color: "#ff5e87", t: 0, life: 0.5 }); }
  else if (n.what === "sold") fx.push({ what: "word", ...n, says: "+" + n.coins, t: 0, life: 1 });
  else if (n.what === "placed") fx.push({ ...n, what: "ring", r: 1.1, t: 0, life: 0.35 });
  else if (n.what === "ring") fx.push({ ...n, t: 0, life: 0.35 });
  else if (n.what === "ray") fx.push({ ...n, t: 0, life: 0.28 });
  else if (n.what === "bounce") fx.push({ ...n, t: 0, life: 0.16 });
}
function moveFx(dt) {
  shake = Math.max(0, shake - dt * 2.5);
  for (const f of fx) { f.t += dt / f.life; if (f.what === "spark") { f.x += f.vx * dt; f.y += f.vy * dt; f.vx *= 1 - 3 * dt; f.vy *= 1 - 3 * dt; } }
  fx = fx.filter(f => f.t < 1);
}

function drawTower(t) {
  const x = X(t.x), y = Y(t.y), c = TOWERS[t.kind].color, a = t.turn * Math.PI / 180, back = t.kick * 0.09 * s;
  ctx.lineWidth = 2 * k;
  disc(x, y, 0.42 * s, "#1c1038", c + "99");
  if (t.kick > 0) disc(x, y, 0.42 * s, c + "33");
  shape(SHAPES[t.kind], x - Math.cos(a) * back, y - Math.sin(a) * back, s * 0.86, a, c);
  // One dot below for each improvement.
  t.has.forEach((_, i) => disc(x + (i - (t.has.length - 1) / 2) * 0.2 * s, y + 0.42 * s, 0.065 * s, INK));
}
function drawFoe(e) {
  const f = FOES[e.kind], x = X(e.x), y = Y(e.y), r = f.r * s, a = Math.atan2(e.dy, e.dx);
  disc(x, y, r * 1.55, f.color + "26");
  if (e.cold > 0) { ctx.lineWidth = 3 * k; disc(x, y, r * 1.4, null, TOWERS.frost.color); }
  ctx.lineWidth = 3 * k;
  const paint = e.flash > 0.4 ? "#ffffff" : f.color;
  if (e.kind === "plain") disc(x, y, r, paint);
  else if (e.kind === "shell") { shape(SHAPES.shell, x, y, r, a, "#3a1450", paint); shape(SHAPES.shell, x, y, r * 0.5, a, paint); }
  else shape(SHAPES[e.kind], x, y, r, e.kind === "boss" ? g.t : a, paint);
  if (e.kind === "boss") disc(x, y, r * 0.45, "#2a0a2c");
  // Mites come so thick that their bars would hide them.
  if (e.hp < e.max && e.kind !== "mite") {
    const w = Math.max(r * 2, 0.4 * s), h = 4 * k, top = y - r - 10 * k;
    ctx.fillStyle = "#0d0718"; ctx.fillRect(x - w / 2 - 1, top - 1, w + 2, h + 2);
    ctx.fillStyle = INK; ctx.fillRect(x - w / 2, top, w * Math.max(0, e.hp / e.max), h);
  }
}
function drawFx(f) {
  const left = 1 - f.t, x = X(f.x), y = Y(f.y);
  ctx.globalAlpha = left;
  if (f.what === "spark") disc(x, y, 0.07 * s * left + 1, f.color);
  else if (f.what === "ring") { ctx.lineWidth = 4 * k * left + 1; disc(x, y, f.r * s * (1 - left ** 3), null, f.color); }
  else if (f.what === "ray") { for (const [w, c] of [[14, f.color + "55"], [5, f.color], [2, "#ffffff"]]) { ctx.lineWidth = w * k * left; ctx.strokeStyle = c; ctx.beginPath(); ctx.moveTo(x, y); ctx.lineTo(X(f.x2), Y(f.y2)); ctx.stroke(); } }
  else if (f.what === "bounce") { ctx.lineWidth = 2 * k; ctx.strokeStyle = INK; ctx.beginPath(); ctx.arc(x, y, 0.4 * s, -2.4 + f.t, -1.2 + f.t); ctx.stroke(); }
  else if (f.what === "word") { ctx.fillStyle = INK; ctx.font = `700 ${24 * k}px sans-serif`; ctx.textAlign = "center"; const half = textWidth(f.says, 24 * k, 700) / 2 + 8 * k; ctx.fillText(f.says, Math.max(mx + half, Math.min(mx + COLS * s - half, x)), y - 20 * k - 40 * k * (1 - left ** 3)); }
  ctx.globalAlpha = 1;
}
function drawCore() {
  const n = shake * 0.16 * s, x = X(CORE[0]) + Math.sin(shake * 40) * n, y = Y(CORE[1]) + Math.cos(shake * 31) * n, c = shake > 0.3 ? "#ff5e87" : "#00b0ff";
  disc(x, y, 1.15 * s, c + "14"); disc(x, y, 0.85 * s, c + "26");
  ctx.lineWidth = 3 * k; disc(x, y, 0.85 * s, null, c);
  // The ring round the core is what is left of the lives.
  ctx.lineWidth = 8 * k; ctx.strokeStyle = "#a870ff"; ctx.beginPath(); ctx.arc(x, y, 1.05 * s, -Math.PI / 2, -Math.PI / 2 + 2 * Math.PI * g.lives / 20 - 0.001); if (g.lives) ctx.stroke();
  shape(SHAPES.shell, x, y, 0.45 * s, Math.PI / 6, c); shape(SHAPES.shell, x, y, 0.2 * s, Math.PI / 6, "#ffffff");
}
function draw(cursor) {
  ctx.clearRect(0, 0, stage.width, stage.height);
  drawCore();
  if (cursor) cursor();
  for (const t of g.towers) drawTower(t);
  for (const e of g.foes) drawFoe(e);
  for (const p of g.shots) {
    const c = TOWERS[p.from].color, big = p.area ? 0.11 : 0.06, x = X(p.x), y = Y(p.y);
    disc(x, y, big * 2 * s, c + "44"); disc(x, y, big * s, "#ffffff");
    if (p.dx !== undefined) { ctx.lineWidth = 3 * k; ctx.strokeStyle = c; ctx.beginPath(); ctx.moveTo(x, y); ctx.lineTo(x - p.dx * 0.3 * s, y - p.dy * 0.3 * s); ctx.stroke(); }
  }
  for (const f of fx) drawFx(f);
}
