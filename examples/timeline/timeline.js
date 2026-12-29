// What the agents did: one lane for each session of Claude Code, on a line of time. See README.md.
// timeline.js [--days N] [--home DIR] [--cache DIR], or --data FILE with what sessions.py printed.
const INK = "#f1eaff", DIM = "#a493c9", LILAC = "#d9b8ff", EDGE = "#4a3272", PURPLE = "#a870ff", BLUE = "#00b0ff", PINK = "#ff5e87", AMBER = "#ffb020", RED = "#ff3b4e", GROUND = "#0d0718";
const NEON = { type: "linear", x2: 1, y2: 0, stops: [[0, BLUE], [0.5, PINK], [1, PURPLE]] };
const GLIDE = 200, SHORT = 30;   // a call longer than SHORT seconds is in a list of its own, so that one that began far to the left is found
const dataFile = args.includes("--data") ? args[args.indexOf("--data") + 1] : null, home = env("HOME") ?? "";
stage.background = GROUND;

// ---- words

const clean = s => String(s ?? "").replace(/[\p{Cc}\p{Bidi_Control}\p{Zl}\p{Zp}]+/gu, " ").trim();
const two = n => String(n).padStart(2, "0"), many = n => String(n).replace(/\B(?=(\d{3})+$)/g, ",");
const count = (n, one) => many(n) + " " + one + (n === 1 ? "" : "s");
const DAYS = ["Sun", "Mon", "Tue", "Wed", "Thu", "Fri", "Sat"], MONTHS = ["January", "February", "March", "April", "May", "June", "July", "August", "September", "October", "November", "December"];
const date = t => new Date(t * 1000);
const dayOf = t => { const d = date(t); return DAYS[d.getDay()] + " " + d.getDate() + " " + MONTHS[d.getMonth()].slice(0, 3); };
const clock = (t, s) => { const d = date(t); return two(d.getHours()) + ":" + two(d.getMinutes()) + (s ? ":" + two(d.getSeconds()) : ""); };
const long = s => {
  if (s < 9.95) return Math.round(s * 10) / 10 + " s";
  if (s < 59.5) return Math.round(s) + " s";
  const m = Math.round(s / 60), h = Math.floor(m / 60);
  return m < 60 ? m + " min" : h < 48 ? h + " h" + (m % 60 ? " " + m % 60 + " min" : "") : Math.round(h / 24) + " days";
};
const short = path => path.startsWith(home + "/") ? "~" + path.slice(home.length) : path;

// ---- the sessions

let D = null, problem = "", readAt = 0, hand = 0, groups = [], query = "", typing = false;
const now = () => D ? D.now + (performance.now() - readAt) / 1000 : 0;
// The first in a sorted list that is not before t.
const first = (list, t) => { let a = 0, b = list.length; while (a < b) { const m = (a + b) >> 1; if (list[m] < t) a = m + 1; else b = m; } return a; };

