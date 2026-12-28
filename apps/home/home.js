// home: the agents of ph as something alive. The orb is one of them, the map is all of them.
load("../../lib/widgets.js");
load("orb.glsl.js");

const INK = "#f1eaff", DIM = "#a99bc9", MS = 200;
const flag = args.indexOf("--data"), FILE = flag < 0 ? env("HOME_DATA") : args[flag + 1];
// 20 pictures a second cost the terminal little. HOME_FPS=60 is smoother.
if (env("HOME_FPS")) stage.fps = Number(env("HOME_FPS")) || 0;
const PH = env("PH_BIN") || "ph", WHO = env("HOME_AGENT") || "home";
const SAYS = { __proto__: null, working: "Works", blocked: "Waits for you", done: "Is done", error: "Failed", idle: "Is ready", unknown: "Has not said a word yet" };
const ASKS = { __proto__: null, permission: "Asks for your permission", question: "Asks you", auth: "Asks you to sign in" };
stage.background = { type: "radial", cx: 0.5, cy: 0.42, r: 0.75, stops: [[0, "#180c2c"], [1, "#0d0718"]] };

// ---- time and motion

// The Mac sleeps, which only Date knows of, and a test has a clock of its own, which only performance follows.
const started = Date.now() - performance.now(), now = () => Math.max(Date.now(), started + performance.now());
const gliders = new Map();
let endFrames = null;
// Numbers of an object go to others in 200 ms, fast and then settling. A later call takes over from where they are.
function glide(o, to, then) {
  gliders.set(o, { from: Object.fromEntries(Object.keys(to).map(k => [k, o[k]])), to, then, at: performance.now() });
  endFrames ??= onFrame(() => {
    for (const [o, g] of [...gliders]) {
      const p = Math.min(1, (performance.now() - g.at) / MS), e = 1 - (1 - p) ** 3;
      for (const k in g.to) o[k] = p === 1 ? g.to[k] : g.from[k] + (g.to[k] - g.from[k]) * e;
      if (p === 1 && gliders.get(o) === g) { gliders.delete(o); g.then?.(); }
    }
    draw();
    if (!gliders.size) { endFrames?.(); endFrames = null; }
  });
}
const goal = o => ({ ...o, ...gliders.get(o)?.to });

// ---- the agents

const agents = new Map();   // pane -> what is known of it; it keeps its card, its place and its time
let list = [], queue = [], me = null, lastRaw = null, heardAt = 0;
const clean = (s, lines) => String(s ?? "").slice(0, 20000).replace(/\x1b\[[0-9;?]*[ -/]*[@-~]|\x1b\][^\x07\x1b]*(\x07|\x1b\\)/g, "").replace(lines ? /[\x00-\x09\x0b-\x1f\x7f-\x9f]/g : /[\x00-\x1f\x7f-\x9f]+/g, " ").trim();

function take(raw) {
  if (raw === lastRaw) return trouble("");
  let all;
  try { all = JSON.parse(raw); } catch { /* caught half way through writing */ }
  if (!Array.isArray(all)) return trouble("The list of agents cannot be read");
  const first = lastRaw === null, seen = new Set();
  lastRaw = raw; heardAt = now(); trouble("");
  const real = all.filter(p => p && typeof p.pane === "string" && p.pane && typeof p.state === "string" && p.state !== "none" && !seen.has(p.pane) && seen.add(p.pane));
  // A name that ph gave (p7) says nothing, the one of its tab does.
  const own = p => /^p?\d+$/.test(p.pane) ? "" : clean(p.pane);
  list = real.map((p, order) => {
    const a = agents.get(p.pane) ?? { id: p.pane, x: 0, y: 0, a: 0, fresh: true };
    const state = SAYS[p.state] ? p.state : "unknown", tab = clean(p.tab_name);
    if (a.state !== state) Object.assign(a, { since: now(), early: first });
    if (p.pane === me?.id && (a.state !== state || a.message !== clean(p.message, true))) ripple = 0;
    Object.assign(a, { state, order, gone: false, tab: Number(p.tab) || 0, message: clean(p.message, true), kind: p.kind, folder: clean(p.folder), up: typeof p.parent === "string" ? p.parent : "",
      name: (own(p) || tab || clean(p.pane) || "no name").replace(/\s+/g, " ") });
    agents.set(a.id, a);
    return a;
  });
  // Two of one name say which pane they are.
  const names = { __proto__: null };
  for (const a of list) names[a.name] = (names[a.name] ?? 0) + 1;
  for (const a of list) if (names[a.name] > 1 && a.name !== a.id) a.name += " " + clean(a.id);
  for (const a of agents.values()) if (!seen.has(a.id) && !a.gone) { a.gone = true; glide(a, { a: 0 }, () => { if (a.gone) { agents.delete(a.id); a.node?.remove(); } }); }
  for (const a of list) {
    // Who opened it may be gone, or be a shell, or by a mistake one that it opened itself.
    a.parent = agents.get(a.up);
    if (!a.parent || a.parent.gone) a.parent = null;
    for (let up = a.parent, n = 0; up; up = up.parent, n++) if (up === a || n > list.length) { a.parent = null; break; }
  }
  queue = list.filter(a => a.state === "blocked").sort((a, b) => a.since - b.since || a.order - b.order);
  me = list.find(a => a.id === WHO) ?? list.find(a => a.name === WHO) ?? list.reduce((m, a) => !m || a.tab < m.tab ? a : m, null);
  if (chosen && !seen.has(chosen)) chosen = null;
  arrange(); draw();
}
const what = a => a.message || (a.state === "blocked" && ASKS[a.kind]) || SAYS[a.state];
const age = a => { const m = Math.floor((now() - a.since) / 60000); return a.early && !m ? "" : (a.early ? "over " : "") + (m < 1 ? "just now" : m < 60 ? m + " min" : m < 1440 ? Math.floor(m / 60) + " h" : Math.floor(m / 1440) + " d"); };
// How long before home was started it has been so, nobody can say.
const sinceWhen = a => a.early ? " since before " + clockOf(a.since) + (age(a) && ", " + age(a)) : ", since " + clockOf(a.since) + ", " + age(a);
const clockOf = ms => new Date(ms).toTimeString().slice(0, 5);

