// The space of a folder as blocks inside blocks, each as large as what it holds: e2d disk.js [FOLDER or a saved export of ncdu]
const INK = "#f1eaff", DIM = "#a99bc9", PURPLE = "#a870ff", BLUE = "#00b0ff", PINK = "#ff5e87", RED = "#ff3b4e", GROUND = "#0d0718", PANEL = "#150c26";
// Quiet hues that keep clear of amber, green and red, and dark enough for light letters. They differ in lightness too, for who sees hues less well.
const KINDS = { code: "#0f6eb4", text: "#69667f", media: "#64187c", archive: "#6856cd", data: "#0f4b6c", built: "#16248a", other: "#322a42" };
const LIGHT = { code: "#4aa8ff", text: "#d3d0e0", media: "#d25be8", archive: "#8a63ff", data: "#2f86ad", built: "#3a48c8", other: "#77708a" };   // for a thin line and a small square
const BIG = 28, BODY = 24, SMALL = 21, ROW = 40, HEAD = 32, GLIDE = 200;
const source = args[0] ?? ".";

let root, cur, picked, all = [], problem = "", busy = false, since = 0;   // picked is a box of the map, or a child in the list that has none
let clock, map, spots = [], find = null, showPath = false, M = {};

// ---- words
const units = ["B", "KiB", "MiB", "GiB", "TiB", "PiB"];
function size(n) { let u = 0; while (n >= 1023.5 && u < 5) { n /= 1024; u++; } return (u ? n.toFixed(n < 99.95 ? 1 : 0) : n) + " " + units[u]; }
const count = n => String(n).replace(/\B(?=(\d{3})+$)/g, ",");
const files = n => count(n) + (n === 1 ? " file" : " files");
const share = (n, of) => { const p = of ? 100 * n / of : 0; return (p > 0 && p < 0.1 ? "under 0.1" : p < 99.95 ? p.toFixed(1) : "100") + "%"; };
// What would break a line, turn the text round or is half a character is written out, so no name can pass for another. What joins letters or emoji stays.
const HIDDEN = /[\x00-\x1f\x7f-\x9f\u{200b}-\u{200f}\u{2028}-\u{202e}\u{2066}-\u{2069}\u{feff}\u{d800}-\u{dfff}]/gu;
const code = (c, i, s) => { const n = c.codePointAt(0); if ((n === 0x200c || n === 0x200d) && s.charCodeAt(i - 1) > 127 && s.charCodeAt(i + 1) > 127) return c; return n === 10 ? "\\n" : n === 9 ? "\\t" : n >= 0xdc80 && n < 0xdd00 ? "\\x" + (n - 0xdc00).toString(16) : n < 256 ? "\\x" + n.toString(16).padStart(2, "0") : "\\u{" + n.toString(16) + "}"; };
const clean = s => s.replace(HIDDEN, code);
const path = n => n.up ? path(n.up).replace(/\/$/, "") + "/" + n.n : n.n;
const name = n => { const s = clean(n.up ? n.n : n.n.replace(/(.)\/+$/, "$1").split("/").pop() || n.n); return s.trim() ? s : '"' + s + '"'; };
// As a shell takes it, since it is there to be used in one. All shells know bytes, and not all of them characters by number.
const bytes = c => { const n = c.codePointAt(0); return (n >= 0xd800 && n < 0xe000 ? "%" + (n & 255).toString(16) : encodeURIComponent(c)).replace(/%/g, "\\x"); };
const quoted = s => s.search(HIDDEN) >= 0 ? "$'" + s.replace(/[\\']/g, "\\$&").replace(HIDDEN, bytes) + "'" : /^[\w\/.,:@%+=-]+$/.test(s) ? s : "'" + s.replace(/'/g, "'\\''") + "'";

// ---- data
async function scan() {
  if (busy) return;
  busy = true; problem = ""; since = Date.now();
  // Only the number changes, or the ring would begin anew each second.
  const tick = setInterval(() => { if (root) chrome(); else clock.text = "Scanning, " + Math.round((Date.now() - since) / 1000) + " s"; }, 1000);
  draw();
  let had;
  try {
    const out = await run({ limit: 7200000 }, "sh", "-c", 'if [ -f "$2" ]; then exec python3 "$1" - < "$2"; else exec python3 "$1" "$2"; fi', "sh", here + "/scan.py", source);
    const keep = cur ? trail(cur).map(n => n.n) : [];
    had = picked?.node && path(picked.node);
    root = JSON.parse(out).tree; all = [];
    prepare(root);
    all.sort((a, b) => b.s - a.s);
    cur = root;
    for (const n of keep.slice(1)) { const next = cur.c.find(k => k.d && k.n === n); if (!next) break; cur = next; }
  } catch (e) { problem = String(e.message ?? e).replace(/^sh failed \([^)]*\): /, "").replace(/^scan.py: /, ""); }
  clearInterval(tick); busy = false;
  const same = root && had && all.find(n => had.endsWith(n.n) && path(n) === had);
  picked = same ? { node: same, s: same.s, folder: same.up } : null;
  draw();
}
// Gives each node the one above it.
function prepare(n, up) { n.up = up; all.push(n); for (const k of n.c ?? []) prepare(k, n); }
const trail = n => n ? [...trail(n.up), n] : [];