function take(text) {
  let d; try { d = JSON.parse(text); if (!Array.isArray(d.sessions)) throw 0; } catch { problem = "What was read is no list of sessions."; return rebuild(); }
  d.sessions = d.sessions.filter(s => s?.work?.length);
  // Lanes that he looks at stay where they are: only what is new comes to the top.
  if (D) { const at = new Map(D.sessions.map((s, i) => [s.id, i])); d.sessions.sort((a, b) => (at.get(a.id) ?? -1) - (at.get(b.id) ?? -1)); }
  const had = D && now(); D = d; readAt = performance.now(); problem = "";
  const waits = new Set(d.waits ?? []), names = (d.names ?? []).map(clean), by = new Map();
  for (const s of d.sessions) {
    s.asks = (s.asks ?? []).map(([t, w]) => [t, clean(w) + ([...String(w ?? "")].length < 80 ? "" : " …") || "(no words)"]);   // sessions.py cuts at 80
    s.name = clean(s.title) || s.asks[0]?.[1] || "a session without words";
    s.folder = clean(s.project) || "no folder";
    s.running = (s.running ?? []).map(([t, n]) => [t, names[n] ?? "?"]);
    s.waiting = s.running.find(r => waits.has(r[1]))?.[0];
    s.state = s.waiting !== undefined ? "waiting" : s.live || s.running.length ? "working" : "";
    s.calls = (s.calls ?? []).map(([t, l, n, bad]) => [t, l, names[n] ?? "?", bad === 1, bad === 2]);   // failed, or said no: see fault() in sessions.py
    s.waited = s.calls.filter(c => waits.has(c[2])).map(c => [c[0], c[0] + c[1]]);
    s.low = [s.name, s.folder, ...s.asks.map(a => a[1])].join("\n").toLowerCase();
    const path = s.folder.split(/\/\.(?:github|claude)\/worktrees\//)[0];   // a worktree belongs to its repository
    if (!by.has(path)) by.set(path, []);
    by.get(path).push(s);
  }
  groups = [...by].map(([path, list]) => ({ path, list }));
  for (const { list } of groups) {   // names that are the same are told apart by when they began
    const times = { __proto__: null }; for (const s of list) times[s.name] = (times[s.name] ?? 0) + 1;
    for (const s of list) if (times[s.name] > 1) s.name += "  " + clock(s.work[0][0]);
  }
  if (had) advance(now() - had);
  else { const n = now(), span = Math.max(60, Math.min(86400, n - D.since)); set({ a: n - span * 0.96, b: n + span * 0.04 }); }
  rebuild();
}
// Sorted by their start, with the failures added up, so that any stretch is counted without going through it. Only for lanes that are looked at.
function ready(s) {
  if (s.T) return s;
  s.calls.sort((a, b) => a[0] - b[0]);
  s.T = s.calls.map(c => c[0]); s.A = s.asks.map(a => a[0]);
  s.F = [0]; for (const c of s.calls) s.F.push(s.F[s.F.length - 1] + (c[3] ? 1 : 0));
  s.far = s.calls.filter(c => c[1] > SHORT);
  return s;
}
const lastWork = s => s.work[s.work.length - 1][1];
const until = s => s.state === "working" ? now() : s.waiting ?? lastWork(s);
const worked = s => s.work.reduce((n, w) => n + w[1] - w[0], 0) + Math.max(0, until(s) - lastWork(s));

async function read() {
  const more = args.flatMap((x, i) => ["--days", "--home", "--cache"].includes(x) && args[i + 1] ? [x, args[i + 1]] : []);
  try { take(await run({ limit: 600000 }, "python3", here + "/sessions.py", ...more)); } catch (e) { problem = "sessions.py failed: " + clean(e?.message ?? e).slice(0, 200); rebuild(); }
  // Reading costs some percent of a core, and nothing tells us that our tab is not in front. After five minutes without a hand once a minute will do.
  setTimeout(read, D?.sessions.some(s => s.state) && performance.now() - hand < 300000 ? 15000 : 60000);
}

// ---- where everything is

// The view is what is seen, the goal where it glides to: a and b the times at the two sides, y the lanes, p how far the story is open, s its scroll.
const view = { a: 0, b: 1, y: 0, p: 0, s: 0 }, goal = { ...view };
let W = 0, H, narrow, left, top, bottom, side, rows = [], tall = 0, storyTall = 0, chosen = null, probe = null, hover = null, press = null, follow = true, stop = null, drawnAt = 0;
const right = () => narrow ? W : W - view.p * side;
const pace = () => (view.b - view.a) / (right() - left), X = t => left + (t - view.a) / pace();
const widest = () => Math.max(60, now() - D.since) * 1.06;

function bound() {
  if (D) {
    const span = Math.min(widest(), Math.max(60, goal.b - goal.a)), mid = (goal.a + goal.b) / 2, last = now() + span * 0.04;
    goal.a = Math.max(last - widest(), Math.min(last - span, mid - span / 2)); goal.b = goal.a + span;
  }
  goal.y = Math.max(0, Math.min(tall - (bottom - top), goal.y)); goal.s = Math.max(0, Math.min(storyTall - (bottom - top + 66), goal.s));
}
function set(to) { stop?.(); stop = null; Object.assign(goal, to); bound(); Object.assign(view, goal); }
function glide(to) {
  Object.assign(goal, to); bound(); stop?.();
  const from = { ...view }, began = performance.now();
  stop = onFrame(() => {
    const k = Math.min(1, (performance.now() - began) / GLIDE), e = 1 - (1 - k) ** 3;
    for (const f in view) view[f] = k === 1 ? goal[f] : from[f] + (goal[f] - from[f]) * e;
    if (k === 1) { stop(); stop = null; }
    draw();
  });
}
// The hand has moved the time. Now goes on being seen if it was put there.
function look(to) { glide(to); follow = goal.b >= now(); }
function advance(s) { if (follow && !press) for (const v of [view, goal]) { v.a += s; v.b += s; } }
function zoom(by, x) {
  const part = (x - left) / (right() - left), span = goal.b - goal.a, t = goal.a + part * span, wide = Math.max(60, Math.min(widest(), span * by));
  look({ a: t - part * wide, b: t + (1 - part) * wide });
}

// ---- what is drawn

let page = null, lit = null, said = null, headTall = 0, told = "", askAt = [];
// A text that gets its words later: the engine wants some from the start.
const blank = o => text({ text: "", width: 1, ...o });
const lanes = stage.add(group({ clip: true })), wash = lanes.add(rect({ radius: 8, fill: "#24133f", visible: false }));
const thin = lanes.add(path({ d: "M0 0", stroke: "#22143a", strokeWidth: 1.5 })), bold = lanes.add(path({ d: "M0 0", stroke: EDGE, strokeWidth: 1.5 }));
const layer = {};
for (const [k, o] of Object.entries({ life: { fill: "#3a275c" }, work: { fill: "#4b2b87" }, body: { fill: "#7c4fd0" }, many: { fill: PURPLE }, call: { fill: "#c7a2ff" }, wait: { fill: AMBER }, fail: { fill: RED }, ask: { fill: PINK, glow: 8 } })) layer[k] = lanes.add(path({ d: "M0 0", ...o }));
const names = lanes.add(group()), nowLine = lanes.add(rect({ width: 2, fill: BLUE, glow: 10, visible: false })), away = lanes.add(group());
const cover = stage.add(rect({ fill: GROUND })), title = stage.add(text({ x: 20, y: 14, text: "What the agents did", fontSize: 32, fontWeight: 650, fill: NEON })), sums = stage.add(blank({ fontSize: 22, maxLines: 1 })), calling = stage.add(text({ text: "", fontSize: 22, fontWeight: 600, fill: AMBER }));
const box = stage.add(rect({ y: 12, height: 42, radius: 21, fill: "#1a0f2e", strokeWidth: 1.5 })), words = stage.add(blank({ y: 19, fontSize: 22, maxLines: 1 }));
const scale = stage.add(group()), rule = stage.add(rect({ height: 1.5, fill: EDGE })), nowDot = stage.add(circle({ r: 5, fill: BLUE, glow: 12, visible: false }));
const floor = stage.add(rect({ fill: GROUND })), hints = stage.add(group()), message = stage.add(blank({ fontSize: 28, align: "center", fill: DIM }));
const story = stage.add(group({ clip: true, visible: false }));
const tip = stage.add(group({ visible: false })), tipBox = tip.add(rect({ radius: 12, fill: "#1d1034", stroke: PURPLE, strokeWidth: 1.5, glow: { size: 18, color: PURPLE, strength: 0.4 } }));
const tipA = tip.add(blank({ x: 16, y: 10, fontSize: 24, fontWeight: 600, fill: INK, maxLines: 3 })), tipB = tip.add(blank({ x: 16, fontSize: 20, fill: DIM, maxLines: 2 }));
const empty = g => g.children.slice().forEach(n => n.remove());

function layout() {
  W = stage.width = screen.width; H = stage.height = screen.height;
  narrow = W < 1300; left = narrow ? 0 : Math.round(Math.min(460, W * 0.2)); side = narrow ? W : Math.min(680, Math.round(W * 0.36));
  const tight = W < 1800, find = Math.min(360, Math.round(W * 0.36)), room = W - find - 60;
  title.text = textWidth("What the agents did", 32, 650) < room ? "What the agents did" : "Agents"; const wide = textWidth(title.text, 32, 650) + 8;
  top = (tight ? 98 : 68) + 66; bottom = H - 46;
  Object.assign(box, { x: W - find - 20, width: find }); Object.assign(words, { x: box.x + 20, width: find - 40 });
  Object.assign(calling, tight ? { x: 20, y: 60 } : { x: wide + 60, y: 23 }); sums.y = calling.y;
  Object.assign(cover, { width: W, height: top }); Object.assign(rule, { y: top - 1.5, width: W });
  Object.assign(floor, { y: bottom, width: W, height: H - bottom }); Object.assign(lanes, { y: top, width: W, height: bottom - top });
  Object.assign(story, { y: top - 66, width: side, height: bottom - top + 66 });
  hint(); rebuild();
}
function hint() {
  empty(hints); let x = 20;
  const say = typing ? [["type", "to find"], ["enter", "keep"], ["escape", "clear"]] : narrow && goal.p ? [["backspace", "back"], ["wheel page down", "read on"], ["a", "next request"], ["j k", "sessions"]]
    : [...goal.p ? [["backspace", "close"]] : [], ["wheel + -", "zoom"], ["drag h l", "move"], [W > 1800 ? "shift wheel j k" : "j k", "lanes"], ["click enter", "story"], ["/", "find"], ["space", "now"], ["f", "all"], ["q", "end"], ["n p", "step"], ["a", "requests"]];
  for (const [key, does] of say) {
    const a = textWidth(key, 20, 600), b = textWidth(does, 20);
    if (x + a + b + 28 > W) break;
    hints.add(text({ x, y: bottom + 11, text: key, fontSize: 20, fontWeight: 600, fill: INK })); hints.add(text({ x: x + a + 8, y: bottom + 11, text: does, fontSize: 20, fill: DIM }));
    x += a + b + 36;
  }
}

// The lanes and their names, anew when the data, the words looked for or the pane change. The lane at the top stays where it is.
function rebuild() {
  if (!W) return;
  const keep = goal.y > 0 && rows.find(r => r.s && r.y + r.h > goal.y), at = keep && goal.y - keep.y, held = chosen?.s.id;
  empty(names); rows = []; tall = 8;
  const q = query.toLowerCase().split(/\s+/).filter(Boolean);
  let sessions = 0, calls = 0, working = 0, waiting = 0;
  for (const g of groups) {
    const list = g.list.filter(s => q.every(w => s.low.includes(w)));
    if (!list.length) continue;
    const name = g.path.split("/").filter(Boolean).pop() ?? "/", wide = Math.min(W * 0.6, textWidth(name, 24, 650) + 4), more = count(list.length, "session") + (g.path === name ? "" : "   " + short(g.path));
    rows.push({ y: tall, h: 46, wide, make: () => [rect({ y: 4, height: 38, fill: "#170c2a" }), text({ x: 20, y: 8, width: wide, text: name, fontSize: 24, fontWeight: 650, fill: LILAC, maxLines: 1 }), text({ x: wide + 40, y: 12, width: 1, text: more, fontSize: 20, fill: DIM, maxLines: 1 })] }); tall += 46;
    for (const s of list) {
      const x = s.state ? 46 : 20, r = { y: tall, h: narrow ? 70 : 42, s };
      r.make = () => [...s.state ? [circle({ x: 29, y: narrow ? 17 : 23, r: 6, fill: s.state === "waiting" ? AMBER : BLUE, glow: 10 })] : [], text({ x, y: narrow ? 2 : 8, width: (narrow ? W : left) - 20 - x, text: s.name, fontSize: 22, fill: s.state ? INK : "#c9b8ea", maxLines: 1 })];
      rows.push(r); tall += r.h;
      sessions++; calls += s.calls.length; working += s.state === "working"; waiting += s.state === "waiting";
    }
    tall += 10;
  }
  const say = !D ? [] : problem ? [problem] : [working && working + " at work", count(sessions, "session"), count(calls, "call"), "the last " + long(now() - D.since)].filter(Boolean);
  sums.fill = problem ? RED : DIM; calling.text = waiting && !problem ? waiting + " waiting for you" : "";
  sums.x = calling.x + (calling.text ? textWidth(calling.text, 22, 600) + 24 : 0); sums.width = (sums.y > 50 ? W : box.x) - 20 - sums.x;
  while (say.length > 1 && textWidth(say.join("  ·  "), 22) > sums.width) say.pop();
  sums.text = say.join("  ·  ");
  words.text = typing || query ? query + (typing ? "|" : "") : "/  find"; words.fill = typing || query ? INK : DIM; box.stroke = typing ? PINK : query ? PURPLE : EDGE;
  message.text = rows.length ? "" : problem && !D ? problem : !D ? "Reading the sessions. The first time takes a while." : query ? "No session has these words in it: " + query : "No session of Claude Code in the last " + long(now() - D.since) + ".";
  Object.assign(message, { x: 40, y: (top + bottom) / 2 - 40, width: W - 80, visible: !!message.text });
  const same = keep && rows.find(r => r.s?.id === keep.s.id);
  if (same) goal.y = view.y = same.y + at;
  chosen = held === undefined ? null : rows.find(r => r.s?.id === held) ?? null;
  if (!chosen) { probe = null; goal.p = 0; }
  bound(); if (!stop) Object.assign(view, goal);
  if (chosen && goal.p) tell();
  draw();
}

// ---- the scale

const STEPS = [1, 5, 10, 15, 30, 60, 120, 300, 600, 900, 1800, 3600, 7200, 10800, 21600, 43200, 86400, 172800];
const midnight = t => date(t).setHours(0, 0, 0, 0) / 1000;
// The next round time in local time. An hour is a round one on both sides of the change of summer time, and a day starts at midnight, however long it is.
function after(t, step) {
  const d = date(t);
  if (step <= 3600) { const off = -d.getTimezoneOffset() * 60; return (Math.floor((t + off) / step + 1e-9) + 1) * step - off; }
  if (step < 86400) { const h = step / 3600; do d.setHours((Math.floor(d.getHours() / h) + 1) * h, 0, 0, 0); while (d.getHours() % h); } else { d.setHours(0, 0, 0, 0); d.setDate(d.getDate() + step / 86400); }
  return d.getTime() / 1000;
}
// A text of a group that is used again in the next frame.
function reuse(g, i, o) { Object.assign(g.children[i] ?? g.add(text({ text: "", fontSize: 20 })), { visible: true, fontWeight: 450 }, o); return i + 1; }
function ruler() {
  const px = pace(), step = STEPS.find(s => s / px >= (s < 60 ? 130 : 100)) ?? 172800, days = step >= 86400, down = "V" + (bottom - top);
  let i = 0, few = "", lots = "";
  for (let t = after(step > 3600 ? midnight(view.a) - 1 : view.a - step, step); t < view.b; t = after(t, step)) {
    const x = X(t), start = t === midnight(t), say = days ? DAYS[date(t).getDay()] + " " + date(t).getDate() : clock(t, step < 60), half = textWidth(say, 20) / 2;
    if (x >= left) if (start) few += "M" + x + " 0" + down; else lots += "M" + x + " 0" + down;
    if (x - half > left + 4 && x + half < right() - 4) i = reuse(scale, i, { x: x - half, y: top - 34, text: say, fill: start ? INK : DIM });
  }
  // The day, or the month, stands at the left as long as it lasts, and the next one pushes it out.
  const next = days ? t => new Date(date(t).getFullYear(), date(t).getMonth() + 1, 1).getTime() / 1000 : t => after(t, 86400);
  for (let t = view.a; t < view.b; t = next(t)) {
    const say = days ? MONTHS[date(t).getMonth()] + " " + date(t).getFullYear() : dayOf(t), wide = textWidth(say, 20, 600) + 4, x = Math.min(Math.max(X(t), left) + 12, X(next(t)) - wide - 12);
    if (x > left && x + wide < right()) i = reuse(scale, i, { x, y: top - 62, text: say, fill: LILAC, fontWeight: 600 });
  }
  for (const n of scale.children.slice(i)) n.visible = false;
  thin.d = lots || "M0 0"; bold.d = few || "M0 0";
}

// ---- the lanes

const f1 = n => n.toFixed(1);
function block(x, y, w, h) {
  const r = Math.min(5, w / 2);
  if (r < 2) return "M" + f1(x) + " " + y + "h" + f1(w) + "v" + h + "h" + f1(-w) + "z";
  const q = (a, b, c, d) => "q" + [a, b, c, d].map(n => f1(n * r)).join(" ");
  return "M" + f1(x + r) + " " + y + "h" + f1(w - 2 * r) + q(1, 0, 1, 1) + "v" + f1(h - 2 * r) + q(0, 1, -1, 1) + "h" + f1(2 * r - w) + q(-1, 0, -1, -1) + "v" + f1(2 * r - h) + q(0, -1, 1, -1) + "z";
}
function lane(r, d) {
  const s = ready(r.s), y = Math.round(r.y - view.y) + (narrow ? 42 : 15), h = 20, x0 = left, x1 = right(), px = pace();
  const bar = (k, a, b, least, y0 = y, h0 = h) => { const x = Math.max(x0, X(a)), e = Math.min(x1, Math.max(X(b), X(a) + least)); if (e > x) d[k] += block(x, y0, e - x, h0); };
  bar("life", s.work[0][0], until(s), 2, y + h / 2 - 1, 2);
  s.work.forEach((w, i) => bar("work", w[0], i === s.work.length - 1 ? Math.max(w[1], until(s)) : w[1], 4));
  for (const c of s.far) if (c[1] > 4 * px && c[0] < view.b && c[0] + c[1] > view.a) bar(c[3] ? "fail" : "body", c[0], c[0] + c[1], 2);
  for (const [t] of s.running) if (t !== s.waiting) bar("body", t, now(), 2);
  // What is smaller than a pixel is one mark, found by halving: 100,000 calls cost as much as those that there is room for.
  for (let i = first(s.T, view.a - SHORT); i < s.T.length && s.T[i] < view.b;) {
    const c = s.calls[i], j = Math.max(i + 1, first(s.T, c[0] + 3 * px)), one = j === i + 1;
    if (one && c[1] <= SHORT && c[1] > 4 * px) bar(c[3] ? "fail" : "body", c[0], c[0] + c[1], 2);
    if (one) bar("call", c[0], c[0], 1.6); else bar("many", c[0], c[0], 4);
    // As high as the part of them that failed, so that one among many does not look like all.
    const red = Math.max(4, Math.round(h * (s.F[j] - s.F[i]) / (j - i))); if (s.F[j] > s.F[i]) bar("fail", c[0], c[0], 3, y + h - red, red);
    i = j;
  }
  for (const [a, b] of s.waited) bar("wait", a, b, 3);
  if (s.waiting !== undefined) bar("wait", s.waiting, now(), 3);
  let last = -99;
  for (const t of s.A) { const x = X(t); if (x > left - 4 && x < right() + 4 && x - last > 5) { d.ask += "M" + f1(x - 3.5) + " " + (y - 5) + "a3.5 3.5 0 1 0 7 0a3.5 3.5 0 1 0 -7 0z"; last = x; } }
}
// Of a long list only what is seen has nodes: thousands of texts cost time, and a place over 100,000 is a mistake to the engine.
function show(list, into, y, high) {
  for (const r of list) if (r.y + r.h > y && r.y < y + high) { r.g ??= into.add(group({}, r.make())); r.g.y = r.y - y; } else if (r.g) { r.g.remove(); r.g = null; }
}
function draw() {
  if (!W || !D) return;
  // Nothing lies under the story: the hints of e2d would take a text there for one that runs out of what is below.
  show(rows, names, view.y, bottom - top); ruler(); cover.width = right();
  for (const r of rows) if (r.g && !r.s) { const [strip, , more] = r.g.children, room = right() - r.wide - 60; strip.width = right(); more.visible = room > 140; more.width = Math.max(1, room); }
  const d = {}; let i = 0; for (const k in layer) d[k] = "";
  for (const r of rows) {
    if (!r.s || r.y + r.h < view.y || r.y > view.y + bottom - top) continue;
    lane(r, d);
    // Where a session is that has nothing here.
    const y = Math.round(r.y - view.y) + (narrow ? 38 : 11), before = !r.s.state && until(r.s) < view.a, t = before ? until(r.s) : r.s.work[0][0];
    if (before || t > view.b) { const say = before ? "‹ " + dayOf(t) + " " + clock(t) : dayOf(t) + " " + clock(t) + " ›"; i = reuse(away, i, { x: before ? left + 12 : right() - 14 - textWidth(say, 20), y, text: say, fill: "#8d78bd" }); }
  }
  for (const n of away.children.slice(i)) n.visible = false;
  for (const k in layer) layer[k].d = d[k] || "M0 0";
  // A place further out than 100,000 is a mistake to the engine, and at a minute a pane now is further out than that.
  const x = X(now()), on = x >= left && x <= right(); nowLine.visible = nowDot.visible = on; if (on) { Object.assign(nowLine, { x: x - 1, height: bottom - top }); Object.assign(nowDot, { x, y: top - 1 }); }
  wash.visible = !!chosen; if (chosen) Object.assign(wash, { x: 8, y: chosen.y - view.y + 1, width: right() - 16, height: chosen.h - 2 });
  story.x = W - view.p * side; story.visible = view.p > 0; if (page) { page.visible = view.s < headTall; if (page.visible) page.y = -view.s; show(askAt, said, view.s, story.height + 40); }
  const ask = probe?.ask && goal.p ? askAt[chosen.s.A.indexOf(probe.t)] : null;
  if (lit) { lit.visible = !!ask && Math.abs(ask.y - view.s) < 10000; if (lit.visible) { lit.y = ask.y - 4 - view.s; lit.height = ask.h + 4; } }
  drawnAt = now(); point();
}

// ---- what the pointer is on

const tool = n => n.replace(/^mcp__/, "").replace(/__/g, " ");
function tally(calls) {
  const by = { __proto__: null }; for (const c of calls) { by[c[2]] ??= [0, 0]; by[c[2]][0]++; by[c[2]][1] += c[3] ? 1 : 0; }
  return Object.entries(by).sort((a, b) => b[1][0] - a[1][0]);
}
const span = (a, b) => long(b - a) + ", " + (dayOf(a) + " " + clock(a, b - a < 120)) + " to " + (dayOf(a) === dayOf(b) ? "" : dayOf(b) + " ") + clock(b, b - a < 120);
function what(s, x, high) {
  ready(s); const px = pace(), t = view.a + (x - left) * px, near = 4 * px;
  const off = a => Math.abs(a[0] - t), ask = s.asks.reduce((a, b) => a && off(a) <= off(b) ? a : b, null); if (ask && off(ask) <= (high ? 7 : 3) * px) return [ask[1], "asked " + dayOf(ask[0]) + " " + clock(ask[0], true)];
  if (s.waiting <= t && t <= now()) return ["Waits for you", span(s.waiting, now())];
  const w = s.waited.find(w => w[0] - near <= t && t <= w[1] + near); if (w) return ["Waited for you", span(...w)];
  // A call that is wide enough to be seen as a bar goes before the marks on it, and a failed one before the others.
  const wide = s.far.filter(c => c[1] > 6 * px && c[0] <= t && t <= c[0] + c[1]).sort((a, b) => (b[3] ? 1 : 0) - (a[3] ? 1 : 0))[0];
  const i = first(s.T, t - near), j = first(s.T, t + near), bad = s.F[j] - s.F[i];
  if (!wide && j - i > 1) return [count(j - i, "call") + (bad ? ", " + bad + " failed" : ""), tally(s.calls.slice(i, j)).slice(0, 3).map(([n, c]) => tool(n) + " " + c[0]).join(", ") + ", from " + clock(s.T[i], true) + " to " + clock(s.T[j - 1], true)];
  const c = wide ?? (j > i ? s.calls[i] : null) ?? [...s.far, ...s.calls.slice(first(s.T, t - SHORT), i)].find(c => c[0] <= t && t <= c[0] + c[1]);
  if (c) return [tool(c[2]) + (c[3] ? " failed" : c[4] ? " said no" : ""), "took " + long(c[1]) + ", " + dayOf(c[0]) + " " + clock(c[0], true)];
  const r = s.running.find(r => r[0] <= t && t <= now()); if (r) return [tool(r[1]) + " runs", span(r[0], now())];
  const k = s.work.findIndex(w => w[0] - near <= t && t <= w[1] + near); if (k >= 0) return ["At work", span(...s.work[k])];
  const n = s.work.findIndex(w => w[0] > t); return n > 0 ? ["Quiet", span(s.work[n - 1][1], s.work[n][0])] : null;
}
function point() {
  tip.visible = false;
  const at = probe && chosen ? { x: X(probe.t), y: top + chosen.y - view.y + chosen.h / 2, r: chosen } : hover && !press?.moved && hover.y > top && hover.y < bottom && hover.x < W - view.p * side ? { ...hover, r: rows.find(r => r.y <= hover.y - top + view.y && r.y + r.h > hover.y - top + view.y) } : null;
  if (!at?.r?.s || narrow && view.p) return;
  const s = at.r.s, inside = at.y - top + view.y - at.r.y, name = !probe && (at.x < left || narrow && inside < 28);
  const say = (!name && what(s, at.x, probe?.ask || inside < (narrow ? 43 : 16))) || (name ? [s.name, "worked " + long(worked(s)) + ", " + count(s.calls.length, "call")] : null);
  if (!say) return;
  const most = Math.min(520, W - 72), end = W - view.p * side, wide = Math.min(most, Math.max(textWidth(say[0], 24, 600), textWidth(say[1], 20)) + 6), ha = Math.min(3 * 32, textHeight(say[0], 24, wide, 600)), hb = Math.min(2 * 27, textHeight(say[1], 20, wide));
  Object.assign(tipA, { text: say[0], width: wide }); Object.assign(tipB, { text: say[1], width: wide, y: 14 + ha });
  Object.assign(tipBox, { width: wide + 32, height: ha + hb + 28 });
  tip.x = Math.max(12, Math.min(end - wide - 44, at.x + 18)); tip.y = at.y + 26 + tipBox.height > bottom ? at.y - 26 - tipBox.height : at.y + 26; tip.visible = true;
}

// ---- the story of a session

function tell() {
  const s = ready(chosen.s), key = [s.id, side, H, s.calls.length, s.asks.length, s.state, Math.floor(until(s) / 60)].join();
  if (key === told) return;
  told = key; empty(story); askAt = [];
  story.add(rect({ width: side, height: story.height, fill: "#130a22" })); lit = story.add(rect({ x: 16, width: side - 32, radius: 8, fill: "#2c1850", visible: false })); page = story.add(group()); said = story.add(group()); if (!narrow) story.add(rect({ width: 2, height: story.height, fill: { ...NEON, x2: 0, y2: 1 } }));
  const w = side - 56, put = (o, h) => { page.add(text({ x: 28, y, fill: INK, ...o })); y += h; }; let y = 20;
  const para = (say, size, weight, lines, o) => put({ text: say, fontSize: size, fontWeight: weight, width: o?.width ?? w, maxLines: lines, ...o }, Math.min(lines * size * 1.32, textHeight(say, size, o?.width ?? w, weight)));
  para(s.name, 28, 650, 3); y += 6;
  para(short(s.folder), 20, 450, 2, { fill: DIM }); y += 6;
  if (s.state) para(s.state === "waiting" ? "Waits for you since " + clock(s.waiting) : "At work now", 22, 600, 1, { fill: s.state === "waiting" ? AMBER : BLUE });
  const from = s.work[0][0], to = until(s); para(dayOf(from) + " " + clock(from) + " to " + (dayOf(from) === dayOf(to) ? "" : dayOf(to) + " ") + clock(to), 20, 450, 2, { fill: DIM }); y += 18;
  const bad = s.F[s.calls.length], four = w > 500; let x = 28;   // four beside each other, or two and two
  for (const [n, of, part, fill] of [[long(worked(s)), "worked", 0.34], [many(s.calls.length), s.calls.length === 1 ? "call" : "calls", 0.24], [many(bad), "failed", 0.2, bad ? RED : INK], [many(s.helpers?.length ?? 0), "helpers", 0.22]]) {
    page.add(text({ x, y, text: n, fontSize: 26, fontWeight: 650, fill: fill ?? INK })); page.add(text({ x, y: y + 34, text: of, fontSize: 20, fill: DIM })); x += four ? part * w : w / 2; if (!four && x > w) { x = 28; y += 72; }
  }
  y += four ? 82 : 10;
  const head = say => { y += 12; put({ text: say, fontSize: 22, fontWeight: 650, fill: LILAC }, 38); };
  const tools = tally(s.calls), some = tools.slice(0, 8);
  if (some.length) head("Calls by tool");
  for (const [n, [all, failed]] of some) {
    const a = Math.min(240, w * 0.38), room = w - a - 100, len = Math.max(3, room * all / some[0][1][0]);
    page.add(text({ x: 28, y, text: tool(n), width: a - 12, maxLines: 1, fontSize: 20, fill: INK })); page.add(rect({ x: 28 + a, y: y + 8, width: len, height: 12, radius: Math.min(6, len / 2), fill: PURPLE }));
    if (failed) page.add(rect({ x: 28 + a, y: y + 8, width: Math.max(3, len * failed / all), height: 12, radius: Math.min(6, Math.max(3, len * failed / all) / 2), fill: RED }));
    page.add(text({ x: 28 + w - 90, y, width: 90, align: "right", text: many(all), fontSize: 20, fill: DIM })); y += 32;
  }
  if (tools.length > 8) put({ text: "and " + count(tools.length - 8, "other tool"), fontSize: 20, fill: DIM }, 32);
  if (s.asks.length) head("What was asked");
  headTall = y; let day = "";
  for (const [t, say] of s.asks) {
    const next = dayOf(t) === day ? "" : day = dayOf(t); if (next) y += 32;
    const h = Math.min(4 * 22 * 1.32, textHeight(say, 22, w - 72, 450));
    askAt.push({ y, h: h + 4, make: () => [...next ? [text({ x: 28, y: -32, text: next, fontSize: 20, fill: DIM })] : [], text({ x: 28, y: 2, text: clock(t), fontSize: 20, fill: DIM }), text({ x: 100, width: w - 72, text: say, fontSize: 22, fill: INK, maxLines: 4 })] });
    y += h + 10;
  }
  storyTall = y + 20; bound(); if (!stop) view.s = goal.s;
}
// Where the lanes have to go for this one to be seen, if they have to.
function sight(r) { const over = r.y - 60, deep = r.y + r.h + 20 - (bottom - top); return goal.y > over ? { y: over } : goal.y < deep ? { y: deep } : {}; }
function choose(r, open) {
  if (!r) return;
  if (r.s.id !== chosen?.s.id) { goal.s = view.s = 0; probe = null; }
  chosen = r; const to = sight(r);
  if (open) {
    to.p = 1; const a = r.s.work[0][0], b = until(r.s), wide = Math.max(600, (b - a) * 1.2);
    if (b < goal.a || a > goal.b) { to.a = (a + b - wide) / 2; to.b = to.a + wide; }
  }
  if (to.p || goal.p) { goal.p = 1; tell(); }
  look(to); hint();
}
function shut() { glide({ p: 0 }); hint(); }

// ---- the hand

const laneRows = () => rows.filter(r => r.s);
function go(by) { const l = laneRows(), i = l.findIndex(r => r === chosen); choose(i < 0 ? l.find(r => r.y >= goal.y) : l[Math.max(0, Math.min(l.length - 1, i + by))]); }
function step(by, asks) {
  if (!chosen) go(0); if (!chosen) return;
  const s = ready(chosen.s), near = asks ? 0.01 : 4 * pace(), t = probe?.t ?? (asks ? by > 0 ? -1 : 1e12 : by > 0 ? view.a : view.b);
  const all = (asks ? [s.A] : [s.T, s.A]).map(l => by > 0 ? l[first(l, t + near)] : l[first(l, t - near) - 1]).filter(t => t !== undefined);
  if (!all.length) return;
  probe = { t: by > 0 ? Math.min(...all) : Math.max(...all) }; probe.ask = s.A.includes(probe.t);
  const to = sight(chosen), wide = goal.b - goal.a, part = (probe.t - goal.a) / wide;
  if (part < 0.03 || part > 0.97) { to.a = probe.t - wide / 2; to.b = to.a + wide; }
  if (probe.ask && goal.p) to.s = askAt[s.A.indexOf(probe.t)].y - 200;
  look(to);
}
function leaf(by) { if (goal.p) glide({ s: goal.s + by * story.height * 0.8 }); else glide({ y: goal.y + by * (bottom - top) * 0.8 }); }
function type(f) { f(); goal.y = view.y = 0; hint(); rebuild(); }
function click(x, y) {
  if (x >= box.x && y < 62) return type(() => { typing = true; });
  // The lane is looked for first, since the end of typing goes back to the top.
  const id = y > top && y < bottom && laneRows().find(r => r.y <= y - top + view.y && r.y + r.h > y - top + view.y)?.s.id;
  if (typing) type(() => { typing = false; });
  if (goal.p && x > W - side && y > top - 66) return;
  const r = id && laneRows().find(r => r.s.id === id);
  if (r && !(goal.p && r === chosen)) choose(r, true); else if (goal.p) shut();
}
for (const e of ["pointermove", "wheel", "key"]) on(e, () => { hand = performance.now(); });
on("pointerdown", e => { press = { x: e.x, y: e.y, from: { ...view }, moved: false, story: goal.p > 0 && e.x > W - side && e.y > top - 66 }; });
on("pointermove", e => {
  hover = { x: e.x, y: e.y }; if (!pointer.down) { press = null; probe = null; return point(); }
  if (!press || !press.moved && Math.hypot(e.x - press.x, e.y - press.y) < 6) return;
  press.moved = true; probe = null; const { from, x, y } = press, dt = (e.x - x) * pace();
  if (press.story) set({ s: from.s - (e.y - y) });
  else { set({ ...(x > left ? { a: from.a - dt, b: from.b - dt } : {}), ...(y > top ? { y: from.y - (e.y - y) } : {}) }); follow = goal.b >= now(); }
  draw();
});
on("pointerup", e => { const p = press; press = null; if (p && !p.moved) click(e.x, e.y); else draw(); });
on("wheel", e => {
  if (!D) return; probe = null; hover = { x: e.x, y: e.y };
  if (goal.p && e.x > W - side && e.y > top - 66) return glide({ s: goal.s + e.deltaY * 100 });
  if (e.shift || e.x < left) return glide({ y: goal.y + (e.deltaY || e.deltaX) * 126 });
  if (e.deltaX) { const by = e.deltaX * (goal.b - goal.a) * 0.08; look({ a: goal.a + by, b: goal.b + by }); }
  if (e.deltaY) zoom(1.25 ** e.deltaY, e.x);
});
on("key", ({ key }) => {
  if (key === "Space") key = " ";
  if (typing) {
    if (key === "Enter") type(() => { typing = false; }); else if (key === "Escape") type(() => { typing = false; query = ""; });
    else if (key === "Backspace") type(() => { query = [...query].slice(0, -1).join(""); }); else if ([...key].length === 1) type(() => { query += key; });
    return;
  }
  if (key === "/") return type(() => { typing = true; });
  key = { F: "f", Q: "q" }[key] ?? key;
  if (key === "q") return quit(0);
  if (!D) return;
  const wide = goal.b - goal.a, at = probe ? X(probe.t) : (left + right()) / 2, by = { h: -0.2, ArrowLeft: -0.2, l: 0.2, ArrowRight: 0.2 }[key];
  if (by) return look({ a: goal.a + by * wide, b: goal.b + by * wide });
  ({ j: () => go(1), ArrowDown: () => go(1), k: () => go(-1), ArrowUp: () => go(-1), "+": () => zoom(1 / 1.5, at), "=": () => zoom(1 / 1.5, at), "-": () => zoom(1.5, at), n: () => step(1), p: () => step(-1), a: () => step(1, true), A: () => step(-1, true),
    " ": () => look({ a: now() - wide * 0.96, b: now() + wide * 0.04 }), 0: () => look({ a: now() - widest(), b: now() + wide }), f: () => look({ a: now() - widest(), b: now() + wide }), PageDown: () => leaf(1), PageUp: () => leaf(-1), Home: () => leaf(-1e6), End: () => leaf(1e6), Enter: () => goal.p ? shut() : choose(chosen ?? laneRows().find(r => r.y >= goal.y), true),
    Backspace: () => goal.p ? shut() : query ? type(() => { query = ""; }) : (chosen = probe = null, draw()) })[key]?.();
});

on("resize", layout); layout();
// Now moves on while somebody is at work, and only when it is a pixel further is there anything to draw.
setInterval(() => { if (D && !stop && !press && now() - drawnAt >= pace() && D.sessions.some(s => s.state)) { advance(now() - drawnAt); draw(); } }, 1000);
if (dataFile) onFile(dataFile, take); else read();