// ---- where everything stands

const KINDS = [{ w: 340, h: 122, lines: 2, gap: 20, gut: 38, drop: 32 }, { w: 300, h: 88, lines: 1, gap: 18, gut: 36, drop: 30 }, { w: 208, h: 44, lines: 0, gap: 11, gut: 28, drop: 22 },
  { w: 132, h: 28, lines: 0, gap: 5, gut: 14, drop: 9, size: 21 }];   // only a name, for many in a small pane
const MOST = 1.5, PAD = 36;
let heldId = null, W = 0, H = 0, foot = 60, wide = true, tiny = false, room = {}, side = {}, O = {};
let view = false, chosen = null, free = false, plan = null, eye = { x: 0, y: 0, z: 1 };
const cam = { ...eye }, veil = { m: 0 }, mark = { x: 0, y: 0, a: 0 };

// The one that waits longest first, with those that opened it, and else as ph has them.
function families() {
  const kids = new Map([[null, []]]), rank = new Map(list.map(a => [a, a.state === "blocked" ? a.since : Infinity]));
  for (const a of list) kids.set(a, []);
  for (const a of list) { kids.get(a.parent).push(a); for (let up = a.parent; up; up = up.parent) rank.set(up, Math.min(rank.get(up), rank.get(a))); }
  for (const k of kids.values()) k.sort((a, b) => (rank.get(a) === rank.get(b) ? 0 : rank.get(a) - rank.get(b)) || a.order - b.order);
  // Those with a family stand before the single ones, which fill what is left free.
  kids.get(null).sort((a, b) => (rank.get(a) < Infinity || rank.get(b) < Infinity) ? 0 : !!kids.get(b).length - !!kids.get(a).length);
  return kids;
}
// What an agent opened hangs below it: those that opened nothing in columns, and the others with their own in rows. A line goes down the
// gutter at the left, along the free strip over a row, and down the gutter of a column, so none ever crosses a card. `bus` is that strip.
function place(kids, { kind, all, first, deeper }) {
  const K = KINDS[kind], { gap: GAP, gut: GUT, drop: DROP } = K;
  const pack = (blocks, n, pitch) => {
    const tall = Array(n).fill(0), at = []; let w = 0;
    for (const b of blocks) {
      const span = Math.min(n, Math.ceil((b.w + GUT * 0.6) / pitch)); let i = 0, low = Infinity;
      for (let c = 0; c + span <= n; c++) { const y = Math.max(...tall.slice(c, c + span)); if (y < low) { low = y; i = c; } }
      for (const [a, x, y, bus] of b.at) at.push([a, x + i * pitch, y + low, bus]);
      tall.fill(low + b.h + GAP, i, i + span); w = Math.max(w, i * pitch + b.w);
    }
    return { w, h: Math.max(0, Math.max(...tall) - GAP), at };
  };
  const block = (a, depth) => {
    const own = kids.get(a), cols = depth ? deeper : first, out = { w: K.w, h: K.h, at: [[a, 0, 0]] };
    const row = p => {
      for (const [k, x, y, bus] of p.at) out.at.push([k, x + GUT, y + out.h + DROP, bus ?? out.h + DROP / 2]);
      out.w = Math.max(out.w, p.w + GUT); out.h += DROP + p.h;
    };
    const leaves = own.filter(k => !kids.get(k).length), rest = own.filter(k => kids.get(k).length).map(k => block(k, depth + 1));
    const flat = () => leaves.length && row(pack(leaves.map(k => block(k)), Math.min(leaves.length, cols), K.w + GUT));
    const early = leaves[0] && own[0] === leaves[0];
    if (early) flat();
    while (rest.length) {
      const p = { w: -GUT, h: 0, at: [] };
      do { const b = rest.shift(); for (const [k, x, y, bus] of b.at) p.at.push([k, x + p.w + GUT, y, bus]); p.w += GUT + b.w; p.h = Math.max(p.h, b.h); } while (rest.length && p.w + GUT + rest[0].w <= cols * (K.w + GUT));
      row(p);
    }
    if (!early) flat();
    return out;
  };
  return pack(kids.get(null).map(a => { const b = block(a, 0); if (b.at.length > 1) b.h += GAP; return b; }), all * 3, (K.w + GUT) / 3);
}
const legible = ({ kind, z }) => z * (KINDS[kind].size ?? (KINDS[kind].lines ? 21 : 26)) >= (KINDS[kind].size ? 18 : 17.6);
const zoomFor = p => Math.min((room.w - 2 * PAD) / p.w, (room.h - 2 * PAD) / p.h);
// The largest cards on which all of them can still be read, in the columns that fill the room best. This is much to try,
// so only when there is another family tree or another room, and not at each word of an agent.
let tried = "", got = null;
function best(kids) {
  const key = JSON.stringify([room.w, room.h, [...kids].map(([a, k]) => [a?.order, k.map(b => b.order)])]);
  if (key === tried) return got;
  tried = key; got = null;
  for (let kind = 0; kind < KINDS.length; kind++) {
    const before = got; got = null;
    for (let all = 1; all <= Math.min(list.length, 24); all++) for (const first of new Set([all, all >> 1, (all / 3) | 0, 1])) for (const deeper of [1, 2, 3, 5]) {
      if (!first || deeper > first) continue;
      const how = { kind, all, first, deeper }, z = Math.min(MOST, zoomFor(place(kids, how)));
      if (!got || z > got.z * 1.01) got = { ...how, z };
    }
    // The densest is for names. Where not even those can be read, the signs of the one before are larger.
    if (kind === 3 && !legible(got)) got = before;
    if (!got || got.z >= 0.9 || kind === 2 && legible(got)) break;
  }
  return got ??= { kind: 0, all: 1, first: 1, deeper: 1 };
}
function arrange(again) {
  if (!W) return;
  const kids = families(), still = agents.get(chosen ?? (pointer.down ? press?.id : null)), hold = plan && !again && view && (still || free);
  if (!hold) plan = best(kids);
  const p = place(kids, plan), before = still && goal(still);
  nobody.visible = !list.length;
  for (const [a, x, y, bus] of p.at) {
    a.bus = bus;
    if (a.fresh) Object.assign(a, { x, y, fresh: false });
    const g = goal(a);
    if (g.x !== x || g.y !== y || g.a !== 1) glide(a, { x, y, a: 1 });
  }
  if (!hold) {
    const z = Math.min(MOST, zoomFor(p));
    look({ z, x: room.x + (room.w - p.w * z) / 2, y: room.y + (room.h - p.h * z) / 2 });
    if (chosen) reveal(agents.get(chosen));
  } else if (before) {
    // The ground moves against the card that he holds or reads, so that it stays under his hand.
    const g = goal(still); look({ z: eye.z, x: eye.x + (before.x - g.x) * eye.z, y: eye.y + (before.y - g.y) * eye.z });
  }
  ring(); for (const a of list) dress(a);
}
function look(to) {
  if (["x", "y", "z"].every(k => Math.abs(to[k] - eye[k]) < 0.001)) return;
  eye = to; if (view) glide(cam, { ...to });
}
function reveal(a) {
  const K = KINDS[plan.kind], g = goal(a), z = eye.z, x = eye.x + g.x * z, y = eye.y + g.y * z;
  const into = (v, size, from, long) => size + 2 * PAD > long ? from + PAD - v : Math.max(from + PAD - v, Math.min(0, from + long - PAD - size - v));
  look({ z, x: eye.x + into(x, K.w * z, room.x, room.w), y: eye.y + into(y, K.h * z, room.y, room.h) });
}
function zoom(by, x = room.x + room.w / 2, y = room.y + room.h / 2) {
  const z = Math.max(Math.min(0.3, plan.z ?? 1), Math.min(3, eye.z * by)), k = z / eye.z;
  free = true; look({ z, x: x - (x - eye.x) * k, y: y - (y - eye.y) * k }); for (const a of list) dress(a);
}

