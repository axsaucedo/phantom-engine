// A snake for a pane beside agents that work: snake.js [--save FILE] [--alone] [--seed N]
// The body runs through its cells on curves: into each by the middle of one side and out by the middle of another. So it never jumps, whatever the speed.
stage.fps = 60; stage.background = "#0d0718";
const INK = "#f1eaff", DIM = "#a995d0", AMBER = "#ffb020", option = n => { const i = args.indexOf(n); return i < 0 ? null : args[i + 1]; };
const SAVE = option("--save") ?? (env("HOME") || ".") + "/Library/Caches/e2d-snake.json", PH = env("PH_BIN") || (env("HOME") || "") + "/.local/bin/ph";
const WAYS = { ArrowLeft: [-1, 0], ArrowRight: [1, 0], ArrowUp: [0, -1], ArrowDown: [0, 1] };
Object.assign(WAYS, { h: WAYS.ArrowLeft, l: WAYS.ArrowRight, k: WAYS.ArrowUp, j: WAYS.ArrowDown, a: WAYS.ArrowLeft, d: WAYS.ArrowRight, w: WAYS.ArrowUp, s: WAYS.ArrowDown });
let dice = Number(option("--seed")) || Date.now() % 1e9;
// Whole steps of 32 bits, since a product of two large numbers loses its last digits here and the dice would soon repeat. This is mulberry32, which goes through all of them before it comes back.
const chance = () => { dice = dice + 0x6d2b79f5 | 0; let n = Math.imul(dice ^ dice >>> 15, dice | 1); n = n + Math.imul(n ^ n >>> 7, n | 61) ^ n; return ((n ^ n >>> 14) >>> 0) / 4294967296; };
const clamp = (v, a, b) => Math.max(a, Math.min(b, v)), mix = (a, b, t) => a + (b - a) * t;

// ---- the game: cells, the head first. way is where the head leaves its cell, and part is how far it is through it.
let g, mode = "ready", best = 0, queue = [], part = 0, slip = [0, 0], bulges = [], count = 0, dying = 0;
const same = (a, b) => a[0] === b[0] && a[1] === b[1], came = () => [g.body[0][0] - g.body[1][0], g.body[0][1] - g.body[1][1]];
const speed = () => 6.5 + 6.5 * (1 - Math.exp(-g.score / 28));
function fresh() {
  const cols = clamp(Math.floor((stage.width - 40) / 52), 13, 34), rows = clamp(Math.floor((stage.height - 130) / 52), 11, 24), y = rows >> 1, x = Math.max(5, cols >> 2);
  g = { cols, rows, body: Array.from({ length: 5 }, (_, i) => [x - i, y]), way: [1, 0], score: 0, grow: 0, berry: null, spark: null, eaten: 0 };
  queue = []; part = 0; bulges = []; dying = 0; g.berry = free();
}
function free() {
  for (let i = 0; i < 500; i++) { const c = [Math.floor(chance() * g.cols), Math.floor(chance() * g.rows)]; if (!g.body.some(b => same(b, c)) && !(g.berry && same(g.berry, c)) && !(g.spark && same(g.spark, c)) && Math.hypot(c[0] - g.body[0][0], c[1] - g.body[0][1]) > 3) return c; }
  for (let y = 0; y < g.rows; y++) for (let x = 0; x < g.cols; x++) if (!g.body.some(b => same(b, [x, y])) && !(g.berry && same(g.berry, [x, y]))) return [x, y];
  return null;
}
// The last cell is left in the same moment, unless it grows.
const deadly = c => c[0] < 0 || c[1] < 0 || c[0] >= g.cols || c[1] >= g.rows || g.body.some((b, i) => same(b, c) && (g.grow > 0 || i < g.body.length - 1));
const next = (w = g.way) => [g.body[0][0] + w[0], g.body[0][1] + w[1]];
function turn(w) {
  const from = came(), across = w[0] * from[0] + w[1] * from[1] === 0;
  // Early in a cell a turn still counts for this one, so that the hand is not one cell ahead of the snake.
  if (across && part < 0.42 && same(g.way, from)) { const was = headAt(); g.way = w; const is = headAt(); slip = [slip[0] + was[0] - is[0], slip[1] + was[1] - is[1]]; }
  // Only what goes across the way before it is a turn. A held key repeats the way that the snake already goes, and would take the place of the next turn or turn the snake later by itself.
  else { const last = queue.at(-1) ?? g.way; if (queue.length < 2 && w[0] * last[0] + w[1] * last[1] === 0) queue.push(w); }
}
function step() {
  const to = next();
  if (deadly(to)) return die();
  g.body.unshift(to);
  if (g.grow > 0) g.grow--; else g.body.pop();
  part -= 1;
  if (g.spark && --g.spark[2] <= 0) g.spark = null;
  const ate = same(to, g.berry) ? 1 : g.spark && same(to, g.spark) ? 3 : 0;
  if (ate) {
    g.score += ate; g.grow += ate === 1 ? 2 : 1; bulges.push(0); feast(to, ate);
    if (ate === 1) { g.eaten++; g.berry = null; g.berry = free(); if (g.eaten % 6 === 0) { const s = free(); if (s) g.spark = [...s, 46]; } } else g.spark = null;
    if (g.score > best) best = g.score;
    if (!g.berry) return die(true);
  }
  while (queue.length) { const w = queue.shift(), from = came(); if (w[0] * from[0] + w[1] * from[1] === 0) { g.way = w; break; } }
}
function die(won) { mode = "over"; dying = 0; g.won = !!won; g.at = g.body.length; store(); }

