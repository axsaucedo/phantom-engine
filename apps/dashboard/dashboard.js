// dashboard: the agent sessions of ph, beside the talk with the phantom. The phantom is in the middle and the sessions stand round it, each at its own
// place. Who needs the owner comes in to the phantom, and an empty middle means that nobody does. What has not changed is never drawn again.
const INK = "#f1eaff", DIM = "#a99bc9", FAINT = "#7d6ca3", NEON = "#a870ff", MS = 200;
const HUE = { __proto__: null, working: "#00b0ff", blocked: "#ffb020", done: "#2ee6a0", error: "#ff3b4e", idle: "#6d5a9c", unknown: "#6d5a9c" };
const SAYS = { __proto__: null, working: "works", blocked: "waits for you", done: "is done", error: "broke", idle: "rests", unknown: "has not said a word yet" };
const ASKS = { __proto__: null, permission: "Asks for your permission", question: "Asks you something", auth: "Asks you to sign in" };
const flag = args.indexOf("--data"), FILE = flag < 0 ? null : args[flag + 1], PH = env("PH_BIN") || "ph";
stage.background = { type: "radial", cx: 0.5, cy: 0.5, r: 0.8, stops: [[0, "#180c2c"], [1, "#0d0718"]] };

// ---- the sessions

const known = new Map(), arcs = [];   // pane -> what is known of it; the projects, each with the places of its sessions
let list = [], lead = null, waiting = [], broken = [], raw = null, heard = false;
// Ages go by a clock that only the tick of a minute moves, so that news never redraws an age. A made list has a time of its own.
const shift = env("DASHBOARD_NOW") ? Number(env("DASHBOARD_NOW")) - Date.now() / 1000 : 0, begun = Date.now() - performance.now();
const now = () => Math.max(Date.now(), begun + performance.now()) / 1000 + shift;
let clock = now();
const clean = s => String(s ?? "").slice(0, 4000).replace(/\x1b\[[0-9;?]*[ -/]*[@-~]|\x1b\][^\x07\x1b]*(\x07|\x1b\\)/g, "").replace(/[\p{Cc}\p{Cf}\p{Zl}\p{Zp}]+/gu, " ").trim();
const minutes = p => Math.max(0, Math.floor((clock - p.since) / 60));
const age = p => { const m = minutes(p); return m < 1 ? "now" : m < 60 ? m + " min" : m < 1440 ? Math.floor(m / 60) + " h" + (m % 60 ? " " + m % 60 + " min" : "") : Math.floor(m / 1440) + " d"; };