// ---- the picture

const mood = {}, MOODS = {
  idle:    { r: 0.66, g: 0.44, b: 1.00, r2: 0.86, g2: 0.36, b2: 0.84, speed: 0.22, turn: 0.5, breathe: 1.0, pulse: 0, shiver: 0 },
  working: { r: 0.00, g: 0.60, b: 1.00, r2: 0.80, g2: 0.36, b2: 1.00, speed: 0.95, turn: 2.8, breathe: 0.3, pulse: 0, shiver: 0 },
  blocked: { r: 1.00, g: 0.69, b: 0.13, r2: 1.00, g2: 0.42, b2: 0.05, speed: 0.35, turn: 0.7, breathe: 0.0, pulse: 1, shiver: 0 },
  done:    { r: 0.18, g: 0.90, b: 0.63, r2: 0.45, g2: 1.00, b2: 0.55, speed: 0.18, turn: 0.4, breathe: 0.6, pulse: 0, shiver: 0 },
  error:   { r: 1.00, g: 0.23, b: 0.31, r2: 1.00, g2: 0.30, b2: 0.12, speed: 0.80, turn: 0.9, breathe: 0.0, pulse: 0, shiver: 1 },
};
const moodNow = () => MOODS[me?.state] ?? MOODS.idle;
Object.assign(mood, MOODS.idle);
const ball = shader({ id: "ball", code: ORB, values: { clock: 0, phase: 0, ripple: -1, ...mood } });
delete ball.values.speed;
const press0 = circle({ id: "orb", fill: "rgba(0,0,0,0)" }), lights = group({});
const spoken = (id, fill, o) => text({ id, text: "", align: "center", fill, ...o });
const called = spoken("name", DIM, { fontWeight: 600, maxLines: 1 }), says = spoken("says", INK, { maxLines: 3 }), since = spoken("since", DIM, { fontSize: 24, maxLines: 1 }), others = spoken("others", HUES.blocked, { fontSize: 24, maxLines: 1 });
const talk = group({}, [called, says, since, others]);
const orbLayer = group({ id: "orbView" }, [ball, lights, press0, talk]);
const ground = rect({ id: "ground", fill: "rgba(0,0,0,0)" }), lines = path({ d: "M0,0", stroke: "#4d3780", strokeWidth: 2 }), hot = path({ d: "M0,0", stroke: HUES.blocked, strokeWidth: 2.5 });
const cards = group({}), ringNode = rect({ id: "ring", radius: 22, stroke: NEON, strokeWidth: 3.5, glow: { size: 26, color: "#a870ff", strength: 0.9 }, alpha: 0 });
const world = group({ id: "world" }, [lines, hot, cards, ringNode]), nobody = spoken("nobody", DIM, { text: "No agents are open", fontSize: 30 });
const panel = group({ id: "panel" }), mapLayer = group({ id: "mapView" }, [ground, world, nobody, panel]);
const footer = group({ id: "footer" }), notice = spoken("trouble", INK, { fontSize: 22, maxLines: 1 }), plate = rect({ id: "plate", height: 44, radius: 22, fill: "#27164a", stroke: "#553f87", strokeWidth: 1.5 }), told = group({ visible: false }, [plate, notice]);
const shown = new Set(), lamps = new Map();
stage.add(footer); stage.add(told);

