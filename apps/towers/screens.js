// What is round a game: the choice of a level, the table of names, and a question.
const home = stage.add(group({ id: "home" }));
let view = "start", lane = 0, asking = null, mark = -1, ended = null, scroll = 0, rows = null, seek = false, shown = 0;
const begun = () => g.wave > 0 || g.towers.length > 0;
const underWay = () => opened && !g.over && begun() ? snap() : kept.game;
const openLevel = i => i === 0 || !!(kept.best[i - 1] && kept.best[i - 1].won);
const HOMEKEYS = {
  start: { ArrowLeft: () => stepLane(-1), ArrowRight: () => stepLane(1), ArrowUp: () => stepLane(-1), ArrowDown: () => stepLane(1), Enter: () => want(lane), Space: () => want(lane), 1: () => want(0), 2: () => want(1), 3: () => want(2), c: () => goOn(), b: () => { mark = -1; ended = null; scroll = 0; go("table"); }, q: () => quit(0) },
  table: { ArrowUp: () => scrollBy(-1), ArrowDown: () => scrollBy(1), PageUp: () => scrollBy(-rows.seen), PageDown: () => scrollBy(rows.seen), Home: () => scrollBy(-1000), End: () => scrollBy(1000), m: () => go("start"), Backspace: () => go("start"),
    r: () => ended && play(ended.level), n: () => ended && ended.level < 2 && openLevel(ended.level + 1) && play(ended.level + 1), q: () => quit(0) },
};
function go(to) { view = to; hot = null; asking = null; seek = to === "table"; layout(); if (to !== "game") { home.alpha = 0; home.to({ alpha: 1 }, 200, "ease-out"); } }
function stepLane(n) { lane = Math.max(0, Math.min(2, lane + n)); layout(); }
function want(i) {
  lane = i;
  if (!openLevel(i)) return layout();
  if (!underWay()) return play(i);
  asking = { title: "Begin a new game?", says: "The game that you began ends with it.", yes: () => play(i) }; layout();
}
function goOn() {
  if (!underWay()) return;
  if (!(opened && !g.over && begun())) { restore(kept.game); fresh(); opened = true; }
  // Nobody is thrown into a wave: it begins with a key.
  paused = g.wave > 0; go("game");
}
function homeKey(key) {
  if (asking) { const a = asking; if (key === "Enter" || key === "y") { asking = null; a.yes(); } else if (key === "Backspace" || key === "n") { asking = null; layout(); } }
  else if (HOMEKEYS[view][key]) HOMEKEYS[view][key]();
}

function buildHome(w, h) {
  for (const c of [...home.children]) c.remove();
  buttons = {}; put = {}; rows = null;
  (view === "table" ? buildTable : buildStart)(w, h);
  if (asking) buildAsk(w, h);
  paint();
}
function paint() { for (const id in buttons) { const d = buttons[id].data; state(buttons[id], d.off, d.on, d.color); } }
// A button with a key, a word and nothing else.
function wordButton(parent, id, x, y, w, key, says, does) {
  const u = n => n * k, b = button(parent, id, x, y, w, u(50), does), kw = cap(b, u(10), u(11), key);
  b.add(text({ x: u(22) + kw, y: u(11), text: says, fontSize: u(22), fontWeight: 700, fill: INK, width: w - kw - u(32), maxLines: 1 }));
  return b;
}
const say = (parent, x, y, size, says, more) => parent.add(text({ x, y, text: says, fontSize: size * k, fill: INK, ...more }));