function take(text) {
  if (text === raw) return trouble("");
  let all;
  try { all = JSON.parse(text); } catch { /* caught half way through writing */ }
  if (!Array.isArray(all)) return trouble("The list of sessions cannot be read");
  const first = !heard; raw = text; heard = true; trouble("");
  const seen = new Set(), names = new Map();
  const real = all.filter(p => p && typeof p.pane === "string" && p.pane && !seen.has(p.pane) && (p.lead || p.phantom || (p.state && p.state !== "none")) && seen.add(p.pane));
  list = real.map(p => {
    const a = known.get(p.pane) ?? { id: p.pane }, state = SAYS[p.state] ? p.state : "unknown", needs = clean(p.needs);
    const children = (Array.isArray(p.children) ? p.children : []).filter(c => c && typeof c === "object").map(c => ({ name: clean(c.name) || "no name", state: SAYS[c.state] ? c.state : "unknown", question: clean(c.question), since: Number(c.since) || 0 }));
    // One of its own subagents may wait while it works on and says nothing of it.
    const own = state === "blocked" || !!needs || p.kind === "needs", kid = own ? null : children.filter(c => c.state === "blocked").sort((a, b) => a.since - b.since)[0];
    const waits = own || !!kid, since = kid?.since || Number(p.waiting_since) || (a.waits === waits && a.state === state && a.since) || now();
    // ph works out since when from how long ago, so the second can differ from one answer to the next.
    if (!(Math.abs(since - a.since) < 3)) a.since = since;
    const path = clean(p.project || p.folder), message = clean(p.message), about = clean(p.about);
    Object.assign(a, { state, waits, needs, message, about, path, unseen: p.waiting_since != null, up: p.parent, lead: !!(p.lead || p.phantom), children,
      name: (/^p?\d+$/.test(p.pane) && clean(p.tab_name)) || clean(p.pane) || "no name" });
    a.words = (kid && kid.name + ": " + (kid.question || "waits for you")) || (waits && needs) || message || (state === "blocked" ? ASKS[p.kind] ?? "Waits for you" : "") || (a.lead ? "" : about) || "It " + SAYS[state];
    a.quiet = !waits && (state === "idle" || state === "unknown" || (state === "done" && !a.unseen));
    a.hue = waits && state !== "working" ? HUE.blocked : HUE[state];
    names.set(a.name, (names.get(a.name) ?? 0) + 1); known.set(a.id, a);
    return a;
  });
  for (const a of list) if (names.get(a.name) > 1 && a.name !== clean(a.id)) a.name += " " + clean(a.id);
  for (const id of [...known.keys()]) if (!seen.has(id)) { if (chosen === id) chosen = null; if (over === id) over = null; known.delete(id); }
  lead = list.find(a => a.lead) ?? list.find(a => a.id === "phantom") ?? null;
  list = list.filter(a => a !== lead);
  for (const a of list) { a.parent = known.get(a.up); if (a.parent === lead) a.parent = null; }
  // Who opened it may be gone, or by a mistake be itself or one that it opened.
  for (const a of list) for (let up = a.parent, n = 0; up; up = up.parent) if (up === a || ++n > list.length) { a.parent = null; break; }
  waiting = list.filter(a => a.waits).sort((a, b) => a.since - b.since);
  broken = list.filter(a => a.state === "error" && !a.waits && a.unseen).sort((a, b) => a.since - b.since);
  still = first; settle(); show(); still = false;
}

/** Each session keeps its place: a gap stays where one has ended, and a new one goes to the end of its project. */
function settle() {
  const at = new Set();
  for (const r of arcs) r.of = r.of.map(id => known.get(id) && known.get(id) !== lead && known.get(id).path === r.path && at.add(id) ? id : null);
  // A project that is over frees its side before another takes one.
  for (let i = arcs.length; i--;) if (!arcs[i].of.some(Boolean)) arcs.splice(i, 1);
  for (const a of list) if (!at.has(a.id)) {
    let r = arcs.find(r => r.path === a.path);
    if (!r) { const load = s => arcs.reduce((n, r) => n + (r.side === s ? r.of.length + 1 : 0), 0); arcs.push(r = { path: a.path, name: a.path.split("/").filter(Boolean).pop() ?? "elsewhere", side: load(-1) <= load(1) ? -1 : 1, of: [] }); }
    r.of.push(a.id);
  }
  // Gaps at an end hold nobody's place. When there are more gaps than sessions, all move together once.
  const all = arcs.flatMap(r => r.of), tight = all.filter(id => !id).length > Math.max(4, list.length);
  for (const r of arcs) { if (tight) r.of = r.of.filter(Boolean); while (r.of.length && !r.of.at(-1)) r.of.pop(); }
}

// ---- where everything stands