// ---- kept at every moment, so that the pane can close and nothing is lost
let wrote = "", owed = false; // owed: the last save failed, so q tries it again
// Another snake may have kept a better best since. And who has only paused since leaves the file alone, since the other one may have kept a newer game in it. With read it only learns what the game is at the start, so that who plays nothing writes nothing.
function store(read) {
  let there = -1; try { const b = JSON.parse(readText(SAVE)).best; if (Number.isInteger(b) && b <= 1e6) { there = b; best = Math.max(best, b); } } catch {}
  const game = mode === "over" || !g.score && mode === "ready" ? null : { ...g, part: 0 }, now = JSON.stringify(game);
  if (read) wrote = now; else if (now !== wrote || best > there) try { writeText(SAVE, JSON.stringify({ best, game })); wrote = now; owed = false; } catch { owed = true; stage.foot = "This game cannot be kept in " + SAVE; }
}
function kept() {
  try {
    const d = JSON.parse(readText(SAVE)), o = d.game, whole = (n, a, b) => Number.isInteger(n) && n >= a && n <= b, cell = c => Array.isArray(c) && whole(c[0], 0, o.cols - 1) && whole(c[1], 0, o.rows - 1);
    if (whole(d.best, 0, 1e6)) best = d.best;
    const joined = o && Array.isArray(o.body) && o.body.length >= 3 && o.body.every((b, i) => cell(b) && (!i || Math.abs(b[0] - o.body[i - 1][0]) + Math.abs(b[1] - o.body[i - 1][1]) === 1));
    if (!joined || !whole(o.cols, 5, 60) || !whole(o.rows, 5, 60) || !cell(o.berry) || !whole(o.score, 0, 1e6) || !Object.values(WAYS).some(w => Array.isArray(o.way) && same(w, o.way))) return false;
    g = { cols: o.cols, rows: o.rows, body: o.body, way: o.way, score: o.score, grow: whole(o.grow, 0, 9) ? o.grow : 0, berry: o.berry, spark: cell(o.spark) ? o.spark : null, eaten: whole(o.eaten, 0, 1e6) ? o.eaten : 0 };
    if (same(g.way, [-came()[0], -came()[1]])) g.way = came();
    return true;
  } catch { return false; }
}

