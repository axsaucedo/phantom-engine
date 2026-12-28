// dashboard: the agent sessions of ph as a map, beside the talk with the phantom. The phantom is at the left, to its right what it started, and what those
// started. Who waits for the owner is amber, large and at the top. All that is seen is a part of lib/ui.js or lib/map.js: here is only who stands where.
const flag = args.indexOf("--data"), FILE = flag < 0 ? null : args[flag + 1], PH = env("PH_BIN") || "ph";
// ph starts the map anew each time that he switches to it. So the list is asked for before all else, and is there for the first picture.
const list_ = () => run({ limit: 5000 }, PH, "ls", "--json"), early = FILE ? null : list_();
load("ui.js"); load("map.js");
const { glide, clamp } = ui.kit, AMBER = "#ffb020";
// The cards are the same tone as those of the board, which takes turns with the map in this pane.
ui.theme.tone = "#a870ff14";
const SAYS = { __proto__: null, working: "works", blocked: "waits for you", done: "is done", error: "broke", idle: "rests", unknown: "has not said a word yet" };
const ASKS = { __proto__: null, permission: "Asks for your permission", question: "Asks you something", auth: "Asks you to sign in" };

// ---- the sessions

const known = new Map();   // pane -> what is known of it
let list = [], lead = null, waiting = [], broken = [], top = [], raw = null, heard = false, born = 0, news = null;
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
  const first = !heard, changed = []; raw = text; heard = true; trouble("");
  const seen = new Set(), names = new Map();
  const real = all.filter(p => p && typeof p.pane === "string" && p.pane && !seen.has(p.pane) && (p.lead || p.phantom || (p.state && p.state !== "none")) && seen.add(p.pane));
  list = real.map(p => {
    const a = known.get(p.pane) ?? { id: p.pane, n: born++ }, state = SAYS[p.state] ? p.state : "unknown", needs = clean(p.needs);
    const children = (Array.isArray(p.children) ? p.children : []).filter(c => c && typeof c === "object").map(c => ({ name: clean(c.name) || "no name", state: SAYS[c.state] ? c.state : "unknown", question: clean(c.question), since: Number(c.since) || 0 }));
    // One of its own subagents may wait while it works on and says nothing of it.
    const own = state === "blocked" || !!needs || p.kind === "needs", kid = own ? null : children.filter(c => c.state === "blocked").sort((a, b) => a.since - b.since)[0];
    const waits = own || !!kid, since = kid?.since || Number(p.waiting_since) || (a.waits === waits && a.state === state && a.since) || now();
    // ph works out since when from how long ago, so the second can differ from one answer to the next.
    if (!(Math.abs(since - a.since) < 3)) a.since = since;
    const message = clean(p.message), about = clean(p.about), dots = children.map(c => c.state);
    Object.assign(a, { state, waits, needs, message, about, path: clean(p.project || p.folder), unseen: p.waiting_since != null, up: p.parent, lead: !!(p.lead || p.phantom), children, all: [],
      name: (/^p?\d+$/.test(p.pane) && clean(p.tab_name)) || clean(p.pane) || "no name" });
    a.words = (kid && kid.name + ": " + (kid.question || "waits for you")) || (waits && needs) || message || (state === "blocked" ? ASKS[p.kind] ?? "Waits for you" : "") || (a.lead ? "" : about) || "It " + SAYS[state];
    // What the card shows. Done is green until he has looked, and then it rests.
    a.is = waits ? (state === "working" ? "asking" : "blocked") : state === "error" || state === "working" ? state : state === "done" && a.unseen ? "done" : "idle";
    if (String(a.helpers) !== String(dots)) a.helpers = dots;
    // Another word only fades in. What moves tells of another state.
    if (a.sig !== a.is) { a.sig = a.is; changed.push(a); }
    names.set(a.name, (names.get(a.name) ?? 0) + 1); known.set(a.id, a);
    return a;
  });
  for (const a of list) if (names.get(a.name) > 1 && a.name !== clean(a.id)) a.name += " " + clean(a.id);
  for (const id of [...known.keys()]) if (!seen.has(id)) { if (chosen === id) chosen = null; if (over === id) over = null; known.delete(id); }
  lead = list.find(a => a.lead) ?? list.find(a => a.id === "phantom") ?? null;
  list = list.filter(a => a !== lead);
  for (const a of list) a.parent = known.get(a.up) ?? null;
  if (lead) lead.parent = null;
  // Who opened it may be gone, or by a mistake be itself or one that it opened.
  for (const a of list) for (let up = a.parent, n = 0; up; up = up.parent) if (up === a || ++n > list.length) { a.parent = null; break; }
  for (const a of list) a.parent?.all.push(a);
  waiting = list.filter(a => a.waits).sort((a, b) => a.since - b.since);
  broken = list.filter(a => a.state === "error" && !a.waits && a.unseen).sort((a, b) => a.since - b.since);
  // The families that wait longest are above. Nothing else orders them, so a session keeps its place until somebody begins or ends to wait.
  const order = (a, b) => (a.first - b.first) || a.n - b.n;
  const weigh = a => { a.all.forEach(weigh); a.first = Math.min(a.waits ? a.since : Infinity, ...a.all.map(c => c.first)); a.calm = a.is === "idle" && a.all.every(c => c.calm); a.count = a.all.reduce((s, c) => s + c.count, 1); a.all.sort(order); return a; };
  // What the phantom did not start stands below it, the roots of one project under its name.
  const groups = new Map();
  for (const a of list) if (!a.parent) { if (!groups.has(a.path)) groups.set(a.path, { id: "project-" + a.path, group: a.path.split("/").filter(Boolean).pop() ?? "elsewhere", all: [], n: a.n }); groups.get(a.path).all.push(a); }
  // Two projects of the same folder name say the folder above as well.
  const twins = [...groups.values()].filter((g, i, all) => all.some(o => o !== g && o.group === g.group));
  for (const g of twins) g.group = g.id.split("/").filter(Boolean).slice(-2).join("/");
  top = [...(lead ? [lead] : []), ...[...groups.values()]].map(weigh).sort((a, b) => (b === lead) - (a === lead) || order(a, b));
  // Of all that changed, one has the light: who waits before what broke before the rest.
  const rank = a => a.waits ? 0 : a.is === "error" ? 1 : 2;
  news = first ? null : changed.sort((a, b) => rank(a) - rank(b))[0];
  still = first; show(); still = false;
}