let W = 0, H = 0, cx = 0, cy = 0, rx = 0, R = 0, half = false, foot = 0, pitch = 0, still = true;
const edge = (y, s) => { const k = Math.max(-1, Math.min(1, (y - cy) / (H * 0.56))); return cx + s * rx * Math.sqrt(1 - k * k * (half ? 0.45 : 0.72)); };
function measure() {
  W = stage.width = screen.width; H = stage.height = screen.height;
  half = W < 1400 || W < H * 0.7;
  R = Math.max(26, Math.min(W * 0.055, H * 0.05, 92));
  foot = H >= 900 && W >= 860 ? 44 : 0;
  cy = (H - foot) / 2; cx = half ? Math.max(R * 1.5 + 14, W * 0.1) : W / 2; rx = half ? W * 0.34 : Math.min(W * 0.29, H * 0.5);
  still = true; for (const b of bubbles.values()) b.x = null;
  show(); still = false;
}
function place() {
  const top = 20, high = H - foot - 2 * top, sides = half ? [arcs] : [-1, 1].map(s => arcs.filter(r => r.side === s));
  const places = sides.map(s => Math.max(1, s.reduce((n, r) => n + r.of.length, 0))), most = Math.max(...places), titles = Math.max(1, ...sides.map(s => s.length));
  const title = Math.min(high / titles / 2, high / (most + titles * 1.5) < 40 ? (high < 700 ? 42 : 34) : 52);
  pitch = Math.max(4, Math.min(112, (high - titles * title) / most));
  for (const [i, side] of sides.entries()) {
    let y = top + Math.max(0, (high - side.length * title - places[i] * pitch) / 2);
    for (const r of side) {
      r.s = half ? 1 : r.side; y += title; r.top = y;
      for (const id of r.of) { const a = known.get(id); if (a) Object.assign(a, { s: r.s, y: y + pitch / 2, x: edge(y + pitch / 2, r.s) }); y += pitch; }
      r.end = y;
    }
  }
  // Where there is no room for all names, those that matter most have theirs.
  const rank = a => a.waits ? 0 : a.state === "error" ? 1 : a.quiet ? 4 : a.state === "working" ? 3 : 2, taken = [];
  for (const a of [...list].sort((a, b) => rank(a) - rank(b))) { a.named = !taken.some(b => b.s === a.s && Math.abs(b.y - a.y) < 24); if (a.named) taken.push(a); }
}

const bubbles = new Map();
/** At most five come in, the longest first. They keep off the phantom, the names and each other, and stay where they are if they can. */
function float() {
  const inner = half ? rx * 1.1 : rx * 1.7, most = Math.min(inner * 0.25, H * 0.1), come = [...waiting, ...broken].slice(0, 5);
  for (const id of [...bubbles.keys()]) if (!come.some(a => a.id === id)) bubbles.delete(id);
  const all = come.map(a => {
    const b = bubbles.get(a.id) ?? { x: null }, long = Math.min(1, Math.log2(1 + minutes(a)) / 8), red = !a.waits, k = red ? 0.25 : 0.5;
    if (b.x === null || b.red !== red) Object.assign(b, { x: a.x + (cx - a.x) * k, y: a.y + (cy - a.y) * k * 0.7 });
    bubbles.set(a.id, Object.assign(b, { a, red, r: Math.max(38, most * (red ? 0.52 : 0.5 + 0.5 * long)) }));
    return b;
  });
  const core = { x: cx, y: cy + R * 0.35, r: R * 2.05 };
  for (let n = 0, bad = true; n < 1500 && bad; n++) {
    bad = false;
    for (const a of all) {
      for (const b of half ? all : [core, ...all]) if (a !== b) {
        const dx = a.x - b.x || 0.1, dy = a.y - b.y || 0.1, d = Math.hypot(dx, dy), gap = a.r + b.r + 14 - d;
        if (gap > 0.5) { a.x += dx / d * gap * 0.55; a.y += dy / d * gap * 0.55; bad = true; }
      }
      a.y = Math.max(a.r + 12, Math.min(H - foot - a.r - 12, a.y));
      const right = Math.min(edge(a.y - a.r * 0.7, 1), edge(a.y + a.r * 0.7, 1)) - a.r - 40, beside = a.y > cy - R * 1.7 - a.r && a.y < cy + R + 100 + a.r;
      const left = half ? a.r + (beside ? 2 * cx : 12) : 2 * cx - right;
      a.x = Math.max(left, Math.min(right, a.x));
    }
    if (n % 100 === 99) for (const a of all) a.r *= 0.94;
  }
}

// ---- the picture