function draw() {
  const K = KINDS[plan?.kind ?? 0], GUT = K.gut, DROP = K.drop, m = veil.m;
  // What is not seen leaves the stage: a hidden shader or a hidden turning sign would keep the picture awake.
  for (const [layer, on] of [[orbLayer, m < 1], [mapLayer, m > 0]]) if (on !== shown.has(layer)) { on ? shown.add(layer) : shown.delete(layer); on ? stage.add(layer) : layer.remove(); footer.toFront(); told.toFront(); live(m < 1); }
  if (m > 0) {
    let dim = "", amber = "";
    for (const a of agents.values()) {
      if (!a.node) continue;
      a.node.x = a.x; a.node.y = a.y; a.node.alpha = a.a;
      if (!a.parent || a.gone || a.parent.gone) continue;
      const x = a.parent.x + GUT / 2, y = a.parent.y + K.h, t = a.x - GUT / 2, bus = a.parent.y + (a.bus ?? K.h + DROP / 2), end = a.y + K.h / 2, r = Math.min(9, DROP / 2 - 2);
      const d = "M" + x + "," + y + (t - x < 2 * r ? "" : "V" + (bus - r) + "q0," + r + " " + r + "," + r + "H" + (t - r) + "q" + r + ",0 " + r + "," + r) + "V" + (end - r) + "q0," + r + " " + r + "," + r + "H" + a.x;
      if (a.state === "blocked") amber += d; else dim += d;
    }
    lines.d = dim || "M0,0"; hot.d = amber || "M0,0";
    world.x = cam.x; world.y = cam.y; world.scale = cam.z;
    ringNode.x = mark.x - 7; ringNode.y = mark.y - 7; ringNode.width = K.w + 14; ringNode.height = K.h + 14; ringNode.alpha = mark.a;
    mapLayer.alpha = m;
  }
  if (m < 1) {
    const to = me ? { x: cam.x + (me.x + 30) * cam.z, y: cam.y + (me.y + 30) * cam.z } : O, s = 1 + (0.06 - 1) * m;
    orbLayer.scale = s; orbLayer.alpha = 1 - m * m; talk.alpha = Math.max(0, 1 - 3 * m);
    orbLayer.x = O.x + (to.x - O.x) * m - O.x * s; orbLayer.y = O.y + (to.y - O.y) * m - O.y * s;
  }
}
function ring() {
  const a = agents.get(chosen), g = a && goal(a), was = goal(mark);
  if (!a) { if (was.a) glide(mark, { a: 0 }); return; }
  if (!was.a) Object.assign(mark, { x: g.x, y: g.y });
  if (was.x !== g.x || was.y !== g.y || was.a !== 1) glide(mark, { x: g.x, y: g.y, a: 1 });
}
// An empty group has no list of children.
const clear = n => { for (const c of [...(n.children ?? [])]) c.remove(); };
const label = (s, x, y, fontSize, fill, o) => text({ text: s, x, y, fontSize, fill, ...o });
function dress(a) {
  const K = KINDS[plan.kind], small = !legible({ kind: plan.kind, z: eye.z }), dense = !!K.size, quiet = a.state === "idle" || a.state === "unknown";
  const key = [plan.kind, small, a.state, a.name, what(a)].join("\n");
  if (a.key === key) return;
  a.key = key;
  if (!a.node) { a.node = cards.add(group({ id: "card-" + a.id, x: a.x, y: a.y, alpha: a.a })); a.node.on("click", () => { if (!dragged) pick(a.id); }); a.node.on("pointerdown", () => { heldId = a.id; }); }
  a.body?.remove();
  const hue = quiet ? "#553f87" : hueOf(a.state), body = a.body = a.node.add(group({}, [rect({ width: K.w, height: K.h, radius: dense ? 9 : 16, fill: { type: "linear", x2: 0, y2: 1, stops: quiet ? [[0, "#1a0f2e"], [1, "#130a22"]] : [[0, "#27164a"], [1, "#170c2b"]] }, stroke: hue, strokeWidth: quiet ? 1.5 : 2.5, ...(quiet ? {} : { glow: { size: 20, color: typeof hue === "string" ? hue : "#a870ff", strength: 0.7 } }) })]));
  // Letters that nobody can read are no letters: from far away the sign alone is there, and large.
  const R = small ? K.h * 0.3 : dense ? 7 : 12, s = body.add(sign(a.state, R));
  if (small) { s.x = K.w / 2 - R; s.y = K.h / 2 - R; return; }
  if (dense) { s.x = 7; s.y = K.h / 2 - R; body.add(label(a.name, 26, 0, K.size, quiet ? "#cdbfe6" : INK, { width: K.w - 30, maxLines: 1, fontWeight: 600 })); return; }
  const top = K.lines ? 14 : 5;
  s.x = 18; s.y = top + 4;
  body.add(label(a.name, 54, top, K.lines ? 24 : 26, quiet ? "#cdbfe6" : INK, { width: K.w - 64, maxLines: 1, fontWeight: 600 }));
  if (K.lines) body.add(label(what(a).replace(/\s+/g, " "), 18, top + 38, 21, a.message ? "#cdbfe6" : DIM, { width: K.w - 34, maxLines: K.lines }));
}