// ---- where everything stands

let W = 0, H = 0, k = 0, cols = 0, wider = 1, level = 0, scroll = 0, extent = 0, still = true, chosen = null, over = null, seek = false, busy = 0, pan = { x: 0, y: 0 };
const items = new Map(), sizes = new Map(), folds = new Map(), opened = new Set();   // what stands there: id -> { p, node, link, key }
// The light round a card needs this much room before the map is cut off.
const EDGE = 28, world = group({ x: EDGE }), under = world.add(group({})), cards = world.add(group({}));
const shown = () => known.get(over ?? chosen) ?? [...folds.values()].find(f => f.id === (over ?? chosen) && items.has(f.id));
function clear() { for (const i of items.values()) { i.link?.remove(); i.node.remove(); } items.clear(); sizes.clear(); }
// How a session is shown when the room is full: 0 all are cards, 1 who rests is a slim line, 2 those fold into one line, 3 all others are lines too, 4 a question has two lines, 5 one.
const kind = (p, l) => p.fold ? { size: "line" } : p === lead || p.waits ? (l < 5 ? { size: "large", lines: l < 4 ? 3 : 2 } : { size: "card" }) : { size: l >= (p.is === "idle" ? 1 : 3) ? "line" : "card" };
// How high a card will be. Only a part itself knows that, so one that is never shown is asked.
const tall = o => { const key = JSON.stringify(o); if (!sizes.has(key)) sizes.set(key, ui.session(o).h); return sizes.get(key); };
// Of those who rest, the first stay as long as the pane has room (keep), and the others of one parent fold into a line, which a click or Enter opens.
function kids(p, l, keep) {
  if (l < 2 || opened.has(p.id)) return p.all;
  const rest = p.all.filter(a => a.calm && keep.n-- <= 0);
  if (rest.length < 2) return p.all;
  if (!folds.has(p.id)) folds.set(p.id, { id: "rest-" + p.id, fold: true, all: [], is: "idle", parent: p });
  return [...p.all.filter(a => !rest.includes(a)), Object.assign(folds.get(p.id), { name: rest.reduce((s, a) => s + a.count, 0) + " rest", words: rest.map(a => a.name).join(", ") })];
}
/** Each has a block as high as what it started, and stands in its middle. What is deeper than the pane is wide goes on below its parent, a step to the right. */
function plan(l, more = 0) {
  const gap = (l < 3 ? 16 : 9) * k, all = [], keep = { n: l === 2 ? more : 0 }; let rich = l === 2 ? 0 : more;
  const size = (p, d) => {
    // What room is left goes to the first ones from the top, who are shown as a step before.
    const far = Math.max(0, d - cols + 1), o = p.o = kind(p, !p.fold && !p.group && rich-- > 0 ? l - 1 : l); p.kids = kids(p, l, keep); p.wrap = !!p.group || d + 1 >= cols;
    p.wide = Math.round(((d ? 374 : 290) * wider - far * 26) * k); p.x = Math.round(((Math.min(d, cols - 1) && 290 + 50 + (Math.min(d, cols - 1) - 1) * 424) * wider + far * 26) * k);
    p.h = p.group ? 40 * k : tall({ ...o, width: p.wide, ...(o.size === "large" && { says: p.words }) });
    for (const c of p.kids) size(c, p.group ? d : d + 1);
    p.below = p.kids.reduce((s, c) => s + c.block + gap, -gap); p.block = !p.kids.length ? p.h : p.wrap ? p.h + gap + p.below : Math.max(p.h, p.below);
  };
  const put = (p, y) => {
    all.push(p); let at = p.wrap ? y + p.h + gap : y + (p.block - p.below) / 2;
    for (const c of p.kids) { put(c, at); at += c.block + gap; }
    const a = p.kids[0], b = p.kids.at(-1); p.y = Math.round(p.wrap || !a ? y : clamp((a.y + a.h / 2 + b.y + b.h / 2 - p.h) / 2, y, y + p.block - p.h));
    // With more below than the pane shows, the phantom is still seen at the start.
    if (p === lead) p.y = Math.min(p.y, Math.max(y, Math.round((H - p.h) / 2)));
  };
  let y = EDGE; for (const p of top) { size(p, 0); put(p, y); y += p.block + 2.5 * gap; }
  return { all, high: y - 2.5 * gap + EDGE / 2 };
}