const layer = {}; for (const k of ["ground", "threads", "ties", "rim", "core", "inside", "front"]) layer[k] = stage.add(group({}));
const parts = new Map(), going = new Map();   // what is there, and what fades
/** One part of the picture, which is made anew only if its key says something else. It glides to its place, and fades when it goes. */
function part(id, where, key, make, at) {
  let p = parts.get(id);
  if (!p) { going.get(id)?.remove(); parts.set(id, p = { node: layer[where].add(group({ id, alpha: at?.from && !still ? 0 : 1 })) }); if (at) Object.assign(p.node, still || !at.from ? { x: at.x, y: at.y } : { ...at.from, scale: 0.3 }); }
  p.live = true;
  if (p.key !== key) { p.key = key; for (const c of [...p.node.children]) c.remove(); for (const c of make().flat()) if (c) p.node.add(c); }
  const to = { x: at?.x ?? 0, y: at?.y ?? 0 }, goal = to.x.toFixed(1) + " " + to.y.toFixed(1);
  if (p.goal === goal) return;
  p.goal = goal;
  // At once is a glide of no length as well, since only that ends one that is on its way.
  if (still) Object.assign(p.node, to, { alpha: 1, scale: 1 });
  p.node.to({ ...to, alpha: 1, scale: 1 }, still ? 1 : MS, "ease-out");
}
function sweep() {
  for (const [id, p] of parts) { if (!p.live) { parts.delete(id); if (still || id === "card") p.node.remove(); else { going.set(id, p.node); p.node.to({ alpha: 0 }, MS, "ease-out").then(() => { p.node.remove(); if (going.get(id) === p.node) going.delete(id); }); } } p.live = false; }
}
const say = (words, x, y, width, size, fill, more) => text({ x, y, width, maxLines: 1, text: words, fontSize: size, fill, ...more });
const ring = (r, stroke, w = 2.5) => circle({ r, stroke, strokeWidth: w });

let chosen = null, over = null, notice = "", sheet = null, read = 0, reader = null;   // the sheet is the card that is open: whose it is, where, and how far down it is read
const shown = () => known.get(over ?? chosen);
const family = a => { let top = a; while (top.parent) top = top.parent; const all = new Set([top]); for (let n = -1; n !== all.size;) { n = all.size; for (const b of list) if (all.has(b.parent)) all.add(b); } return all; };

function show() {
  if (!W) return;
  place(); float();
  const at = shown(), near = at && at !== lead ? family(at) : new Set();
  for (const r of arcs) {
    let d = ""; for (let i = 0; i <= 12; i++) { const y = r.top + (r.end - r.top) * i / 12; d += (i ? "L" : "M") + edge(y, r.s).toFixed(1) + "," + y.toFixed(1); }
    const x = edge(r.top, r.s) + r.s * 26, w = r.s < 0 ? x - 16 : W - x - 16;
    part("arc-" + r.path, "ground", d + r.name + pitch, () => [path({ d, fill: "none", stroke: "#3d2b69", strokeWidth: 3 }), say(r.name.slice(0, 80), r.s < 0 ? 16 : x, Math.min(r.top - 28, r.top + pitch / 2 - 42), w, 22, "#b18cf0", { align: r.s < 0 ? "right" : "left", fontWeight: 300 })]);
  }
  const curl = a => { const p = a.parent, k = Math.min(half ? 60 : W * 0.05, 24 + Math.abs(a.y - p.y) * 0.2); return "M" + [p.x, p.y].map(Math.round) + "C" + [p.x - p.s * k, p.y, a.x - a.s * k, a.y, a.x, a.y].map(Math.round); };
  const kin = list.filter(a => a.parent), faint = kin.map(curl).join(""), clear = kin.filter(a => near.has(a)).map(curl).join("");
  if (faint) part("faint", "threads", faint, () => [path({ d: faint, fill: "none", stroke: "#33245a", strokeWidth: 1.5 })]);
  if (clear) part("clear", "threads", clear, () => [path({ d: clear, fill: "none", stroke: NEON, strokeWidth: 2.5, glow: 10 })]);
  for (const b of bubbles.values()) bubble(b);
  for (const a of list) session(a, near.has(a), at === a);
  phantom(at === lead); footer(); sheet = null; if (at) card(at);
  sweep();
}

