// The widgets of round 2 as a library: card, sign, bar, link, column, row, graph, board. The engine knows nothing of them. load("widgets.js")
const HUES = { working: "#a870ff", blocked: "#ffb020", done: "#2ee6a0", error: "#ff3b4e", idle: "#6b5a8e", unknown: "#6b5a8e" };
const NEON = { type: "linear", x2: 1, y2: 1, stops: [[0, "#00b0ff"], [0.35, "#ff5e87"], [0.7, "#a870ff"], [1, "#00b0ff"]] };
const hueOf = s => s && !["working", "idle", "unknown"].includes(s) ? HUES[s] : NEON;

// How large a node is, which the engine does not say: the library lays out, so it has to know.
function sizeOf(n) {
  if (n.w !== undefined) return [n.w, n.h];
  if (n.type === "text") { const s = n.fontSize ?? 24; return [n.width ?? textWidth(n.text, s, n.fontWeight ?? 450), s * 1.3]; }
  return [n.width ?? 2 * (n.r ?? 0), n.height ?? 2 * (n.r ?? 0)];
}
// A field that the scene must not have.
const keep = (n, o) => { for (const k in o) Object.defineProperty(n, k, { value: o[k], writable: true, enumerable: false, configurable: true }); return n; };

function sign(state, r = 13) {
  const dark = { stroke: "#160c28", strokeWidth: r * 0.26 }, c = HUES[state] ?? HUES.idle;
  const kids = { working: [circle({ r: r * 0.8, stroke: "#3a2a5c", strokeWidth: r * 0.26 }), circle({ r: r * 0.8, stroke: "#ff5e87", strokeWidth: r * 0.26, dash: [r * 1.4, r * 3.63], animate: { rotation: { from: 0, to: 360, duration: 1400, repeat: true, ease: "linear" } } })],
    done: [circle({ r, fill: c }), polyline({ points: [[-0.42 * r, 0.04 * r], [-0.1 * r, 0.36 * r], [0.45 * r, -0.32 * r]], ...dark })],
    error: [circle({ r, fill: c }), path({ d: "M" + [-0.35, -0.35].map(v => v * r) + "L" + [0.35, 0.35].map(v => v * r) + "M" + [0.35, -0.35].map(v => v * r) + "L" + [-0.35, 0.35].map(v => v * r), ...dark })],
    blocked: [circle({ r, fill: c }), line({ x1: 0, y1: -0.5 * r, x2: 0, y2: 0.08 * r, ...dark }), circle({ y: 0.5 * r, r: r * 0.16, fill: "#160c28" })] }[state] ?? [circle({ r: r * 0.7, stroke: c, strokeWidth: r * 0.2 })];
  const n = group({}, kids.map(k => { k.x = (k.x ?? 0) + r; k.y = (k.y ?? 0) + r; return k; }));
  return keep(n, { w: 2 * r, h: 2 * r });
}
function bar(value, w = 200, h = 8) { return keep(group({}, [rect({ width: w, height: h, radius: h / 2, fill: "#2a1a48" }), rect({ width: Math.max(h, w * value), height: h, radius: h / 2, fill: { ...NEON, y2: 0 } })]), { w, h }); }

// Puts nodes below or beside each other, and is as large as they are.
function flow(kids, { across = false, gap = 12, pad = 0, align = 0, w = 0, h = 0, ...props } = {}) {
  let at = pad, wide = 0;
  for (const k of kids) { const s = sizeOf(k); k[across ? "x" : "y"] = at; at += s[across ? 0 : 1] + gap; wide = Math.max(wide, s[across ? 1 : 0]); }
  for (const k of kids) k[across ? "y" : "x"] = pad + (wide - sizeOf(k)[across ? 1 : 0]) * align;
  const long = kids.length ? at - gap + pad : 2 * pad, size = across ? [long, wide + 2 * pad] : [wide + 2 * pad, long];
  return keep(group(props, kids), { w: Math.max(w, size[0]), h: Math.max(h, size[1]) });
}
const row = (kids, o) => flow(kids, { across: true, align: 0.5, ...o }), column = flow;