function show() {
  if (!W) return;
  head();
  const deep = p => Math.max(0, ...p.all.map(c => deep(c) + (p.group ? 0 : 1))), D = Math.max(1, ...top.map(deep));
  const c = Math.min(D + 1, Math.max(2, 1 + Math.floor((W / 0.75 - 290) / 424))), full = 290 + (c - 1) * 424, z = clamp(W / full, 0.75, 1), s = clamp(W / (full * z), 1, 1.5);
  if (z !== k || c !== cols || s !== wider) { k = z; cols = c; wider = s; ui.theme.size = 24 * k; clear(); }
  let map; for (level = 0; (map = plan(level)).high > H && level < 5;) level++;
  if (level && map.high <= H) { let a = 0, b = list.length + 1; while (b - a > 1) { const m = (a + b) >> 1; if (plan(level, m).high <= H) a = m; else b = m; } map = plan(level, a); }
  // A part is as wide as it was made, and a link knows its ends: when one of that changes, all is made anew.
  for (const p of map.all) { p.key = p.wide + " " + (p.parent?.id ?? ""); if (items.has(p.id) && items.get(p.id).key !== p.key) { clear(); still = true; } }
  const at = shown(), live = new Set(map.all.map(p => p.id));
  for (const [id, i] of items) if (!live.has(id)) { i.link?.remove(); i.node.remove(); items.delete(id); }
  if (seek) pan = { x: 0, y: 0 };
  if (seek && at && live.has(at.id)) scroll = clamp(scroll, at.y + at.h - H + 8, at.y - 8);
  seek = false; extent = map.high;
  for (const p of map.all) {
    const open = p === at, o = p.o, want = p.group ? null : { name: p.name, state: p.is, age: p.waits ? age(p) : undefined, helpers: p.helpers, size: open ? "large" : o.size, lines: open ? undefined : o.lines, says: p.fold ? (open ? p.words : "") : open ? whole(p) : p.words };
    let i = items.get(p.id); const fresh = !i;
    if (!i) {
      const node = cards.add(p.group ? ui.label(p.group, { style: { ink: "#b18cf0", size: Math.max(18, 22 * k) }, width: p.wide }) : ui.session({ id: "session-" + p.id, width: p.wide, ...want })), from = !p.group && items.get(p.parent?.id);
      items.set(p.id, i = { p, node, key: p.key, link: from && !p.parent.group ? under.add(ui.link(from.node, node, { state: p.is })) : null });
      if (!still) { node.alpha = 0; node.to({ alpha: 1 }, 200); }
    } else if (want) { i.node.set(want); if (i.link) i.link.state = p.is; } else i.node.value = p.group;
    if (want && i.node.chosen !== open) { i.node.chosen = open; if (open) cards.add(i.node); }
    // The one that is open says all, and lies over its neighbours where the pane has room for it.
    // It is moved up into the pane when it opens and when its session gets another place, and not at each turn of the wheel, which would never reach its end.
    const view = Math.min(scroll, Math.max(0, map.high - H)) - pan.y;
    if (!open) i.up = i.of = undefined; else if (i.of !== p.y) { i.of = p.y; i.up = p.y - Math.max(view, Math.min(p.y, view + H - i.node.h - 8)); }
    const y = p.y - (i.up ?? 0);
    if (open) extent = Math.max(extent, y + i.node.h + 8);
    glide(i.node, { x: p.x, y }, fresh || still);
  }
  scroll = clamp(scroll, 0, Math.max(0, extent - H)); place(still);
  // One run of light at a time, however much changes.
  const lit = news && items.get(news.id); news = null;
  if (lit && performance.now() > busy) { busy = performance.now() + 1700; lit.node.pulse(); lit.link?.pulse(); }
}
// The hand can put the map anywhere, but a part of it stays in the pane.
function place(now) {
  const right = Math.max(...[...items.values()].map(i => i.p.x + i.p.wide)), keep = 160;
  pan = { x: clamp(pan.x, Math.min(0, keep - right), Math.max(0, W - keep)), y: clamp(pan.y, Math.min(0, scroll + keep - extent), Math.max(0, scroll + H - keep)) };
  glide(world, { x: EDGE + pan.x, y: pan.y - scroll }, now);
}
const whole = a => [a.words, a.message !== a.words ? a.message : "", a.about !== a.words ? a.about : "", a.parent && a.parent !== lead ? "Started by " + a.parent.name : "",
  ...a.children.map(c => c.name + ": " + SAYS[c.state] + (c.question ? ": " + c.question : ""))].filter(Boolean).join("  ·  ");