function session(a, kin, held) {
  const s = a.s, one = pitch < 56, x = s * 26, w = s < 0 ? a.x - 42 : W - a.x - 42, b = bubbles.get(a.id), r = Math.min(a.quiet ? 6 : 10, Math.max(3, pitch * 0.4)), align = s < 0 ? "right" : "left";
  const dots = a.children.slice(0, 4).map(c => HUE[c.state]), more = a.children.length - dots.length;
  const words = !a.named || (a.quiet && !kin) ? "" : a.waits ? (b ? "" : "waits ") + age(a) + (b?.whole ? "" : ". " + a.words) : a.words;
  const cut = words.slice(0, Math.ceil(w * 3 / 4)), ink = a.waits ? HUE.blocked : kin ? INK : a.quiet ? FAINT : INK;
  part("session-" + a.id, "rim", JSON.stringify([a.named && a.name, cut, a.hue, a.waits, a.quiet, dots, more, s, Math.round(w), one, r, ink, held]), () => {
    const left = s < 0 ? -26 - w : x, all = [circle({ id: "light-" + a.id, r, fill: a.quiet ? "#1c1133" : a.hue, stroke: a.hue, strokeWidth: 2, glow: a.quiet ? 0 : 12 }), a.waits && a.state === "working" && ring(r + 5, HUE.blocked), held && ring(r + 10, NEON, 3)];
    if (pitch >= 25) { dots.forEach((c, i) => { const t = (i - (dots.length - 1) / 2) * 0.62; all.push(circle({ x: -s * Math.cos(t) * 21, y: Math.sin(t) * 21, r: 3.5, fill: c })); }); if (more > 0) all.push(say("+" + more, s < 0 ? 27 : -67, -11, 40, 18, DIM, { align: s < 0 ? "left" : "right" })); }
    if (!a.named) return all;
    const name = a.name.slice(0, 200), nw = Math.min(w, textWidth(name, 22, 600) + 2), rest = w - nw - 12;
    if (one || !cut) {
      all.push(say(name, s < 0 ? -26 - nw : x, -16, nw, 22, ink, { fontWeight: 600, align }));
      if (cut && rest > 60) all.push(say(cut, s < 0 ? left : x + nw + 12, -12.5, rest, 18, a.quiet ? FAINT : "#bfb0dd", { align }));
    } else {
      const lines = Math.max(1, Math.min(3, Math.floor((pitch - 34) / 24))), h = 28 + Math.min(lines * 23.4, textHeight(cut, 18, w));
      all.push(say(name, left, -h / 2, w, 22, ink, { fontWeight: 600, align }), say(cut, left, 28 - h / 2, w, 18, a.waits ? ink : a.quiet ? FAINT : "#bfb0dd", { align, maxLines: lines }));
    }
    return all;
  }, { x: a.x, y: a.y });
}