function card(kids, { state, pad = 20, w = 0, h = 0, ...props } = {}) {
  const n = flow(kids, { pad, w, h, ...props }), c = hueOf(state), live = state === "working", quiet = !state || state === "idle";
  const body = { width: n.w, height: n.h, radius: 18 }, round = 2 * (n.w + n.h);
  n.children.unshift(rect({ ...body, fill: { type: "linear", stops: ["#211339", "#130a22"] }, stroke: c, strokeWidth: quiet ? 1.5 : 2, glow: { size: 26, color: typeof c === "string" ? c : "#a870ff", strength: quiet ? 0.35 : 0.8 } }));
  if (live) n.children.splice(1, 0, ...[["#a870ff", 0.16], ["#ff5e87", 0.06], ["#ffffff", 0.015]].map(([stroke, part], i) => rect({ ...body, stroke, strokeWidth: 3 + i * 0.6, dash: [part * round, (1 - part) * round], animate: { dashOffset: { from: part * round, to: part * round - round, duration: 11000, repeat: true, ease: "linear" } } })));
  for (const k of n.children) k.parent = n;
  return n;
}
const placeIn = (n, box) => { let x = 0, y = 0; for (let a = n; a && a !== box; a = a.parent) { x += a.x ?? 0; y += a.y ?? 0; } return [x, y]; };
function link(a, b, box, { state, live } = {}) {
  const [ax, ay] = placeIn(a, box), [bx, by] = placeIn(b, box), [aw, ah] = sizeOf(a), [, bh] = sizeOf(b);
  const p = [ax + aw, ay + ah / 2], q = [bx, by + bh / 2], bend = Math.max(40, Math.abs(q[0] - p[0]) / 2);
  const d = "M" + p + "C" + [p[0] + bend, p[1], q[0] - bend, q[1], ...q], c = hueOf(state);
  return group({}, [path({ d, stroke: c, strokeWidth: 2.4, alpha: 0.8, glow: { size: 14, color: typeof c === "string" ? c : "#a870ff", strength: 0.5 } }),
    ...(live ? [path({ d, stroke: "#ffffff", strokeWidth: 6, dash: [0.1, 119.9], animate: { dashOffset: { from: 0, to: -120, duration: 2600, repeat: true, ease: "linear" } } })] : [])]);
}
// Columns from left to right by the links. A link that skips a column gets a lane of its own there, so it never runs behind a card.
function graph(nodes, links, { gap = 60, ...props } = {}) {
  const ids = Object.keys(nodes), col = Object.fromEntries(ids.map(i => [i, 0]));
  for (let n = 0; n < ids.length; n++) for (const [a, b] of links) col[b] = Math.max(col[b], Math.min(col[a] + 1, ids.length - 1));
  const lanes = links.flatMap(([a, b], i) => Array.from({ length: Math.max(0, col[b] - col[a] - 1) }, (_, k) => ({ lane: i, col: col[a] + 1 + k, from: a })));
  const cols = [];
  for (const i of ids) (cols[col[i]] ??= []).push({ id: i, n: nodes[i], s: sizeOf(nodes[i]) });
  for (const l of lanes) (cols[l.col] ??= []).push({ ...l, s: [0, 24] });
  const mid = {}, all = cols.filter(Boolean), tall = c => c.reduce((s, k) => s + k.s[1] + gap * 0.6, -gap * 0.6), most = Math.max(...all.map(tall));
  let x = 0;
  for (const c of all) {
    // As near as can be to what they come from, which keeps lines from crossing.
    const want = k => { const from = k.id ? links.filter(l => l[1] === k.id).map(l => mid[l[0]]) : [mid[k.from]]; return from.length ? from.reduce((a, b) => a + b, 0) / from.length : 0; };
    if (x) c.sort((a, b) => want(a) - want(b));
    let y = (most - tall(c)) / 2; const w = Math.max(...c.map(k => k.s[0]));
    for (const k of c) { if (k.id) { k.n.x = x; k.n.y = y; mid[k.id] = y + k.s[1] / 2; } else (mid["lane" + k.lane] ??= []).push([x, x + w, y + 12]); y += k.s[1] + gap * 0.6; }
    x += w + gap * 1.6;
  }
  const box = keep(group(props, Object.values(nodes)), { w: x - gap * 1.6, h: most });
  const lines = links.map(([a, b, how = {}], i) => {
    const via = mid["lane" + i]; if (!via) return link(nodes[a], nodes[b], box, how);
    const n = link(nodes[a], nodes[b], box, how), [aw, ah] = sizeOf(nodes[a]); let p = [nodes[a].x + aw, nodes[a].y + ah / 2], d = "M" + p;
    for (const [l, r, y] of [...via, [nodes[b].x, null, nodes[b].y + sizeOf(nodes[b])[1] / 2]]) { const m = (l - p[0]) / 2; d += "C" + [p[0] + m, p[1], l - m, y, l, y]; if (r) d += "L" + [r, y]; p = [r ?? l, y]; }
    for (const k of n.children) k.d = d;
    return n;
  });
  box.children.unshift(...lines);
  return box;
}