// ---- where things are, in cells: the middle of a cell is x + 0.5, y + 0.5
const middle = c => [c[0] + 0.5, c[1] + 0.5], edge = (a, b) => [(a[0] + b[0]) / 2 + 0.5, (a[1] + b[1]) / 2 + 0.5];
// The curve through cell i: from its side to the tail, by its middle, to its side to the head.
function curve(i) { const b = g.body, c = b[i], after = i ? b[i - 1] : next(), before = b[i + 1] ?? [2 * c[0] - after[0], 2 * c[1] - after[1]]; return [edge(before, c), middle(c), edge(c, after)]; }
const bow = ([a, b, c], t) => [0, 1].map(k => (1 - t) ** 2 * a[k] + 2 * t * (1 - t) * b[k] + t * t * c[k]);
const cut = ([a, b, c], t0, t1) => { const p = bow([a, b, c], t0), q = bow([a, b, c], t1); return [p, [0, 1].map(k => mix(mix(a[k], b[k], t0), mix(b[k], c[k], t0), t1)), q]; };
const headAt = () => bow(curve(0), clamp(part, 0, 1));
const heading = () => { const c = curve(0), a = bow(c, clamp(part - 0.03, 0, 1)), b = bow(c, clamp(part + 0.03, 0, 1)); return Math.atan2(b[1] - a[1], b[0] - a[0]) * 180 / Math.PI; };
// The body between two places on it, counted in cells from the head on, and how long all of it is.
const total = () => g.body.length - 1 + (g.grow ? part : 0);
function stretch(a, b) { let s = "", m = true; for (let i = Math.min(g.body.length - 1, Math.ceil(b - part)); i >= 0 && i >= a - part; i--) { const t0 = clamp(part + i - b, 0, 1), t1 = clamp(part + i - a, 0, i ? 1 : part); if (t1 > t0) { s += d(cut(curve(i), t0, t1), m); m = false; } } return s || "M0 0"; }