function bubble(b) {
  const { a, r, red } = b, w = r * 1.55, big = r > 120 ? 28 : r > 78 ? 22 : 18, f = r > 120 ? 21 : 18, small = r < 66, slim = 2 * Math.sqrt(Math.max(0, r * r - 24 * 24)) - 4, ink = red ? "#fff0f2" : "#241000", both = a.waits && a.state === "working";
  const lines = small ? 0 : Math.max(0, Math.floor((r * 1.4 - big * 2.6) / (f * 1.3))), time = red ? "broke" : age(a), words = a.words.slice(0, 400), high = lines ? textHeight(words, f, w) : 0, h = big * 2.6 + Math.min(lines * f * 1.3, high);
  b.whole = lines > 0 && high <= lines * f * 1.3 + 1;
  // The tie follows the bubble by the same way in the same time.
  const ends = { x1: a.x, y1: a.y, x2: b.x, y2: b.y }, goal = Object.values(ends).map(Math.round).join();
  part("tie-" + a.id, "ties", a.hue + red, () => [line({ ...ends, ...(still ? {} : { x2: a.x, y2: a.y }), stroke: red ? HUE.error : HUE.blocked, strokeWidth: red ? 2 : 3 })]);
  const p = parts.get("tie-" + a.id), l = p.node.children[0];
  if (p.end !== goal) { p.end = goal; if (still) Object.assign(l, ends); l.to(ends, still ? 1 : MS, "ease-out"); }
  part("bubble-" + a.id, "inside", JSON.stringify([a.name, time, words, Math.round(r), red, both]), () => [
    circle({ r, fill: { type: "radial", cx: 0.4, cy: 0.3, r: 0.9, stops: red ? [[0, "#ff6a78"], [1, "#b51f33"]] : [[0, "#ffcf6b"], [1, "#ee930a"]] }, glow: { size: r * 0.35, color: red ? HUE.error : HUE.blocked, strength: 0.8 } }),
    both && ring(r + 7, HUE.working, 4),
    say(a.name.slice(0, 80), -(small ? slim : w) / 2, -h / 2, small ? slim : w, big, ink, { align: "center", fontWeight: 700 }),
    say(small && !red ? time.replace(/(h|d) .*/, "$1") : time, -(small ? slim : r * 1.9) / 2, -h / 2 + big * 1.25, small ? slim : r * 1.9, big, red ? ink : "#5a2c00", { align: "center", fontWeight: 600 }),
    lines > 0 && say(words, -w / 2, -h / 2 + big * 2.6, w, f, ink, { align: "center", maxLines: lines })], { x: b.x, y: b.y, from: { x: a.x, y: a.y } });
}

function phantom(held) {
  const a = lead, hue = !a ? "#3d2b69" : a.waits ? HUE.blocked : a.state === "working" ? NEON : HUE[a.state], more = waiting.length - [...bubbles.values()].filter(b => !b.red).length;
  const w = half ? 2 * cx - 16 : Math.min(R * 4.2, rx), words = !heard ? "" : !a ? (list.length ? "The phantom is not there" : "No sessions are open") : (a.waits ? "waits " + age(a) + ". " : "") + a.words;
  const lit = a && !["idle", "unknown"].includes(a.state), dark = { "#a870ff": "#2a1160", "#6d5a9c": "#1c1133", "#3d2b69": "#120a20" }[hue] ?? "#2b1030";
  part("phantom", "core", JSON.stringify([hue, words.slice(0, 300), more, w, R, cx, cy, held]), () => {
    const lines = half ? 4 : 3, y = R * 0.95, h = words ? Math.min(lines * 23.4, textHeight(words, 18, w)) : 0;
    return [circle({ id: "orb", y: -R * 0.4, r: R, fill: { type: "radial", cx: 0.36, cy: 0.3, r: 0.85, stops: [[0, lit ? "#f6eaff" : hue], [0.32, hue], [1, dark]] }, glow: lit ? { size: R * 0.8, color: hue, strength: 0.8 } : 0 }), circle({ y: -R * 0.4, r: R * 1.2, stroke: held && a ? NEON : hue + "66", strokeWidth: held && a ? 3 : 2 }),
      words && say(words, -w / 2, y, w, 18, a?.waits ? HUE.blocked : DIM, { align: "center", maxLines: lines }),
      more > 0 && say(w < 150 ? "+" + more + " wait" : "and " + more + " more " + (more > 1 ? "wait" : "waits"), -w / 2, y + h + 4, w, 20, HUE.blocked, { align: "center", fontWeight: 600 })];
  }, { x: cx, y: cy });
}