// ---- the side: the one he reads, and those that wait

let readFrom = 0, readMax = 0, panelKey = "";
function drawPanel() {
  const a = agents.get(chosen), wait = queue, counts = ["blocked", "error", "done", "working", "idle"].map(s => [s, list.filter(b => b.state === s || (s === "idle" && b.state === "unknown")).length]).filter(c => c[1]);
  const key = JSON.stringify([lastRaw === null, side, chosen, readFrom, counts, a && [a.name, a.state, a.message, age(a), a.parent?.name], wait.map(b => [b.id, b.name, what(b), age(b)])]);
  if (key === panelKey) return;
  panelKey = key;
  const more = !!readMax;
  clear(panel);
  panel.visible = !tiny || !!a;
  const inner = side.w - 2 * PAD, x = PAD, end = side.h - 20;
  panel.x = side.x; panel.y = side.y;
  panel.add(rect({ id: "side", width: side.w, height: side.h, fill: "#120921" })).on("click", () => {});
  panel.add(rect({ width: wide ? 2 : side.w, height: wide ? side.h : 2, fill: { ...NEON, x2: wide ? 0 : 1, y2: wide ? 1 : 0 }, alpha: 0.6 }));
  // How many there are, and of each kind
  let y = wide ? 30 : 18, at = x;
  const total = lastRaw === null ? "No list yet" : list.length + (list.length === 1 ? " agent" : " agents");
  panel.add(label(total, x, y, 28, INK, { fontWeight: 650 }));
  if (wide) y += 52; else at += textWidth(total, 28, 650) + 34;
  const apart = Math.min(26, (inner - (at - x) - counts.reduce((s, c) => s + 30 + textWidth(String(c[1]), 23), 0)) / counts.length);
  for (const [s, n] of counts) { const g = panel.add(sign(s, 11)); g.x = at; g.y = y + (wide ? 4 : 8); panel.add(label(String(n), at + 30, y + (wide ? 0 : 3), 23, INK)); at += 30 + textWidth(String(n), 23) + apart; }
  y += wide ? 60 : 54;
  if (a) y = drawDetail(a, x, y, inner, wide && wait.length ? end - 72 - 88 * Math.min(3, wait.length) : end) + 30; else readMax = 0;
  if (tiny || more !== !!readMax) drawFooter();
  if (lastRaw === null || y + 130 > end && a) return;
  panel.add(label(wait.length ? "Waiting for you" : "Nobody waits for you", x, y, 22, DIM, { fontWeight: 600 }));
  y += 42;
  if (!wait.length && !a && list.length) panel.add(label("Click a card to read all that it says.", x, y, 21, DIM, { width: inner }));
  const fits = Math.floor((end - y) / 88), show = wait.length > fits ? Math.max(0, Math.floor((end - y - 34) / 88)) : wait.length;
  for (const b of wait.slice(0, show)) {
    const long = age(b), aw = textWidth(long, 20) + 4;
    const r = panel.add(group({ id: "wait-" + b.id, x, y }, [
      rect({ width: inner, height: 78, radius: 14, fill: b === a ? "#2c1a4d" : "#1c1033", stroke: b === a ? HUES.blocked : "#3a2a5c", strokeWidth: 1.5 }),
      label(b.name, 50, 9, 23, INK, { width: inner - 74 - aw, maxLines: 1, fontWeight: 600 }), label(long, inner - 16 - aw, 12, 20, HUES.blocked),
      label(what(b).replace(/\s+/g, " "), 50, 41, 20, "#cdbfe6", { width: inner - 66, maxLines: 1 })]));
    const s = r.add(sign("blocked", 11)); s.x = 16; s.y = 14;
    r.on("click", () => pick(b.id, true));
    y += 88;
  }
  if (wait.length > show) panel.add(label(show ? "and " + (wait.length - show) + " more" : wait.length + (wait.length === 1 ? " agent" : " agents"), x, y, 21, DIM));
}
function drawDetail(a, x, y, w, end) {
  const box = panel.add(group({ id: "detail" })), hue = { blocked: 1, done: 1, error: 1 }[a.state] ? HUES[a.state] : DIM;
  const s = box.add(sign(a.state, 14)); s.x = x; s.y = y + 5;
  const nameH = Math.min(2, Math.round(textHeight(a.name, 28, w - 44, 650) / 36.4)) * 36.4;
  box.add(label(a.name, x + 44, y, 28, INK, { width: w - 44, maxLines: 2, fontWeight: 650 })); y += nameH + 6;
  const from = (a.state === "blocked" && ASKS[a.kind] || SAYS[a.state]) + sinceWhen(a) + (a.parent ? ". Opened by " + a.parent.name : "");
  const lines2 = Math.min(3, Math.round(textHeight(from, 21, w) / 27.3)); box.add(label(from, x, y, 21, hue, { id: "when", width: w, maxLines: 3 })); y += lines2 * 27.3 + 14;
  const said = a.message || "It has not said anything.", LINE = 24 * 1.3, tall = textHeight(said, 24, w - 18), high = Math.max(LINE, Math.min(tall, Math.floor((end - y - 70) / LINE) * LINE));
  readMax = Math.max(0, tall - high); readFrom = Math.min(readFrom, readMax);
  box.add(group({ id: "message", x, y, width: w, height: high, clip: true }, [label(said, 0, -readFrom, 24, a.message ? INK : DIM, { width: w - 18 })]));
  if (readMax) box.add(rect({ id: "thumb", x: x + w - 6, y: y + readFrom / tall * high, width: 5, height: Math.max(20, high / tall * high), radius: 2.5, fill: "#a870ff" }));
  y += high + 16;
  const go = box.add(group({ id: "go", x, y }, [rect({ width: 172, height: 46, radius: 23, fill: "#27164a", stroke: NEON, strokeWidth: 2 }), label("Go to its pane", 86, 9, 21, INK, { align: "center", fontWeight: 600 })]));
  go.on("click", () => open(a.id));
  return y + 46;
}