// ---- the map
// Squarified (Bruls, Huizing, van Wijk): a row takes the next one as long as that makes its blocks more square.
function squarify(items, x, y, w, h) {
  let left = items.reduce((a, i) => a + i.s, 0);
  for (let i = 0; i < items.length;) {
    const side = Math.min(w, h), per = w * h / left; let sum = 0, worst = Infinity, j = i;
    for (; j < items.length; j++) {
      const thick = (sum + items[j].s) * per / side, off = s => { const long = s * per / thick; return Math.max(long / thick, thick / long); };
      const now = Math.max(off(items[i].s), off(items[j].s));
      if (now > worst) break;
      worst = now; sum += items[j].s;
    }
    const thick = j === items.length ? Math.max(w, h) : sum * per / side;
    let at = 0;
    for (; i < j; i++) {
      const long = items[i].s / sum * side;
      Object.assign(items[i], w >= h ? { x, y: y + at, w: thick, h: long } : { x: x + at, y, w: long, h: thick });
      at += long;
    }
    left -= sum;
    if (w >= h) { x += thick; w -= thick; } else { y += thick; h -= thick; }
  }
  return items;
}
const label = (s, x, y, w, more) => text({ x, y, text: s, width: w, maxLines: 1, fontSize: SMALL, fill: INK, ...more });

function build(folder) {
  const g = group({}), boxes = [];
  const inside = (n, x, y, w, h, depth, up) => {
    const per = w * h / n.s, items = [];
    let rest = n.r[0] + n.o, small = n.r[1];
    for (const k of n.c) if (k.s * per >= 200) items.push({ node: k, s: k.s }); else { rest += k.s; small += k.f; }
    if (rest * per >= 40) items.push({ rest: small, s: rest });
    items.sort((a, b) => b.s - a.s);
    for (const b of squarify(items, x, y, w, h)) {
      // Whole pixels, and two of them between any two blocks.
      const l = Math.round(b.x), t = Math.round(b.y);
      Object.assign(b, { x: l, y: t, w: Math.max(2, Math.round(b.x + b.w) - l - 2), h: Math.max(2, Math.round(b.y + b.h) - t - 2), depth, up, folder: n });
      boxes.push(b); block(b);
    }
  };
  const block = b => {
    const { x, y, w, h, node } = b, open = node?.d && node.s && w >= 96 && h >= 88 && b.depth < 6;
    const c = KINDS[node?.k] ?? "#2a1f42";
    if (open) {
      g.add(rect({ x, y, width: w, height: h, radius: 6, fill: ["#1c1132", "#22153c", "#291a47", "#301f52", "#37245c"][b.depth - 1] ?? "#37245c", stroke: "#4a3372", strokeWidth: 1 }));
      title(name(node), node.s, x + 9, y + 2, w - 18);
      return inside(node, x + 5, y + HEAD, w - 8, h - HEAD - 3, b.depth + 1, b);
    }
    g.add(rect({ x, y, width: w, height: h, radius: Math.min(5, w / 4, h / 4), fill: c, ...(node ? {} : { stroke: "#5a4685", strokeWidth: 1 }) }));
    if (w < 84 || h < 32) return;
    const words = node ? name(node) + (node.d ? "/" : "") : !b.rest ? "folders only" : count(b.rest) + (textWidth(count(b.rest) + " smaller", SMALL) > w - 14 ? "" : " smaller");
    const y0 = y + Math.max(0, Math.min(6, (h - 28) / 2));
    g.add(label(words, x + 8, y0, w - 14));
    if (h >= 66 && textWidth(size(b.s), SMALL) <= w - 14) g.add(label(size(b.s), x + 8, y0 + 27, w - 14, { fill: "#d3c6ef" }));
  };
  const title = (s, n, x, y, w) => {
    const right = size(n), rw = textWidth(right, SMALL) + 2, left = w - rw - 12, room = left >= 60 && (textWidth(s, SMALL, 600) <= left || textWidth(s, SMALL, 600) > w);
    g.add(label(s, x, y, room ? w - rw - 12 : w, { fontWeight: 600 }));
    if (room) g.add(text({ x: x + w - rw, y, text: right, fontSize: SMALL, fill: DIM }));
  };
  if (folder.s > 0) inside(folder, 0, 0, M.w + 2, M.h + 2, 1, null);
  return { g, boxes, folder };
}
// Where a folder is on a map, or the nearest one above it that is there.
const placeOf = (m, n) => { for (; n; n = n.up) { const b = m.boxes.find(b => b.node === n); if (b) return b; } };