function footer() {
  const keys = [["Tab", "next that waits"], ["Arrows", "walk"], ["Enter", "go there"], ["Esc", "let go"], ["Q", "end"]], wide = keys.reduce((n, [k, s]) => n + textWidth(k, 18, 650) + textWidth(s, 18) + 36, -28);
  if (foot && wide < W - 32) part("keys", "ground", "" + W + H, () => { let x = (W - wide) / 2; return keys.map(([k, s]) => { const kw = textWidth(k, 18, 650), out = [say(k, x, H - 34, kw + 4, 18, "#8a6cc4", { fontWeight: 650 }), text({ x: x + kw + 8, y: H - 34, text: s, fontSize: 18, fill: FAINT })]; x += kw + textWidth(s, 18) + 36; return out; }); });
  if (notice) part("notice", "front", notice + W, () => { const w = Math.min(W - 40, textWidth(notice, 20) + 44); return [rect({ x: (W - w) / 2, y: 12, width: w, height: 42, radius: 21, fill: "#27164a", stroke: "#553f87", strokeWidth: 1.5 }), say(notice, (W - w) / 2 + 18, 20, w - 36, 20, INK, { align: "center" })]; });
}

/** All that a session says, beside its light. */
function card(a) {
  // In a narrow pane it leaves the names free if it can, since the pointer walks along them.
  const w = Math.min(560, half && a !== lead ? Math.max(300, a.x - 48) : W - 24), x = a === lead ? cx + R * 1.5 : a.s < 0 ? a.x + 36 : a.x - 36 - w, left = Math.max(12, Math.min(W - w - 12, x)), inner = w - 44;
  const state = (a.waits ? "waits " + age(a) + (a.state === "working" ? " and works on" : "") : SAYS[a.state]) + (a.parent ? ", started by " + a.parent.name : "");
  const rows = [[a.name, 26, INK, 700], [state, 20, a.waits ? HUE.blocked : a.quiet ? DIM : a.hue, 600], [a.about, 19, DIM, 400], [a.needs, 21, HUE.blocked, 500], [a.message === a.needs ? "" : a.message, 21, INK, 400],
    ...a.children.map(c => [c.name + ": " + SAYS[c.state] + (c.question ? ": " + c.question : ""), 18, c.state === "blocked" ? HUE.blocked : DIM, 400])].filter(r => r[0]);
  let long = 0; const at = [];
  for (const [s, size, fill, weight] of rows) { at.push([s, long, size, fill, weight]); long += textHeight(s, size, inner, weight) + 8; }
  // It grows with what it says, and is read on with the wheel or the page keys when the pane is too low.
  const h = Math.min(long + 28, H - 20), most = Math.max(0, long + 28 - h), page = h - 32;
  if (reader !== a.id) { reader = a.id; read = 0; }
  read = Math.max(0, Math.min(most, read));
  const y = Math.max(10, Math.min(H - h - 10, (a === lead ? cy : a.y) - h / 2));
  sheet = { a, x: left, y, w, h, most, page };
  part("card", "front", JSON.stringify([at, left, y, h, read]), () => [rect({ id: "sheet", x: left, y, width: w, height: h, radius: 18, fill: "#1a0f30f7", stroke: a.waits ? HUE.blocked : NEON, strokeWidth: 2, glow: 14 }), 
    group({ x: left + 22, y: y + 16, width: inner, height: page, clip: true }, at.map(([s, dy, size, fill, fontWeight]) => text({ y: dy - read, width: inner, text: s, fontSize: size, fill, fontWeight }))),
    most > 0 && rect({ x: left + w - 12, y: y + 16 + read / (most + page) * page, width: 5, height: page * page / (most + page), radius: 2.5, fill: "#7d5fc0" })]);
}

// ---- the hand