// ---- what is seen
const GROUND = `void mainImage(out vec4 o, in vec2 p) {
  vec2 q = vec2(p.x / iResolution.x * cols, (1.0 - p.y / iResolution.y) * rows);
  float d = length(fract(q) - 0.5), h = length(q - vec2(hx, hy)), f = length(q - vec2(fx, fy)), r = length(q - vec2(rx, ry));
  float lh = exp(-h * 0.36), lf = exp(-f * 0.5) * beat, w = age > 1.0 ? 0.0 : exp(-pow((r - age * 15.0) * 0.85, 2.0)) * (1.0 - age);
  vec3 head = vec3(0.66, 0.44, 1.0), berry = vec3(1.0, 0.37, 0.53), blue = vec3(0.0, 0.69, 1.0);
  float dot_ = smoothstep(0.085, 0.03, d);
  vec2 e = min(q, vec2(cols, rows) - q); float rim = exp(-min(e.x, e.y) * 1.6);
  vec3 c = vec3(0.043, 0.022, 0.082) + head * lh * 0.2 + berry * lf * 0.2 + head * rim * 0.05 + blue * w * 0.12;
  c += dot_ * (head * 0.13 + head * lh * 0.75 + berry * lf * 0.9 + blue * w * 1.3);
  c = mix(c, vec3(dot(c, vec3(0.33))) * vec3(0.9, 0.75, 1.15), dead * 0.75);
  o = vec4(c, 1.0);
}`;
const COLORS = [[255, 94, 135], [198, 92, 255], [150, 100, 255], [60, 140, 255], [0, 176, 255]], hue = t => { const x = clamp(t, 0, 0.999) * (COLORS.length - 1), i = Math.floor(x); return "#" + COLORS[i].map((v, k) => Math.round(mix(v, COLORS[i + 1][k], x - i)).toString(16).padStart(2, "0")).join(""); };
const PIECES = 48, TAIL = 5;
const field = stage.add(group({})), ground = field.add(shader({ code: GROUND, values: { cols: 1, rows: 1, hx: 0, hy: 0, fx: 0, fy: 0, rx: 0, ry: 0, age: 2, beat: 1, dead: 0 } })), frame = field.add(rect({ stroke: { type: "linear", x2: 1, y2: 1, stops: ["#00b0ff", "#ff5e87", "#a870ff"] }, strokeWidth: 3, radius: 18, glow: { size: 26, color: "#a870ff", strength: 0.5 } }));
const world = field.add(group({})), light = world.add(path({ d: "M0 0", stroke: "#a870ff", strokeWidth: 0.5, glow: { size: 0.75, color: "#b06cff", strength: 0.75 } })), shade = world.add(path({ d: "M0 0", stroke: "#06030d", alpha: 0.85 })), thin = Array.from({ length: TAIL * 3 }, () => world.add(path({ d: "M0 0", stroke: "#06030d", alpha: 0.85, visible: false }))), knots = world.add(group({})), pieces = Array.from({ length: PIECES }, () => world.add(path({ d: "M0 0", visible: false }))), shine = world.add(path({ d: "M0 0", stroke: "#ffffff", alpha: 0.2 }));
const berry = world.add(group({}, [circle({ r: 0.34, fill: "#ff5e87", glow: { size: 1, color: "#ff5e87" } }), circle({ x: -0.1, y: -0.12, r: 0.1, fill: "#ffffff", alpha: 0.75 })]));
const spark = world.add(group({ visible: false }, [arc({ r: 0.46, start: -90, end: 270, stroke: "#00b0ff", strokeWidth: 0.07 }), polygon({ points: [[0, -0.32], [0.1, -0.1], [0.32, 0], [0.1, 0.1], [0, 0.32], [-0.1, 0.1], [-0.32, 0], [-0.1, -0.1]], fill: "#e8f7ff" })]));
const eye = y => group({ x: 0.14, y }, [circle({ r: 0.15, fill: "#ffffff" }), circle({ r: 0.08, fill: "#12061f" })]);
const tongue = path({ d: "M0.4 0 H0.68 L0.8 -0.09 M0.68 0 L0.8 0.09", stroke: "#ff9db8", strokeWidth: 0.05, visible: false });
const head = world.add(group({}, [tongue, ellipse({ x: 0.06, rx: 0.52, ry: 0.44, fill: { type: "linear", x1: 0, x2: 1, stops: ["#ff5e87", "#ff86a5"] } }), eye(-0.21), eye(0.21)]));
const sky = field.add(group({}));
const big = text({ text: "0", fontSize: 52, fontWeight: 700, fill: INK }), top_ = text({ text: "", fontSize: 26, fill: DIM, align: "right" }), says = text({ text: "", fontSize: 40, fontWeight: 650, fill: INK, align: "center" }), more = text({ text: "", fontSize: 26, fill: DIM, align: "center" }), ring = arc({ r: 60, start: -90, end: -90, stroke: "#a870ff", strokeWidth: 6, visible: false });
const plate = group({ alpha: 0 }, [rect({ x: -340, y: -70, width: 680, height: 140, radius: 20, fill: "#0d0718", alpha: 0.82, stroke: "#46307a", strokeWidth: 2 }), says, more]), asks = group({ visible: false }, [circle({ r: 13, fill: AMBER }), line({ x1: 0, y1: -6, x2: 0, y2: 1, stroke: "#160c28", strokeWidth: 4 }), circle({ y: 7, r: 2, fill: "#160c28" }), text({ x: 26, y: -17, text: "", fontSize: 26, fontWeight: 600, fill: AMBER })]);
stage.add(big, top_, asks, plate, ring);