// ---- the orb's words, the bottom line, and the size of it all

let ripple = -1, saysNext = null;
// Before the first list came, nobody knows whether there are agents.
const nothing = () => lastRaw !== null ? "No agents are open" : trouble.now || (FILE ? "There is no list of agents yet" : "");
function drawWords() {
  const n = queue.filter(a => a !== me).length, put = (o, k, v) => { if (o[k] !== v) o[k] = v; };
  const words = me ? what(me) : nothing();
  put(nobody, "text", nothing());
  put(called, "text", me?.name ?? ""); put(since, "text", me ? ((me.message ? SAYS[me.state] : "") + sinceWhen(me)).replace(/^[ ,]+s/, "S") : "");
  put(others, "text", n ? (n === 1 ? "1 other waits for you" : n + " others wait for you") : "");
  if (saysNext === words) return;
  const first = saysNext === null; saysNext = words;
  if (first) { says.text = words; return layWords(); }
  says.to({ alpha: 0 }, MS / 2).then(() => { says.text = saysNext; layWords(); says.to({ alpha: 1 }, MS / 2); });
}
function layWords() {
  const w = Math.min(W - 2 * PAD, O.letters * 26), size = O.letters, S = O.size;
  for (const t of [called, says, since, others]) { t.width = w; t.x = (W - w) / 2; }
  called.fontSize = Math.round(size * 0.75); since.fontSize = others.fontSize = Math.max(22, Math.round(size * 0.6)); says.fontSize = size;
  called.y = O.y + S * 0.41; says.y = called.y + size * 1.15;
  since.y = says.y + Math.max(1, Math.min(says.maxLines, Math.round(textHeight(says.text || " ", size, w) / (size * 1.3)))) * size * 1.3 + 14; others.y = since.y + size;
}
// The hints of a view, in as many rows as they need.
function hintRows(map, more) {
  // The smallest panes have room for one row, and what is read there covers the map.
  const items = tiny ? map && chosen ? [["Backspace", "map"], ["U D", "read on"]] : [["Space", map ? "back" : "all agents"], ["Tab", "next that waits"]]
    : map ? [["Space", "back"], ["Arrows", "walk"], ["Tab", "next that waits"], ["Enter", "go to its pane"], ["Drag", "move"], ["Wheel + -", "zoom"], ["F", "fit all"], ...(more ? [["U D", "read on"]] : [])]
    : [["Space", "or a click: all agents"], ["Tab", "next that waits"], ["Enter", "go to its pane"]];
  const rows = [[]]; let w = 0;
  for (const [k, s] of items) {
    const kw = textWidth(k, 20, 650), all = kw + 10 + textWidth(s, 20);
    if (w && w + 34 + all > W - 2 * PAD) { rows.push([]); w = 0; }
    rows.at(-1).push([k, s, w ? w + 34 : 0, kw]); w += (w ? 34 : 0) + all; rows.at(-1).w = w;
  }
  return tiny ? rows.slice(0, 1) : rows;
}
function drawFooter() {
  clear(footer);
  // As high as the longest hints need, so that nothing moves when they change.
  const rows = hintRows(view, readMax && chosen); foot = hintRows(true, true).length * 32 + 24;
  footer.add(rect({ id: "floor", y: H - foot, width: W, height: foot, fill: "#0b0615" }));
  rows.forEach((r, i) => { for (const [k, s, x, kw] of r) { const at = (W - r.w) / 2 + x, y = H - foot / 2 + (i - rows.length / 2) * 32 + 1; footer.add(label(k, at, y, 20, "#c79bff", { fontWeight: 650 })); footer.add(label(s, at + kw + 10, y, 20, DIM)); } });
  layNotice();
}
function layNotice() {
  notice.width = Math.min(W - 2 * PAD - 44, 900); plate.width = Math.min(notice.width, textWidth(notice.text, 22)) + 44;
  notice.x = (W - notice.width) / 2; plate.x = (W - plate.width) / 2; notice.y = view ? H - foot - 50 : 22; plate.y = notice.y - 8;
}
function measure() {
  const old = { ...room };
  W = stage.width = screen.width; H = stage.height = screen.height;
  tiny = H < 640; drawFooter(); wide = !tiny && W >= 1300 && W > H * 0.9;
  const pw = Math.max(400, Math.min(620, Math.round(W * 0.25))), ph = Math.round(Math.max(250, Math.min(480, H * 0.36)));
  side = tiny ? { x: 0, y: 0, w: W, h: H - foot } : wide ? { x: W - pw, y: 0, w: pw, h: H - foot } : { x: 0, y: H - foot - ph, w: W, h: ph };
  room = { x: 0, y: 0, w: wide ? W - pw : W, h: H - foot - (wide || tiny ? 0 : ph) };
  // Orb and words stand together in the middle of what there is.
  O.letters = Math.max(30, Math.min(58, Math.round(Math.min(W, H * 1.6) / 40)));
  says.maxLines = tiny ? 1 : 3;
  const words = O.letters * (3 + 1.3 * says.maxLines) + 34, S = O.size = Math.max(100, Math.min(W * 1.05, (H - foot - words) * 1.18));
  O.x = W / 2; O.y = Math.max(S * 0.4, (H - foot - S * 0.8 - words) / 2 + S * 0.4);
  Object.assign(ball, { x: O.x - S / 2, y: O.y - S / 2, width: S, height: S }); Object.assign(press0, { x: O.x, y: O.y, r: S * 0.27 });
  Object.assign(ground, { width: room.w, height: room.h }); Object.assign(nobody, { x: room.w / 2, y: room.h / 2 - 20 });
  layWords();
  if (free && old.w) { eye = { z: eye.z, x: eye.x + (room.w - old.w) / 2, y: eye.y + (room.h - old.h) / 2 }; gliders.delete(cam); Object.assign(cam, eye); arrange(); if (chosen) reveal(agents.get(chosen)); }
  else arrange(true);
  drawPanel(); draw();
}
let toast = "", toastEnd = 0;
function trouble(s) { trouble.now = s; const t = toast || (lastRaw === null ? "" : s); if (notice.text === t) return; notice.text = t; told.visible = !!t; layNotice(); }
function tell(s) { toast = s; trouble(trouble.now); clearTimeout(toastEnd); toastEnd = setTimeout(() => { toast = ""; trouble(trouble.now); }, 4000); }