function buildStart(w, h) {
  const u = n => n * k, pad = u(14), W = Math.min(w - 2 * pad, u(1400)), row = w >= u(900), o = underWay();
  const cw = row ? (W - 2 * pad) / 3 : Math.min(W, u(440), ((h - u(330)) / 3 - u(174)) / 0.7), iw = cw - 2 * pad, ch = iw * 0.7 + u(174);
  const below = o && !row ? u(128) : u(64), high = u(96) + (row ? ch : 3 * ch + 2 * pad) + pad + below + u(40), x0 = (w - W) / 2;
  let y = Math.max(pad, (h - high) / 2);
  say(home, x0, y, 54, "Towers", { fontWeight: 800, glow: { size: u(20), color: "#a870ff", strength: 0.35 } });
  if (row) say(home, x0 + u(210), y + u(31), 20, "Hold the core for 12 waves.", { fill: DIM });
  y += u(96);
  LEVELS.forEach((l, i) => {
    const b = button(home, "level" + (i + 1), row ? x0 + i * (cw + pad) : (w - cw) / 2, row ? y : y + i * (ch + pad), cw, ch, () => want(i)), t = iw / COLS, best = kept.best[i], open = openLevel(i);
    Object.assign(b.data, { off: !open, on: lane === i, color: "#a870ff" });
    const X2 = x => pad + (x + 0.5) * t, Y2 = v => pad + (v + 0.5) * t, small = b.add(group({ x: pad, y: pad, width: iw, height: iw * 0.7, clip: true })).add(group({ x: -pad, y: -pad }));
    small.add(rect({ x: pad, y: pad, width: iw, height: iw * 0.7, fill: "#120a22" }));
    const d = l.roads.map(r => r.map(([x, v], j) => (j ? "L" : "M") + X2(x) + " " + Y2(v)).join("")).join("");
    small.add(path({ d, stroke: "#6d3bb0", strokeWidth: t * 0.95, fill: "none" })); small.add(path({ d, stroke: "#2a1650", strokeWidth: t * 0.6, fill: "none" }));
    const [cx, cy] = l.roads[0][l.roads[0].length - 1];
    small.add(circle({ x: X2(cx), y: Y2(cy), r: t * 0.9, fill: "#00b0ff" }));
    const ty = pad + iw * 0.7 + u(8);
    cap(b, pad, ty + u(3), String(i + 1)); say(b, pad + u(40), ty, 24, l.name, { fontWeight: 700 });
    say(b, pad, ty + u(38), 18, l.says, { fill: DIM, width: iw, maxLines: 3 });
    say(b, pad, ty + u(114), 18, !open ? "Win " + LEVELS[i - 1].name + " first" : !best ? "Not played yet" : best.won ? `Won, ${best.lives} of 20 lives left` : "Best: wave " + best.wave, { fill: best && best.won ? "#2ee6a0" : INK, width: iw, maxLines: 1 });
  });
  y += (row ? ch : 3 * ch + 2 * pad) + pad;
  const bw = row ? Math.min(u(620), W - u(390) - 2 * pad) : W;
  if (o) wordButton(home, "go-on", x0, y, bw, "c", `go on: ${LEVELS[o.level].name}, wave ${o.wave + (opened && !g.over && begun() && (g.foes.length || g.queue.length) ? 0 : 1)}, ${o.lives} ${o.lives === 1 ? "life" : "lives"}`, goOn);
  wordButton(home, "results", row && o ? x0 + bw + pad : x0, !row && o ? y + u(64) : y, u(250), "b", "best results", HOMEKEYS.start.b);
  wordButton(home, "leave", (row && o ? x0 + bw + pad : x0) + u(250) + pad, !row && o ? y + u(64) : y, u(140), "q", "quit", HOMEKEYS.start.q);
  say(home, x0, y + below, 20, cannot || (row ? "1-3 or arrows and enter  choose a level   " : "1-3 choose   ") + (o ? "c  go on   " : "") + "b  best results   q  quit", { fill: DIM, width: W, maxLines: 2 });
}