let words = "", k = 40, age = 2, spot = [0, 0], clock = 0.5;
function layout() {
  const W = stage.width, H = stage.height; k = Math.min((W - 40) / g.cols, (H - 108) / g.rows);
  const w = k * g.cols, h = k * g.rows; Object.assign(field, { x: (W - w) / 2, y: 84 + (H - 100 - h) / 2 });
  Object.assign(ground, { width: w, height: h }); Object.assign(frame, { x: -3, y: -3, width: w + 6, height: h + 6 }); Object.assign(ground.values, { cols: g.cols, rows: g.rows });
  world.scale = k; Object.assign(big, { x: field.x + 2, y: field.y - 72 }); Object.assign(top_, { x: field.x + w - 2, y: field.y - 48 });
  if (says.text) place(); draw();
}
// The card stands where it hides nothing, as near to the middle as it can: with its words on one line, then on two, then smaller. If the body leaves no such room, it lies on as little of it as it can, and never on the head or on what is to be eaten.
function place() {
  const gone = mode === "over" && !g.won, dear = [...(gone ? [] : [g.body[0], next()]), g.berry, g.spark].filter(Boolean), W = stage.width, one = textWidth(words, 26);
  const under = (list, x, y, w, h) => list.filter(c => Math.abs(c[0] + 0.5 - x) < w && Math.abs(c[1] + 0.5 - y) < h).length, steps = (size, half) => Array.from({ length: size }, (_, i) => size / 2 + (i % 2 ? 1 : -1) * Math.ceil(i / 2)).filter((v, i) => !i || v > half + 0.3 && v < size - half - 0.3);
  let at = null;
  for (const small of [1, 0.72]) for (const text of one > 400 ? [words, textLines(words, 26, one * 0.6).map(l => words.slice(l.from, l.to).trim()).join("\n")] : [words]) {
    if (at && !at.hides) break;
    const lines = text.split("\n"), width = Math.max(textWidth(says.text, 40, 650), ...lines.map(l => textWidth(l, 26))) + 100, height = 106 + 34 * lines.length, scale = Math.min(small, (W - 20) / width), w = width * scale / 2 / k, h = height * scale / 2 / k;
    // Beside and below the field there can be room too, when a game goes on in a pane of another form.
    const left = stage.height - field.y - g.rows * k, beside = [...(field.x > width * scale + 20 ? [[-field.x / 2 / k, g.rows / 2]] : []), ...(left > height * scale + 30 ? [[g.cols / 2, g.rows + left / 2 / k]] : [])];
    for (const [x, y] of [...steps(g.cols, w).flatMap(x => steps(g.rows, h).map(y => [x, y])), ...beside]) {
      const hides = under(dear, x, y, w + 0.8, h + 0.8) * 1000 + (gone ? 0 : under(g.body, x, y, w + 0.6, h + 0.6)), far = 3 * Math.abs(x - g.cols / 2) + Math.abs(y - g.rows / 2);
      if (!at || hides < at.hides || hides === at.hides && far < at.far) at = { hides, far, x, y, width, height, scale, text };
    }
  }
  more.text = at.text; says.y = 22 - at.height / 2; more.y = 84 - at.height / 2;
  Object.assign(plate.children[0], { x: -at.width / 2, y: -at.height / 2, width: at.width, height: at.height }); Object.assign(plate, { x: field.x + at.x * k, y: field.y + at.y * k, scale: at.scale });
}
const d = (c, move) => (move ? "M" + c[0].map(v => v.toFixed(3)) : "") + "Q" + c[1].map(v => v.toFixed(3)) + " " + c[2].map(v => v.toFixed(3));
// The body from the head on: the first cell up to the head, the last one from where the tail is.
function pieceOf(i, last = i === g.body.length - 1) { const c = curve(i), t1 = i ? 1 : clamp(part, 0.001, 1), t0 = last && !g.grow ? clamp(part, 0, 0.999) : 0; return t1 > t0 ? cut(c, t0, t1) : null; }
function draw() {
  const n = mode === "over" && !g.won ? Math.max(0, Math.ceil(g.at - dying * Math.max(26, g.at / 1.3))) : g.body.length, lines = [];
  for (let i = g.body.length - 1; i >= 0; i--) lines[i] = pieceOf(i);
  const some = (a, b, end) => { let s = "", m = true; for (let i = b - 1; i >= a; i--) { const line = end && i === b - 1 ? pieceOf(i, true) : lines[i]; if (line && i < n) { s += d(line, m); m = false; } } return s || "M0 0"; };
  // Light and shine end where the body begins to get thinner. They move with it, so they end inside a cell and not at its side.
  const thick = some(0, Math.max(2, g.body.length - 3), true);
  Object.assign(light, { d: thick, visible: n > 3 }); Object.assign(shade, { d: stretch(0, Math.min(Math.max(0.05, total() - 3.6), n - 1 + part)), strokeWidth: 0.86, visible: n > 0, y: 0.09 }); Object.assign(shine, { d: thick, strokeWidth: 0.1, x: -0.13, y: -0.15, visible: n > 0 });
  // The last cells are drawn in thirds, each a little thinner, and all before them in as many pieces as there are colours to see.
  const long = g.body.length - TAIL, per = Math.max(1, Math.ceil(long / (PIECES - TAIL * 3)));
  pieces.forEach((p, j) => {
    const t = j - (PIECES - TAIL * 3); p.visible = false; if (t >= 0) thin[t].visible = false;
    if (t < 0) { const a = j * per, b = Math.min(long, a + per); if (a < Math.min(n, long)) Object.assign(p, { visible: true, d: some(a, b), stroke: hue((a + part - 0.5) / Math.max(12, g.body.length)), strokeWidth: 0.76 }); return; }
    const i = long + Math.floor(t / 3), end = 1 - (t % 3) / 3, u0 = end - 1 / 3, from = i === g.body.length - 1 && !g.grow ? part : 0;
    // The cell of the head belongs to the last ones too while the snake is short, and nothing of it is in front of the head.
    const u1 = i ? end : Math.min(end, part); if (i < 0 || i >= n || u1 <= Math.max(u0, from)) return;
    const left = g.body.length - i - 1 + (u0 + u1) / 2 - (g.grow ? 0 : part);
    const wide = clamp(0.2 + left * 0.22, 0.2, 1), line = d(cut(curve(i), Math.max(u0, from), u1), true);
    Object.assign(p, { visible: true, d: line, stroke: hue((i + part - u1) / Math.max(12, g.body.length)), strokeWidth: 0.76 * wide });
    // Its shadow gets thinner with it. Where the body is as thick as it gets, there is the one of the body.
    if (wide < 1) Object.assign(thin[t], { visible: true, d: line, strokeWidth: 0.86 * wide, y: 0.09 * wide });
  });
  // What was eaten runs through it as a knot: the body swells there, by strokes that get shorter and wider. It is flat in a turn, where it would look like a break, and gone before the body gets thinner.
  while (knots.children.length < bulges.length) knots.add(group({}, Array.from({ length: 6 }, () => path({ d: "M0 0" })))); while (knots.children.length > bulges.length) knots.children.at(-1).remove();
  bulges.forEach((b, j) => {
    const node = knots.children[j], i = Math.floor(b + 1 - part), bent = c => { const p = g.body[c - 1] ?? next(), q = g.body[c + 1]; return q && g.body[c] && p[0] !== q[0] && p[1] !== q[1] ? 1 : 0; };
    let swell = clamp(b / 0.8, 0, 1) * clamp((total() - 4.4 - b) / 3, 0, 1);
    for (let c = Math.max(0, i - 2); c <= i + 2; c++) if (bent(c)) swell *= clamp((Math.abs(b - (part + c - 0.5)) - 0.9) / 0.8, 0, 1);
    node.visible = swell > 0.02 && n > b + 1;
    if (node.visible) node.children.forEach((p, l) => Object.assign(p, { d: stretch(Math.max(0, b - 0.75 * Math.cos((l + 1) / 7 * Math.PI / 2)), b + 0.75 * Math.cos((l + 1) / 7 * Math.PI / 2)), strokeWidth: 0.76 + 0.24 * swell * (l + 1) / 6, stroke: hue(b / Math.max(12, g.body.length)) }));
  });
  const at = headAt(), turned = heading(), food = g.berry ? middle(g.berry) : at, look = Math.atan2(food[1] - at[1], food[0] - at[0]) - turned * Math.PI / 180, near = Math.hypot(food[0] - at[0], food[1] - at[1]);
  Object.assign(head, { x: at[0] + slip[0], y: at[1] + slip[1], rotation: turned, visible: n > 0, scale: near < 1.6 && mode === "play" ? 1.12 : 1 });
  const shut = mode === "over" || mode === "play" && clock % 4.3 < 0.12; for (const e of head.children.slice(2)) { e.scale = [1, shut ? 0.15 : 1]; Object.assign(e.children[1], { x: Math.cos(look) * 0.065, y: Math.sin(look) * 0.065 }); }
  tongue.visible = mode === "play" && clock % 2.7 < 0.22;
  const beat = 1 + 0.14 * Math.sin(clock * 5); Object.assign(berry, { x: food[0], y: food[1], scale: beat, visible: !!g.berry });
  spark.visible = !!g.spark; if (g.spark) { Object.assign(spark, { x: g.spark[0] + 0.5, y: g.spark[1] + 0.5 }); spark.children[0].end = -90 + 360 * clamp((g.spark[2] - part) / 46, 0.01, 1); spark.children[1].rotation = clock * 90; }
  ground.values = { ...ground.values, hx: at[0], hy: at[1], fx: food[0], fy: food[1], rx: spot[0], ry: spot[1], age, beat, dead: mode === "over" ? clamp(dying, 0, 1) : 0 };
  big.text = String(g.score); top_.text = best ? "best " + best : "";
}
function feast(c, worth) {
  const [x, y] = middle(c); spot = [x, y]; age = 0;
  sky.add(particles({ x: x * k, y: y * k, burst: worth > 1 ? 60 : 34, life: [250, 750], speed: [60, 420], spread: 360, size: [3, 8], sizeEnd: 0, color: worth > 1 ? "#e8f7ff" : "#ffb0c4", colorEnd: worth > 1 ? "#00b0ff" : "#ff5e87" }));
  const up = sky.add(text({ x: x * k, y: y * k - 30, text: "+" + worth, fontSize: 34, fontWeight: 700, fill: worth > 1 ? "#8fdcff" : "#ffc2d1", align: "center" })); up.to({ y: up.y - 60, alpha: 0 }, 700).then(() => up.remove());
  big.scale = 1.25; big.to({ scale: 1 }, 300);
}