let still = null;
function glide(f) {
  still?.();
  let k = 0; f(0);
  // The first step after a rest can be a long one.
  still = onFrame((t, dt) => { k = Math.min(1, k + Math.min(dt, 0.04) * 1000 / GLIDE); if (k === 1) { still(); still = null; } f(1 - (1 - k) ** 3); });
}
function go(to, pick) {
  if (!to || busy && !root) return;
  if (to === cur) { if (pick) choose(pick); return; }
  const from = map, was = cur, deeper = trail(to).includes(was);
  cur = to; map = build(cur);
  picked = map.boxes.find(b => b.node === (pick ?? was)) ?? placeOf(map, pick ?? was) ?? map.boxes[0];
  if (pick && picked?.node !== pick) picked = { node: pick, s: pick.s, folder: pick.up };
  // A very thin block would have to grow so much that the map round it lies beyond the 100,000 that the engine takes. The way then begins at a wider place round it.
  const box = deeper ? placeOf(from, to) : placeOf(map, was), least = all => all * all / (90000 + all);
  const wider = (at, size, all) => { const s = Math.max(size, least(all)); return [Math.max(0, Math.min(all - s, at + (size - s) / 2)), s]; };
  const [x, w] = box ? wider(box.x, box.w, M.w) : [], [y, h] = box ? wider(box.y, box.h, M.h) : [], small = box && { x, y, w, h };
  empty(field);
  const [inner, outer] = deeper ? [map.g, from.g] : [from.g, map.g];
  field.add(outer); field.add(inner);
  glide(e => {
    // One map lies in a block of the other. That block grows until it fills the view, or goes back into its place.
    if (small) {
      const k = deeper ? e : 1 - e, at = i => small["xywh"[i]] * (1 - k) + [0, 0, M.w, M.h][i] * k, sx = at(2) / small.w, sy = at(3) / small.h;
      inner.set({ x: at(0), y: at(1), scale: [at(2) / M.w, at(3) / M.h] });
      outer.set({ x: at(0) - small.x * sx, y: at(1) - small.y * sy, scale: [sx, sy] });
    }
    // Only the one on top fades, or both would be dark half way.
    inner.alpha = deeper ? e : 1 - e;
    if (e === 1) from.g.remove();
  });
  chrome(); light(true);
}

// ---- the page
const field = group({}), ring = rect({ id: "ring", radius: 6, stroke: INK, strokeWidth: 3, glow: { size: 10, color: PINK, strength: 0.5 } });
const view = stage.add(group({ clip: true }, [field, ring])), ui = stage.add(group({})), info = stage.add(group({}));
let over = null, overSpots = [];
const empty = g => (g.children ?? []).slice().forEach(n => n.remove());
stage.background = GROUND;