// ---- above the map: how many, in what state, and who waits

// A long name ends with dots, and where two would look the same they are cut in the middle, so that the end is seen.
const cut = (s, n) => s.length <= n ? s : s.slice(0, n - 3) + "...", middle = (s, n) => s.length <= n ? s : s.slice(0, n - 11) + "..." + s.slice(-8);
const plain = { size: 24 }, title = ui.label("", { bold: true, style: { size: 40 } }), counts = ui.counts({}, { style: plain }), lone = ui.label("", { dim: true, style: plain }), who = ui.row([], { gap: 28 }), notice = ui.label("", { style: { ...plain, ink: "#ff5e87" } });
function head() {
  const all = lead ? [lead, ...list] : list, by = {}, queue = [...(lead?.waits ? [lead] : []), ...waiting];
  for (const a of all) { const s = a.is === "asking" ? "blocked" : a.is; by[s] = (by[s] ?? 0) + 1; }
  const is = JSON.stringify([heard, all.length, by, !lead, queue.map(a => [a.name, age(a)]), stage.width]);
  if (is === head.is) return;
  head.is = is; title.value = !heard ? "" : all.length ? all.length + (all.length > 1 ? " agents" : " agent") : "No sessions are open"; counts.value = by; lone.value = all.length && !lead ? "The phantom is not there" : "";
  // As many names as there is room for, the oldest first, and how many more.
  const first = ui.label(queue.length ? "Waiting for you" : all.length ? "Nobody waits for you" : "", { bold: true, dim: !queue.length, style: { ...plain, ...(queue.length && { ink: AMBER }) } }), parts = [first];
  const ends = queue.map(a => cut(a.name, 24)), names = queue.map((a, i) => ends.indexOf(ends[i]) !== ends.lastIndexOf(ends[i]) ? middle(a.name, 24) : ends[i]);
  let room = stage.width - 2 * EDGE - first.wide(), n = 0;
  for (const a of queue) {
    const more = n < queue.length - 1 ? 70 : 0, wide = s => textWidth(s, 24, 700) + 12 + textWidth(age(a), 24) + 28;
    // The oldest is always there, with as much of its name as there is room for.
    let name = names[n]; if (!n) for (let m = 23; m > 3 && wide(name) + more > room; m--) name = cut(a.name, m);
    if (n && wide(name) + more > room) break;
    room -= wide(name); parts.push(ui.row([ui.label(name, { bold: true, style: plain }), ui.label(age(a), { style: { ...plain, ink: AMBER } })], { gap: 10 })); n++;
  }
  if (n < queue.length) parts.push(ui.label("+" + (queue.length - n), { bold: true, style: { ...plain, ink: AMBER } }));
  who.show(parts);
}