const onSheet = (x, y) => sheet && x >= sheet.x && x <= sheet.x + sheet.w && y >= sheet.y && y <= sheet.y + sheet.h;
function under(x, y) {
  if (onSheet(x, y)) return sheet.a;
  for (const b of bubbles.values()) if (Math.hypot(x - b.x, y - b.y) <= b.r) return b.a;
  if (lead && Math.hypot(x - cx, y - cy + R * 0.4) <= R * 1.2) return lead;
  let best = null;
  for (const a of list) { const d = Math.abs(y - a.y); if (d <= Math.max(12, pitch / 2) && (x - a.x) * a.s > -24 && (!best || d < Math.abs(y - best.y))) best = a; }
  return best;
}
let away = 0, end = 0, bad = 0;
// The terminal does not say when the pointer leaves the pane, so what it was over is let go after a while.
// A card opens at once and does not glide, so 20 times a second is as good as 60 for an eye, with fewer pictures for the terminal.
let hand = 0;
on("pointermove", () => { hand ||= setTimeout(() => {
  hand = 0; const a = under(pointer.x, pointer.y)?.id ?? null;
  clearTimeout(away); if (a) away = setTimeout(() => { over = null; show(); }, 30000);
  if (a !== over) { over = a; show(); }
}, 50); });
on("click", e => { const a = under(e.x, e.y); if (a) go(a); else if (chosen) { chosen = null; show(); } });
const turn = by => { if (sheet?.most) { read += by; show(); } };
on("wheel", e => { if (onSheet(e.x, e.y)) turn(e.deltaY * 60); });
async function go(a) {
  if (FILE && !env("PH_BIN")) return tell("This list is from a file: there is no pane to go to");
  try { await run({ limit: 5000 }, PH, "focus", a.id); if (!FILE) ask(); } catch { tell("ph cannot go to " + a.name.slice(0, 60) + ". Is its pane still there?"); }
}
// A word passes, and what is ill stands as long as it is so.
let passing = "", ill = "";
function put() { const s = passing || ill; if (s !== notice) { notice = s; show(); } }
function tell(s) { passing = s; put(); clearTimeout(end); end = setTimeout(() => { passing = ""; put(); }, 4000); }
/** A list that is caught half way through writing is whole a moment later, so only trouble that lasts is told. */
function trouble(s) { clearTimeout(bad); if (!s) { ill = ""; put(); } else if (s !== ill) bad = setTimeout(() => { ill = s; put(); }, 1500); }
const STEP = { ArrowLeft: [-1, 0], ArrowDown: [0, 1], ArrowUp: [0, -1], ArrowRight: [1, 0] };
on("key", e => {
  const from = shown(), queue = [...(lead?.waits ? [lead] : []), ...waiting, ...broken];
  if (e.key === "q" || e.key === "Q") return quit(0);
  if (e.key === "PageDown" || e.key === "PageUp") return sheet && turn((sheet.page - 60) * (e.key === "PageDown" ? 1 : -1));
  if (e.key === "Enter") return from && go(from);
  if (e.key === "Escape") { chosen = over = null; return show(); }
  if (e.key === "Tab") {
    if (!queue.length) return tell("Nobody waits for you");
    const i = queue.indexOf(from); chosen = queue[i < 0 ? 0 : (i + (e.shift ? -1 : 1) + queue.length) % queue.length].id;
  } else if (STEP[e.key]) {
    const [dx, dy] = STEP[e.key]; let least = Infinity, to = from && from !== lead ? null : queue[0] ?? list[0];
    if (!to) for (const b of list) { const x = (b.s - from.s) * W, y = b.y - from.y, along = dx ? x * dx : b.s === from.s ? y * dy : 0, off = dx ? Math.abs(y) : 0; if (along > 1 && along + off < least) { least = along + off; to = b; } }
    if (to) chosen = to.id;
  } else return;
  over = null; show();
});

// ---- the news

// News comes before the time of its moment is set, so a glide that began in it after a rest would be over at once. In a timer the time is right.
const hear = s => setTimeout(() => take(s), 0);
/** Asked every two seconds: a feed that stays open costs more as soon as sessions work, and does not tell all (README.md). */
async function ask() {
  clearTimeout(ask.next); const turn = ask.turn = (ask.turn ?? 0) + 1;
  try { const s = await run({ limit: 5000 }, PH, "ls", "--json"); if (turn === ask.turn) hear(s); } catch { if (turn === ask.turn) trouble("ph does not answer"); }
  if (turn === ask.turn) ask.next = setTimeout(ask, 2000);
}
on("resize", measure); measure();
if (FILE) { onFile(FILE, hear); if (!heard) trouble("There is no list at " + FILE); } else ask();
setInterval(() => { clock = now(); still = true; if (waiting.length || lead?.waits) show(); still = false; }, 60000);