const HINTS = [["Enter", "in", () => enter(picked)], ["Esc", "out", () => out()], ["arrows", "move"], ["/", "find", () => { find = { q: "", at: 0 }; overlay(true); }], ["c", "path", () => { showPath = !!picked; overlay(true); }], ["r", "scan again", scan], ["f", "all", () => go(root)], ["q", "end", () => quit(0)]];
// Puts things one after the other and into the next line where one is full. Gives their places and the height of all.
function flow(widths, room, gap, line) {
  let x = 0, y = 0;
  const at = widths.map(w => { if (x && x + w > room) { x = 0; y += line; } const p = [x, y]; x += w + gap; return p; });
  return [at, y + line];
}
const hintWidths = () => HINTS.map(([k, s]) => textWidth(k, SMALL, 600) + textWidth(s, SMALL) + 10);
const kindWidths = () => Object.keys(KINDS).map(k => 26 + textWidth(k, SMALL));

function layout() {
  const W = stage.width = screen.width, H = stage.height = screen.height, P = W < 1000 ? 18 : 28, top = 66, wide = W >= 1500 && H >= 440;
  const foot = flow(hintWidths(), W - 2 * P, 30, 32)[1] + 14, bottom = H - foot;
  M = { W, H, P, wide, x: P, y: top, bottom };
  if (wide) {
    const w = Math.max(440, Math.min(660, Math.round(W * 0.25))), x = W - P - w, legend = Math.ceil(7 / 3) * 32;
    M.w = x - 24 - P; M.h = bottom - top - 6;
    M.info = { x, y: top, w, h: 250, lines: 3 };
    M.legend = { x, y: bottom - legend, w };
    M.list = { x, y: top + 250 + 14, w, cols: 1, rows: Math.max(0, Math.min(10, Math.floor((M.legend.y - 14 - top - 250 - 14 - 40) / ROW))) };
  } else {
    const w = W - 2 * P, cols = W >= 900 ? 2 : 1, legend = H < 480 ? 0 : flow(kindWidths(), w, 24, 30)[1] + 8, words = H < 330 ? 0 : 124, room = bottom - top - legend - words;
    const rows = Math.max(0, Math.min(10 / cols, Math.floor((room - Math.max(300, room * 0.55) - 48) / ROW)));
    const list = rows ? 48 + rows * ROW : 0;
    M.w = w; M.h = Math.max(60, room - list);
    M.legend = legend && { x: P, y: top + M.h + 10, w };
    M.info = words && { x: P, y: top + M.h + 10 + legend, w, h: 108, lines: 2 };
    M.list = { x: P, y: top + M.h + legend + 128, w, cols, rows };
  }
}