// ---- the hand and the keys

const space = ui.space({ onSize(w, h) { W = w - 2 * EDGE; H = h; still = true; show(); still = false; } });
function under_(e) {
  const s = ui.inside(space, e), p = ui.inside(cards, e), hit = i => !i.p.group && p.x >= i.node.x && p.x < i.node.x + i.node.w && p.y >= i.node.y && p.y < i.node.y + i.node.h;
  if (s.y < 0 || s.x < 0) return null;
  const all = [...items.values()].filter(hit); return (all.find(i => i.p === shown()) ?? all[0])?.p ?? null;
}
// The terminal does not say when the pointer leaves the pane, so what it was over is let go after a while.
// A pointer that moves is looked at 20 times a second. A card opens when it has stayed there for a tenth of a second, so one that passes draws nothing.
let hand = 0, near = null, away = 0, end = 0, bad = 0;
function look() {
  hand = 0; if (pointer.down) return;
  const a = under_(pointer)?.id ?? null;
  if (a !== near) { near = a; hand = setTimeout(look, 100); return; }
  clearTimeout(away); if (a) away = setTimeout(() => { over = null; show(); }, 30000);
  if (a !== over) { over = a; show(); }
}
on("pointermove", () => { hand ||= setTimeout(look, 50); });
// Held and moved, the map goes with the hand and stays where it is let go. Less than 8 pixels is a click.
let held = null, dragged = false;
on("pointerdown", e => { dragged = false; held = ui.inside(space, e).y < 0 ? null : { x: e.x, y: e.y, pan }; });
on("pointermove", e => {
  if (!held || !pointer.down || !dragged && Math.hypot(e.x - held.x, e.y - held.y) < 8) return;
  dragged = true; pan = { x: held.pan.x + e.x - held.x, y: held.pan.y + e.y - held.y }; place(true);
});
on("pointerup", () => { held = null; });
space.on("click", e => { if (dragged) return; const a = under_(e); if (a) enter(a); else if (chosen) { chosen = null; show(); } });
on("wheel", e => { scroll += e.deltaY * 60; show(); });
// A click or Enter: to the pane of a session, or into the line of those that rest.
const enter = a => { if (!a.fold) return go(a); opened.add(a.parent.id); chosen = over = null; show(); };
async function go(a) {
  if (FILE && !env("PH_BIN")) return tell("This list is from a file: there is no pane to go to");
  try { await run({ limit: 5000 }, PH, "focus", a.id); if (!FILE) ask(); } catch { tell("ph cannot go to " + a.name.slice(0, 60) + ". Is its pane still there?"); }
}
// A word passes, and what is ill stands as long as it is so.
let passing = "", ill = "";
function put() { const s = passing || ill; if (s === notice.value) return; notice.value = s; notice.visible = !!s; ui.layout(); }
function tell(s) { passing = s; put(); clearTimeout(end); end = setTimeout(() => { passing = ""; put(); }, 4000); }
/** A list that is caught half way through writing is whole a moment later, so only trouble that lasts is told. */
function trouble(s) { clearTimeout(bad); if (!s) { ill = ""; put(); } else if (s !== ill) bad = setTimeout(() => { ill = s; put(); }, 1500); }
const STEP = { ArrowLeft: [-1, 0], ArrowDown: [0, 1], ArrowUp: [0, -1], ArrowRight: [1, 0] };
// As in Vim. Ctrl and d is the sign 4, and ctrl and u the sign 21.
Object.assign(STEP, { h: STEP.ArrowLeft, j: STEP.ArrowDown, k: STEP.ArrowUp, l: STEP.ArrowRight });
const HALF = { "\x04": 0.5, "\x15": -0.5 };
let typed = "";
on("key", e => {
  const twice = typed === "g" && e.key === "g"; typed = twice ? "" : e.key;
  const from = shown(), queue = [...(lead?.waits ? [lead] : []), ...waiting, ...broken];
  if (e.key === "q" || e.key === "Q") return quit(0);
  if (e.key === "PageDown" || e.key === "PageUp") { scroll += (H - 80) * (e.key === "PageDown" ? 1 : -1); return show(); }
  if (HALF[e.key]) { scroll += H * HALF[e.key]; return show(); }
  if (e.key === "Enter") return from && enter(from);
  // One step back: the open card, then a map that the hand has moved, then what was unfolded, and then the map itself. A card that is only open under the pointer
  // does not hold it up. Escape is for typing and marking, which the map does not have.
  if (e.key === "Backspace") {
    if (chosen) chosen = over = null; else if (pan.x || pan.y) pan = { x: 0, y: 0 }; else if (opened.size) opened.clear(); else return quit(0);
    return show();
  }
  // In the phantom's tab ph shows the board in this pane when the map ends.
  if (["Tab", "m", "M"].includes(e.key)) return quit(0);
  if (e.key === "n" || e.key === "N") {
    if (!queue.length) return;   // the line above the map says so already
    const i = queue.indexOf(from); chosen = queue[i < 0 ? 0 : (i + (e.key === "N" ? -1 : 1) + queue.length) % queue.length].id;
  } else if (STEP[e.key]) {
    const [dx, dy] = STEP[e.key], all = [...items.values()].map(i => i.p).filter(p => !p.group); let least = Infinity, to = from && items.has(from.id) ? null : queue[0] ?? lead ?? all[0];
    if (!to) for (const b of all) { const x = b.x - from.x, y = b.y - from.y, along = dx ? x * dx : y * dy, off = dx ? Math.abs(y) : Math.abs(x) * 3; if (along > 1 && along + off < least) { least = along + off; to = b; } }
    if (to) chosen = to.id;
  } else if (twice || e.key === "G") {
    const all = [...items.values()].map(i => i.p).filter(p => !p.group), end = twice ? 1 : -1; if (!all.length) return;
    chosen = all.reduce((a, b) => (b.y - a.y) * end < 0 || b.y === a.y && b.x < a.x ? b : a).id; scroll = twice ? 0 : extent;
  } else return;
  over = null; seek = true; show();
});