// ---- the orb lives

let phase = 3, orbit = 0, settled = false, asleep = null;
// Only while it is seen: what asks for frames keeps the picture awake, also if it changes nothing.
function live(on) { if (on) asleep ??= onFrame(breathe); else { asleep?.(); asleep = null; } }
function breathe(t, dt) {
  const k = settled ? 1 - Math.exp(-dt * 6) : 1, to = moodNow(), v = ball.values;
  for (const n in to) { mood[n] += (to[n] - mood[n]) * k; if (n !== "speed") v[n] = mood[n]; }
  settled = !!me;
  // The phase is added up, so that a change of pace never jumps.
  phase += dt * mood.speed; orbit += dt * (0.12 + mood.speed * 0.12);
  if (ripple >= 0) { ripple += dt; if (ripple > 1) ripple = -1; }
  v.phase = phase; v.clock = t; v.ripple = ripple;
  const wait = queue.filter(a => a !== me), S = O.size, far = S * 0.365, r = Math.max(3.5, Math.min(S * 0.014, far * 2.1 / Math.max(1, wait.length)));
  for (const a of wait) if (!lamps.has(a.id)) {
    const node = lights.add(circle({ id: "light-" + a.id, fill: "#ffd890", glow: { size: 26, color: HUES.blocked, strength: 1 }, alpha: 0 }));
    node.on("click", () => { show(true); pick(a.id, true); });
    lamps.set(a.id, { node, angle: null });
  }
  for (const [id, l] of lamps) {
    const i = wait.findIndex(a => a.id === id), goal = i / wait.length * 2 * Math.PI;
    l.node.alpha += ((i < 0 ? 0 : 1) - l.node.alpha) * k;
    if (i >= 0) l.angle = l.angle === null ? goal : l.angle + Math.atan2(Math.sin(goal - l.angle), Math.cos(goal - l.angle)) * k;
    else if (l.node.alpha < 0.02) { l.node.remove(); lamps.delete(id); }
    const at = l.angle + orbit - Math.PI / 2, out = far + Math.sin(t * 1.6 + l.angle * 3) * S * 0.008;
    l.node.r = r; l.node.x = O.x + Math.cos(at) * out; l.node.y = O.y + Math.sin(at) * out;
  }
}