function chrome() {
  const { W, P, wide, bottom } = M, kids = [], add = n => (kids.push(n), n);
  spots = [];
  const spot = (x, y, w, h, act, node) => spots.push({ x, y, w, h, act, node });
  // At the right what the folder has, at the left the way to it, of which the end counts most.
  const news = busy ? ["scanning, " + Math.round((Date.now() - since) / 1000) + " s", DIM] : problem ? ["the scan failed", RED] : null;
  let right = W - P;
  if (root) {
    for (const [s, fill] of [[size(cur.s), INK], W >= 900 && [files(cur.f), DIM], cur.e && (W >= 900 || !news) && [count(cur.e) + " not readable", RED], news].filter(Boolean).reverse()) {
      right -= textWidth(s, BODY); add(text({ x: right, y: 20, text: s, fontSize: BODY, fill })); right -= 24;
    }
    const way = trail(cur), room = right - P;
    let x = 0, first = way.length - 1;
    const wide = n => Math.min(textWidth(name(n), BIG, 600) + 2, n === cur ? room - 40 : 320) + 34;
    for (let sum = wide(cur); first > 0 && sum + wide(way[first - 1]) + (first > 1 ? 50 : 0) <= room + 34; first--) sum += wide(way[first - 1]);
    if (first > 0) way.splice(0, first, { more: way[first - 1] });
    for (const n of way) {
      const s = n.more ? "…" : name(n), w = n.more ? 24 : wide(n) - 34, last = n === cur;
      add(text({ x: P + x, y: 16, text: s, width: w, maxLines: 1, fontSize: BIG, fontWeight: 600, fill: last ? INK : PURPLE }));
      if (!last) { spot(P + x - 6, 8, w + 12, 50, () => go(n.more ?? n)); add(text({ x: P + x + w + 10, y: 16, text: "›", fontSize: BIG, fill: DIM })); }
      x += w + 34;
    }
  }
  const [ats] = flow(hintWidths(), W - 2 * P, 30, 32);
  HINTS.forEach(([k, s, act], i) => {
    if (!root && (busy || k !== "r")) return;
    const x = P + (root ? ats[i][0] : 0), y = bottom + 10 + (root ? ats[i][1] : 0), kw = textWidth(k, SMALL, 600);
    add(text({ x, y, text: k, fontSize: SMALL, fontWeight: 600, fill: PURPLE })); add(text({ x: x + kw + 8, y, text: s, fontSize: SMALL, fill: DIM }));
    if (act) spot(x - 8, y - 4, hintWidths()[i] + 16, 34, act);
  });
  if (root && M.legend) {
    const L = M.legend, l = wide ? Object.keys(KINDS).map((_, i) => [i % 3 * L.w / 3, Math.floor(i / 3) * 32]) : flow(kindWidths(), L.w, 24, 30)[0];
    Object.keys(KINDS).forEach((k, i) => { add(rect({ x: L.x + l[i][0], y: L.y + l[i][1] + 6, width: 16, height: 16, radius: 4, fill: LIGHT[k] })); add(text({ x: L.x + l[i][0] + 25, y: L.y + l[i][1], text: k, fontSize: SMALL, fill: DIM })); });
  }
  if (root) {
    const { x, y, w, cols, rows } = M.list, cw = (w - (cols - 1) * 24) / cols;
    if (rows) add(text({ x, y: y + 4, text: "Largest in " + name(cur), width: w, maxLines: 1, fontSize: BODY, fontWeight: 600, fill: INK }));
    cur.c.slice(0, rows * cols).forEach((n, i) => {
      const rx = x + Math.floor(i / rows) * (cw + 24), ry = y + 42 + i % rows * ROW, s = size(n.s), sw = textWidth(s, SMALL);
      add(rect({ x: rx, y: ry, width: cw, height: ROW - 5, radius: 6, fill: PANEL }));
      add(rect({ x: rx + 10, y: ry + ROW - 10, width: Math.max(2, (cw - 20) * n.s / (cur.s || 1)), height: 3, radius: 1.5, fill: LIGHT[n.k] }));
      add(label(name(n) + (n.d ? "/" : ""), rx + 10, ry, cw - sw - 34)); add(text({ x: rx + cw - sw - 10, y: ry, text: s, fontSize: SMALL, fill: INK }));
      spot(rx, ry, cw, ROW, () => enter({ node: n, folder: cur }), n);
      n.row = { x: rx, y: ry, w: cw };
    });
  }
  empty(ui); kids.forEach(n => ui.add(n));
  if (!root || !cur.s) middle();
}
// What stands in the middle when there is no map.
function middle() {
  const w = Math.min(900, M.W - 2 * M.P), x = M.wide && root ? M.x + M.w / 2 : M.W / 2, y = root ? M.y + M.h / 2 - 40 : M.H * 0.42;
  const say = (dy, s, o) => ui.add(text({ x: x - w / 2, y: y + dy, width: w, align: "center", text: s, fontSize: BODY, fill: DIM, maxLines: 3, ...o }));
  if (root) { say(0, cur.e ? "What is in here could not be read" : "Nothing in here takes space", { fontSize: BIG, fill: INK }); say(46, files(cur.f)); return; }
  if (problem) { ui.add(circle({ x, y: y - 50, r: 12, fill: RED })); say(0, "This could not be scanned", { fontSize: BIG, fill: INK }); say(46, clean(problem)); return; }
  ui.add(circle({ x, y: y - 70, r: 34, stroke: "#2a1a48", strokeWidth: 6 }));
  ui.add(circle({ x, y: y - 70, r: 34, stroke: PINK, strokeWidth: 6, dash: [60, 154], animate: { rotation: { from: 0, to: 360, duration: 1400, repeat: true, ease: "linear" } } }));
  clock = say(0, "Scanning, " + Math.round((Date.now() - since) / 1000) + " s", { fontSize: BIG, fill: INK }); say(46, clean(source));
}