// ---- time runs only while somebody plays, so a pause costs nothing
let end = null, burned = 0;
const run_ = on => { if (on && !end) end = onFrame(tick); else if (!on && end) { end(); end = null; } };
function tick(t, dt) {
  dt = Math.min(dt, 0.05); clock += dt; age += dt * 1.5; slip = slip.map(v => v * Math.exp(-dt * 26));
  if (mode === "count") { count -= dt; ring.end = -90 + 360 * clamp(1 - count / 0.9, 0.01, 1); if (count <= 0) { mode = "play"; ring.visible = false; } }
  else if (mode === "play") {
    // Right before a wall or its own body time is slow for a moment: long enough to turn, and not long enough to rest.
    const slow = part > 0.2 && part < 0.42 && !queue.length && deadly(next()) ? 0.3 : 1; const way = dt * speed() * slow; part += way;
    bulges = bulges.map(b => b + way * 1.4).filter(b => b < total() - 4.4);
    if (part >= 1) step();
  } else if (mode === "over") {
    const was = Math.ceil(g.at - dying * Math.max(26, g.at / 1.3)); dying += dt; const now = Math.max(0, Math.ceil(g.at - dying * Math.max(26, g.at / 1.3)));
    if (!g.won) for (let i = Math.max(0, now); i < was && burned < 90; i += 2, burned++) { const p = middle(g.body[i] ?? g.body[0]); sky.add(particles({ x: p[0] * k, y: p[1] * k, burst: 9, life: [300, 900], speed: [20, 220], spread: 360, size: [3, 7], sizeEnd: 0, color: hue(i / Math.max(12, g.at)), colorEnd: "#2a1650" })); }
    if (dying > 2.4) { show(g.won ? "The field is full. You have won" : g.score && g.score >= best ? "The best so far: " + g.score : "Score " + g.score, "Space plays again"); run_(false); }
  }
  draw();
}
// The card goes at once when a game begins, and keeps its words until it is gone.
function show(a, b) { if (a) { says.text = a; words = b; place(); } plate.to({ alpha: a ? 1 : 0 }, a ? 200 : 60); }
function pause() { if (mode !== "play" && mode !== "count") return; mode = "pause"; ring.visible = false; store(); show("Paused", "Space goes on. The game is kept, also when you quit"); run_(false); draw(); }
function begin() { show("", ""); if (mode === "pause") { mode = "count"; count = 0.9; const h = headAt(); Object.assign(ring, { x: field.x + h[0] * k, y: field.y + h[1] * k, visible: true }); } else mode = "play"; run_(true); }
function again() { fresh(); burned = 0; for (const c of [...sky.children]) c.remove(); mode = "ready"; layout(); begin(); }
on("key", e => {
  const key = e.key.length === 1 ? e.key.toLowerCase() : e.key, way = WAYS[key];
  if (key === "q") { pause(); if (owed) store(); return quit(0); }
  if (key === "g" && asks.visible) return goTo();
  if (way) { if (mode === "ready") { if (same(way, [-1, 0])) { const [x, y] = g.body[0]; g.body = g.body.map((_, i) => [x - 1 + i, y]); g.way = way; } begin(); turn(way); } else if (mode === "pause") { begin(); turn(way); } else if (mode === "play" || mode === "count") turn(way); }
  else if (key === "Space" || key === "p" || key === "Enter") { if (mode === "play" || mode === "count") pause(); else if (mode === "over") { if (dying > 0.6) again(); } else begin(); }
});