// ---- the news

// News comes before the time of its moment is set, so a glide that began in it after a rest would be over at once. In a timer the time is right.
// The first list has no glide, and is not kept waiting.
const hear = s => heard ? setTimeout(() => take(s), 0) : take(s);
/** Asked every two seconds: a feed that stays open costs more as soon as sessions work, and does not tell all (README.md). */
async function ask() {
  clearTimeout(ask.next); const turn = ask.turn = (ask.turn ?? 0) + 1;
  try { const s = await (turn === 1 ? early : list_()); if (turn === ask.turn) hear(s); } catch { if (turn === ask.turn) trouble("ph does not answer"); }
  if (turn === ask.turn) ask.next = setTimeout(ask, 2000);
}
notice.visible = false; space.add(world);
ui.app(ui.column([ui.column([ui.row([title, counts, lone], { gap: 30, align: 0.5 }), who, notice], { pad: EDGE, gap: 14 }), space], { gap: 0 }));
// The ground is that of the terminal, with its wallpaper, as in the pane beside it.
stage.background = "#0d071800"; stage.foot = "backspace goes back";
if (FILE) { onFile(FILE, hear); if (!heard) trouble("There is no list at " + FILE); } else ask();
setInterval(() => { clock = now(); if (waiting.length || lead?.waits) show(); }, 60000);