// A path that is too long loses its beginning, since its end is what tells it from others.
function tail(s, w, lines, fontSize) {
  const fits = t => textHeight(t, fontSize, w) < (lines + 0.5) * fontSize * 1.3;
  if (fits(s)) return s;
  const c = [...s]; let a = 0, b = c.length;
  while (b - a > 1) { const m = a + b >> 1; if (fits("…" + c.slice(m).join(""))) b = m; else a = m; }
  return "…" + c.slice(b).join("");
}
// The line round what is picked, and what is said of it. The line glides, or comes up with a new map.
function light(anew) {
  const b = picked && (picked.w ? picked : placeOf(map, picked.node));
  empty(info);
  ring.visible = !!b;
  if (b) {
    const to = { x: b.x + 3, y: b.y + 3, width: b.w + 2, height: b.h + 2 };
    // At once, which also ends a glide that is under way and would lead back to the old map.
    if (anew || !ring.width) { ring.to(to, 0); ring.alpha = 0; ring.to({ alpha: 1 }, GLIDE, "ease-out"); } else ring.to(to, GLIDE, "ease-out");
  }
  if (!picked || !M.info) return;
  const { x, y, w, h, lines } = M.info, n = picked.node, put = (s, dy, o) => info.add(text({ x: x + 16, y: y + dy, width: w - 32, maxLines: 1, text: s, fontSize: BODY, fill: DIM, ...o }));
  const what = n ? n.d ? files(n.f) + (n.b ? ", " + share(n.b, n.s) + " " + n.k : "") : n.k + " file" : picked.rest ? files(picked.rest) + ", each too small to show" : "what the folders themselves take";
  const part = share(picked.s, cur.s) + " of " + name(cur), where = clean(path(n ?? picked.folder)) + (n && !n.d ? "" : "/");
  info.add(rect({ x, y, width: w, height: h, radius: 10, fill: PANEL, stroke: "#2f2050", strokeWidth: 1 }));
  const shown = tail(where.replace("//", "/"), w - 32, lines, BODY), th = textHeight(shown, BODY, w - 32);
  if (M.wide) { put(size(picked.s), 10, { fontSize: 38, fontWeight: 600, fill: INK }); put(part, 64); put(what, 96); put(shown, 136, { maxLines: lines, fill: INK }); }
  else {
    const facts = [size(picked.s), part, what].join("  ·  "), top = (h - th - 36) / 2; put(shown, top, { maxLines: lines, fill: INK }); put(textWidth(facts, BODY) > w - 32 ? facts.replace(/, [^,]*[a-z]$/, "") : facts, top + th + 4);
  }
  let row = n; while (row && row.up !== cur) row = row.up;
  if (row?.row && cur.c.indexOf(row) < M.list.rows * M.list.cols) info.add(rect({ x: row.row.x, y: row.row.y, width: row.row.w, height: ROW - 5, radius: 6, stroke: INK, strokeWidth: 2 }));
}
function draw() {
  still?.(); still = null;
  layout();
  view.set({ x: M.x - 4, y: M.y - 4, width: M.w + 8, height: M.h + 8 }); field.set({ x: 4, y: 4 });
  empty(field);
  if (root) {
    map = build(cur); field.add(map.g);
    const old = picked;
    picked = old && (map.boxes.find(b => old.node ? b.node === old.node : !b.node && b.folder === old.folder) ?? (old.node && { node: old.node, s: old.s, folder: old.folder })) || map.boxes[0];
  }
  showPath &&= !!picked;   // a new scan can have nothing in it
  chrome(); light(true); overlay();
}