// ---- the hand

let press = null, dragged = false;
function show(map) {
  if (map === view) return;
  view = map; drawFooter();
  // The map comes out of the orb and goes back into it: the camera starts close at the card of the orb's agent.
  const z = eye.z * 1.8, K = KINDS[plan.kind], near = me ? { z, x: O.x - (goal(me).x + K.w / 2) * z, y: O.y - (goal(me).y + K.h / 2) * z } : eye;
  if (map) { if (veil.m === 0) Object.assign(cam, near); glide(cam, { ...eye }); drawPanel(); } else glide(cam, near);
  glide(veil, { m: map ? 1 : 0 });
}
function pick(id, far) {
  if (id && id === chosen) return open(id);
  chosen = id; readFrom = readMax = 0; ring(); drawPanel(); drawFooter();
  if (id && far) reveal(agents.get(id));
  if (!id && !free) arrange();
}
async function open(id) {
  if (FILE && !env("PH_BIN")) return tell("This is a file of agents: there is no pane to go to");
  try { await run({ limit: 5000 }, PH, "focus", id); } catch (e) { tell("ph cannot go to " + (agents.get(id)?.name ?? id) + ". Is its pane still there?"); }
}
function walk(dx, dy) {
  const a = agents.get(chosen);
  if (!a) { const b = queue[0] ?? me; if (b) pick(b.id, true); return; }
  const from = goal(a); let to = null, least = Infinity;
  for (const b of list) {
    const g = goal(b), x = g.x - from.x, y = g.y - from.y, along = x * dx + y * dy, off = Math.abs(x * dy) + Math.abs(y * dx);
    if (along > 1 && along + 2.5 * off < least) { least = along + 2.5 * off; to = b; }
  }
  if (to) pick(to.id, true);
}
function next() {
  if (!queue.length) return tell(lastRaw === null ? nothing() : "Nobody waits for you");
  show(true);
  const to = queue[(queue.findIndex(a => a.id === chosen) + 1) % queue.length];
  if (to.id === chosen) reveal(to); else pick(to.id, true);
}
const read = by => { readFrom = Math.max(0, Math.min(readMax, readFrom + by)); drawPanel(); };
press0.on("click", () => show(true));
ground.on("click", () => { if (!dragged && chosen) pick(null); });
const onMap = e => view && e.x < room.w && e.y < room.h && !(tiny && chosen);
on("pointerdown", e => { dragged = false; const inside = onMap(e); press = inside ? { x: e.x, y: e.y, eye: { ...goal(cam) }, id: heldId } : null; heldId = null; });
on("pointermove", e => {
  if (!press || !pointer.down) return;
  if (!dragged && Math.hypot(e.x - press.x, e.y - press.y) < 8) return;
  dragged = free = true; gliders.delete(cam);
  eye = { z: press.eye.z, x: press.eye.x + e.x - press.x, y: press.eye.y + e.y - press.y };
  Object.assign(cam, eye); draw();
});
on("pointerup", () => { press = null; });
on("wheel", e => {
  if (!view) return;
  if (onMap(e)) zoom(1.15 ** -e.deltaY, e.x, e.y); else read(e.deltaY * 62);
});
const STEP = { ArrowLeft: [-1, 0], ArrowDown: [0, 1], ArrowUp: [0, -1], ArrowRight: [1, 0], Left: [-1, 0], Down: [0, 1], Up: [0, -1], Right: [1, 0], h: [-1, 0], j: [0, 1], k: [0, -1], l: [1, 0] };
on("key", e => {
  const key = e.key.length === 1 ? e.key.toLowerCase() : e.key;
  if (key === " " || key === "Space") return show(!view);
  if (key === "Tab") return next();
  if (key === "Enter") { const id = view ? chosen : me?.id; if (id) open(id); return; }
  if (!view) return;
  if (key === "Backspace") return chosen ? pick(null) : show(false);
  if (STEP[key]) return walk(...STEP[key]);
  if (key === "+" || key === "=") zoom(1.25); else if (key === "-") zoom(0.8);
  else if (key === "f") { free = false; arrange(true); }
  else if (key === "u") read(-124); else if (key === "d") read(124);
});

// ---- the source: a file for tests, else ph once a second

let asking = false;
async function ask() {
  if (asking) return;
  asking = true;
  try { take(await run({ limit: 5000 }, PH, "ls", "--json")); }
  catch { trouble(lastRaw === null ? "ph does not answer" : "ph does not answer. This is from " + clockOf(heardAt)); }
  asking = false; drawWords(); drawPanel();
}
on("resize", measure);
measure();
if (FILE) onFile(FILE, raw => { take(raw); drawWords(); drawPanel(); }); else ask();
setInterval(() => { if (FILE) { drawWords(); drawPanel(); } else ask(); }, 1000);
drawWords(); draw();