// ---- who waits for you meanwhile. Asked of ph every three seconds, and nothing is changed there but the pane in front, with g.
let waits = null;
const goTo = () => { pause(); run({ limit: 5000 }, PH, "focus", waits).catch(() => {}); };
async function ask() { try { const all = JSON.parse(await run({ limit: 5000 }, PH, "ls", "--json")).filter(p => p && p.state === "blocked" && p.pane !== env("PH_PANE")); waits = all[0]?.pane ?? null; asks.visible = !!waits; if (waits) { asks.children[3].text = String(all[0].tab_name || waits).slice(0, 18) + (all.length > 1 ? " and " + (all.length - 1) + " more wait" : " waits") + "   g"; Object.assign(asks, { x: big.x + 150, y: big.y + 34 }); } } catch { asks.visible = false; } }
if (env("PH_PANE") && !args.includes("--alone")) { ask(); setInterval(ask, 3000); }

stage.foot = "arrows, hjkl or wasd   space pause   q ends, the game is kept";
on("resize", () => { if (mode === "ready") fresh(); layout(); if (asks.visible) Object.assign(asks, { x: big.x + 150, y: big.y + 34 }); });
if (kept()) { mode = "pause"; layout(); show("Your game is still here", "Space goes on"); } else { fresh(); layout(); show("Snake", "An arrow begins"); }
store(true); setInterval(() => { if (mode === "play") store(); }, 1000);