function buildTable(w, h) {
  const u = n => n * k, pad = u(14), W = Math.min(w - 2 * pad, u(1100)), x0 = (w - W) / 2, wide = W >= u(900), rh = u(36), all = kept.scores;
  const fit = Math.max(3, Math.floor((h - u(270)) / rh)), seen = Math.min(fit, Math.max(all.length, 8)), high = u(250) + seen * rh, y0 = Math.max(pad, (h - high) / 2);
  // Where each column begins, from the right: what is left over is for the name.
  const cols = { lives: W - u(wide ? 220 : 196), date: W - u(138), wave: W - u(wide ? 330 : 280), level: W - u(wide ? 520 : 330), name: u(62) };
  say(home, x0, y0, 40, "Best results", { fontWeight: 800 });
  for (const [c, says] of [["name", "name"], ["level", wide ? "level" : "lv"], ["wave", "wave"], ["lives", "lives"], ["date", "date"]]) say(home, x0 + cols[c], y0 + u(70), 18, says, { fill: DIM });
  const top = y0 + u(100), box = home.add(group({ id: "table", x: x0, y: top, width: W, height: seen * rh, clip: true }));
  box.add(rect({ width: W, height: seen * rh, radius: 10 * k, fill: BOX }));
  const inner = box.add(group({ id: "rows" })), bar = box.add(rect({ id: "bar", x: W - u(8), width: u(5), height: Math.max(u(30), seen * rh * seen / Math.max(seen, all.length)), radius: u(2), fill: "#6d45ad", visible: all.length > seen }));
  all.forEach((r, i) => {
    const y = i * rh, ink = i === mark ? "#ffffff" : INK, cell = (c, says, more) => say(inner, cols[c], y + u(5), 20, says, { fill: ink, ...more });
    if (i === mark) inner.add(rect({ y, width: W, height: rh, fill: "#4b2f86" })); else if (i % 2) inner.add(rect({ y, width: W, height: rh, fill: "#1f1338" }));
    say(inner, u(48), y + u(5), 20, String(i + 1), { fill: DIM, align: "right" });
    cell("name", r.name, { width: cols.level - cols.name - u(12), maxLines: 1 });
    cell("level", wide ? LEVELS[r.level].name : String(r.level + 1)); cell("wave", r.won ? "won" : String(r.wave)); cell("lives", String(r.lives)); cell("date", r.date);
  });
  if (!all.length) say(box, W / 2, seen * rh / 2 - u(14), 22, "Nobody stands here yet", { fill: DIM, align: "center" });
  rows = { inner, bar, seen, rh, most: Math.max(0, all.length - seen) };
  box.on("wheel", e => scrollBy(e.deltaY * 3));
  // One's own line is brought into sight when the table opens, and stays there in a new size of the pane unless it was scrolled away.
  const inSight = (from, n) => mark >= from && mark < from + n;
  if (mark >= 0 && (seek || inSight(scroll, shown)) && !inSight(scroll, seen)) scroll = mark - Math.floor(seen / 2);
  seek = false; shown = seen;
  scrollBy(0, true);
  const by = top + seen * rh + pad, third = Math.min(u(230), (W - 2 * pad) / 3);
  wordButton(home, "levels", x0, by, third, "m", "levels", () => go("start"));
  if (ended) wordButton(home, "again", x0 + third + pad, by, third, "r", "play again", HOMEKEYS.table.r);
  if (ended && ended.level < 2 && openLevel(ended.level + 1)) wordButton(home, "further", x0 + 2 * (third + pad), by, third, "n", "next level", HOMEKEYS.table.n);
  say(home, x0, by + u(64), 20, "arrows, page up and down, or the wheel   m  levels   q  quit", { fill: DIM, width: W, maxLines: 2 });
}
function scrollBy(n, now) {
  scroll = Math.max(0, Math.min(rows.most, scroll + n));
  const y = -scroll * rows.rh, by = rows.most ? scroll / rows.most * (rows.seen * rows.rh - rows.bar.height) : 0;
  if (now) { rows.inner.y = y; rows.bar.y = by; } else { rows.inner.to({ y }, 200, "ease-out"); rows.bar.to({ y: by }, 200, "ease-out"); }
}

function buildAsk(w, h) {
  const u = n => n * k, W = Math.min(w - u(28), u(560)), H = u(210), x = (w - W) / 2, y = (h - H) / 2, a = asking;
  // It takes all clicks, so that nothing behind it can be hit, and what is behind does not light up either.
  const veil = home.add(rect({ width: w, height: h, fill: "#0d0718cc" })); veil.on("click", e => e.stop());
  buttons = {};
  const box = home.add(rect({ id: "ask", x, y, width: W, height: H, radius: u(14), fill: BOX, stroke: "#a870ff", strokeWidth: 2 })); box.on("click", e => e.stop());
  say(home, x + u(24), y + u(20), 28, a.title, { fontWeight: 700 }); say(home, x + u(24), y + u(66), 20, a.says, { fill: DIM, width: W - u(48) });
  wordButton(home, "yes", x + u(24), y + H - u(72), (W - u(62)) / 2, "y", "begin", () => homeKey("y")); wordButton(home, "no", x + u(38) + (W - u(62)) / 2, y + H - u(72), (W - u(62)) / 2, "n", "keep it", () => homeKey("n"));
}

function enterName() {
  if (!g.over) return;
  const name = field.text.trim();
  if (!name.replace(/[\p{C}\p{Z}]/gu, "")) return;
  const now = new Date(), two = n => String(n).padStart(2, "0"), row = { name, level: g.level, wave: g.wave, lives: g.lives, won: g.over === "won", date: `${now.getFullYear()}-${two(now.getMonth() + 1)}-${two(now.getDate())}` };
  kept.name = name; kept.scores = [...kept.scores, row].sort(ranks).slice(0, 100); store();
  leave(kept.scores.indexOf(row));
}
function leave(at) {
  if (!g.over) return; mark = at; ended = { level: g.level }; scroll = 0; go("table"); }