// ---- find a name, and show a path
function overlay(fresh) {
  if (over) { over.remove(); over = null; }
  if (!find && !showPath) return;
  const { W, H } = M, w = Math.min(1000, W - 40), x = (W - w) / 2, kids = [];
  let h;
  over = stage.add(group({}, [rect({ width: W, height: H, fill: "#0d0718", alpha: 0.72 })]));
  overSpots = [];
  if (showPath) {
    const s = quoted(path(picked.node ?? picked.folder)), lines = Math.max(1, Math.floor((H - 260) / (BODY * 1.3))), t = tail(s, w - 56, lines, BODY);
    const th = textHeight(t, BODY, w - 56);
    h = th + 118;
    kids.push(text({ x: 28, y: 22, text: "The path, as a shell takes it", fontSize: SMALL, fill: DIM }), text({ x: 28, y: 62, text: t, width: w - 56, fontSize: BODY, fill: INK }), text({ x: 28, y: 72 + th, text: "any key closes", fontSize: SMALL, fill: DIM }));
  } else {
    const plain = s => s.toLowerCase().normalize("NFC"), q = plain(find.q), hits = q ? all.filter(n => n.up && plain(name(n)).includes(q)) : [], rows = Math.max(1, Math.min(8, Math.floor((H - 260) / 70)));
    find.at = Math.max(0, Math.min(find.at, hits.length - 1));
    // Rows move only when the picked one would be out of sight, so that the pointer keeps the row it is on.
    const first = find.top = Math.max(0, Math.min(Math.max(find.at - rows + 1, Math.min(find.at, find.top ?? 0)), hits.length - rows)), shown = hits.slice(first, first + rows);
    find.hits = hits;
    h = 76 + (shown.length ? shown.length * 70 : 0) + 48;
    const typed = tail(clean(find.q), w - 90, 1, BIG), tw = textWidth(typed.replace(/ $/, "\u{a0}"), BIG);
    kids.push(text({ x: 28, y: 20, text: typed || "a name, or a part of it", fontSize: BIG, fill: typed ? INK : "#8274a3" }), rect({ x: 28 + (typed ? tw + 3 : -6), y: 20, width: 3, height: 36, fill: PINK }), rect({ x: 28, y: 64, width: w - 56, height: 2, fill: PURPLE }));
    shown.forEach((n, i) => {
      const y = 76 + i * 70, s = size(n.s), sw = textWidth(s, BODY), at = first + i === find.at;
      if (at) kids.push(rect({ x: 14, y, width: w - 28, height: 66, radius: 8, fill: "#2f1d55" }));
      kids.push(rect({ x: 28, y: y + 14, width: 16, height: 16, radius: 4, fill: LIGHT[n.k] }), text({ x: 56, y: y + 5, width: w - sw - 112, maxLines: 1, text: name(n) + (n.d ? "/" : ""), fontSize: BODY, fill: INK }), text({ x: w - 28 - sw, y: y + 5, text: s, fontSize: BODY, fill: INK }),
        text({ x: 56, y: y + 36, text: tail(clean(path(n.up)), w - 90, 1, SMALL), fontSize: SMALL, fill: DIM }));
      overSpots.push({ x: x + 14, y: 90 + y, w: w - 28, h: 70, act: () => found(n), hover: () => { if (find.at !== first + i) { find.at = first + i; overlay(); } } });
    });
    const say = !q ? "Enter goes there, Esc closes" : !hits.length ? "nothing of that name among the " + count(all.length) + " largest" : count(find.at + 1) + " of " + count(hits.length) + (W >= 900 ? "   Tab or arrows: next   Enter: go there" : "");
    kids.push(text({ x: 28, y: h - 38, text: say, fontSize: SMALL, fill: DIM }));
  }
  const y = find ? 90 : Math.max(40, (H - h) / 2 - 40);
  overSpots.unshift({ x, y, w, h });
  const card = over.add(group({ x, y }, [rect({ width: w, height: h, radius: 16, fill: "#1a0f30", stroke: PURPLE, strokeWidth: 2, glow: { size: 30, color: PURPLE, strength: 0.5 } }), ...kids]));
  if (fresh) { over.alpha = 0; over.to({ alpha: 1 }, GLIDE, "ease-out"); card.y = y - 24; card.to({ y }, GLIDE, "ease-out"); }
}
function close() { const o = over; find = null; showPath = false; over = null; o?.to({ alpha: 0 }, GLIDE, "ease-out").then(() => o.remove()); }
function found(n) { close(); if (n) go(n.up, n); }

// ---- the hand
function choose(n) { picked = map.boxes.find(b => b.node === n) ?? { node: n, s: n.s, folder: n.up }; light(); }
// A file leads to the folder that it is in.
function enter(b) { if (!b) return; if (b.node?.d) go(b.node); else if (b.folder !== cur) go(b.folder, b.node); }
function out() { if (cur?.up) go(cur.up); }
// The next block of the same level, or a whole one of a higher level, that begins where this one ends and lies most beside it.
function step(dx, dy) {
  const a = picked && (picked.w ? picked : placeOf(map, picked.node));
  // What has no block has no neighbour either, so an arrow begins at the largest.
  if (!a) { if (map.boxes[0]) { picked = map.boxes[0]; light(); } return; }
  let best, least = Infinity;
  for (const b of map.boxes) {
    if (b === a || !(b.depth === a.depth || b.depth < a.depth && !map.boxes.some(k => k.up === b))) continue;
    const away = dx > 0 ? b.x - a.x - a.w : dx < 0 ? a.x - b.x - b.w : dy > 0 ? b.y - a.y - a.h : a.y - b.y - b.h;
    const aside = dx ? Math.max(b.y - a.y - a.h, a.y - b.y - b.h) : Math.max(b.x - a.x - a.w, a.x - b.x - b.w);
    if (away < 0 || aside >= 0) continue;
    const off = dx ? Math.abs(b.y + b.h / 2 - a.y - a.h / 2) : Math.abs(b.x + b.w / 2 - a.x - a.w / 2), cost = away * 4 + off;
    if (cost < least) { least = cost; best = b; }
  }
  if (best) { picked = best; light(); }
}
const within = (s, x, y) => x >= s.x && y >= s.y && x < s.x + s.w && y < s.y + s.h;
const under = e => map && within(M, e.x, e.y) ? map.boxes.findLast(b => within(b, e.x - M.x, e.y - M.y)) : null;
on("pointermove", e => {
  if (over) return overSpots.findLast(s => within(s, e.x, e.y))?.hover?.();
  const b = under(e), s = spots.findLast(s => s.node && within(s, e.x, e.y));
  if (b && b !== picked) { picked = b; light(); } else if (s && s.node !== picked?.node) choose(s.node);
});
on("click", e => {
  if (over) { const s = overSpots.findLast(s => within(s, e.x, e.y)); if (!s || showPath) close(); else s.act?.(); return; }
  const s = spots.findLast(s => within(s, e.x, e.y));
  if (s) s.act(); else enter(under(e));
});
on("wheel", e => { if (find) { find.at += Math.sign(e.deltaY); overlay(); } });
const MOVES = { ArrowLeft: [-1, 0], h: [-1, 0], ArrowDown: [0, 1], j: [0, 1], ArrowUp: [0, -1], k: [0, -1], ArrowRight: [1, 0], l: [1, 0] };
on("key", ({ key }) => {
  if (key === "Space") key = " ";
  if (showPath) return close();
  if (find) {
    if (key === "Escape") return close();
    if (key === "Enter") return found(find.hits[find.at]);
    if (key === "Tab" || key === "ArrowDown") find.at = key === "Tab" && find.at === find.hits.length - 1 ? 0 : find.at + 1;
    else if (key === "ArrowUp") find.at--;
    else if (key === "Backspace") find = { q: [...find.q].slice(0, -1).join(""), at: 0 };
    else if ([...key].length === 1) find = { q: find.q + key, at: 0 };
    return overlay();
  }
  key = { F: "f", Q: "q" }[key] ?? key;
  if (key === "r") return scan();
  if (key === "q") return quit(0);
  if (!root) return;
  if (MOVES[key]) step(...MOVES[key]);
  else if (key === "Enter") enter(picked);
  else if (key === "Escape" || key === "Backspace") out();
  else HINTS.find(h => h[0] === key)?.[2]();
});
on("resize", draw);
scan();
