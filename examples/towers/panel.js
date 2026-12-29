// The row above, the panel at the right and the row of keys. Built anew when the pane changes, else only its fields change.
const panel = stage.add(group({ id: "panel" }));
let hot = null, buttons = {}, put = {}, coinsSeen = 0;
// Only what is different is set, so that a picture at rest stays at rest.
function to(n, fields) { for (const f in fields) if (n[f] !== fields[f]) n[f] = fields[f]; }
const word = (parent, id, x, y, size, more) => put[id] = parent.add(text({ id, x, y, text: "", fontSize: size * k, fill: INK, ...more }));

// A button knows its key, whether it can be used and whether it is the chosen one.
function button(parent, id, x, y, w, h, does) {
  const b = parent.add(group({ id, x, y, width: w, height: h }));
  const face = b.add(rect({ width: w, height: h, radius: 10 * k, fill: BOX, stroke: EDGE, strokeWidth: 2 }));
  b.on("click", e => { e.stop(); if (!b.data.off) flash(b); does(); if (view === "game") keep(); wake(); });
  b.data = { face, x, y, w, h, off: false, on: false, color: "#a870ff" };
  buttons[id] = b;
  return b;
}
function flash(b) { b.data.face.fill = "#4b2f86"; b.data.face.to({ alpha: 0.6 }, 70).then(() => { b.data.face.fill = BOX; b.data.face.to({ alpha: 1 }, 200, "ease-out"); }); }
function state(b, off, on, color) {
  b.data.off = off;
  to(b, { alpha: off ? 0.5 : 1 });
  to(b.data.face, { stroke: on ? color : hot === b.id && !off ? "#a870ff" : EDGE });
}
const cap = (parent, x, y, key) => {
  const w = Math.max(28 * k, textWidth(key, 18 * k, 700) + 14 * k);
  parent.add(rect({ x, y, width: w, height: 28 * k, radius: 6 * k, fill: "#2c1b52" }));
  parent.add(text({ x: x + w / 2, y: y + 3 * k, text: key, fontSize: 18 * k, fontWeight: 700, fill: "#cbb5ff", align: "center" }));
  return w;
};
const icon = (parent, kind, x, y, r, turn, color) => parent.add(polygon({ x, y, points: SHAPES[kind].map(([a, b]) => [a * r, b * r]), rotation: turn, fill: color }));

// `at` says where the parts of the panel are: two pairs of small buttons, the shop, one tower, and what comes next.
function build(at, pw, from, low, keysWide, keysX) {
  for (const c of [...panel.children]) c.remove();
  buttons = {}; put = {}; coinsSeen = g.coins;
  const pad = 14 * k, u = n => n * k, hy = from + 16 * k;
  // The row above.
  icon(panel, "mite", mx + u(14), hy + u(17), u(11), 0, "#ff5e87"); word(panel, "lives", mx + u(34), hy, 28, { fontWeight: 700 });
  icon(panel, "shell", mx + u(174), hy + u(17), u(12), 0, "#a870ff"); word(panel, "coins", mx + u(196), hy, 28, { fontWeight: 700 });
  word(panel, "wave", mx + u(340), hy, 28, { fontWeight: 700 }); word(panel, "news", 0, 0, 22, { fill: DIM });
  const third = (pw - pad) / 2;
  for (const [i, id, key, does] of [[0, "pause", "p", KEYS.p], [1, "speed", "f", KEYS.f]]) {
    const b = button(panel, id, at.two[0] + i * (third + pad), at.two[1], third, u(44), does);
    cap(b, u(8), u(8), key); word(b, id + "-word", u(46), u(9), 22);
  }
  for (const [i, id, key, says] of [[0, "menu", "m", "levels"], [1, "quit", "q", "quit"]]) {
    const b = button(panel, id, at.menu[0] + i * (third + pad), at.menu[1], third, u(44), KEYS[key]);
    cap(b, u(8), u(8), key); word(b, id + "-word", u(46), u(9), 22, { text: says });
  }
  // The four towers.
  const ch = u(74);
  KINDS.forEach((kind, i) => {
    const t = TOWERS[kind], b = button(panel, "buy-" + kind, at.shop[0], at.shop[1] + i * (ch + u(8)), pw, ch, () => choose(kind));
    cap(b, u(10), u(23), String(i + 1)); icon(b, kind, u(74), ch / 2, u(50), kind === "nova" || kind === "frost" ? 0 : -90, t.color);
    b.add(text({ x: u(108), y: u(9), text: t.name, fontSize: u(24), fontWeight: 700, fill: INK }));
    b.add(text({ x: u(108), y: u(40), text: t.says, fontSize: u(18), fill: DIM }));
    word(b, "price-" + kind, pw - u(14), u(9), 24, { align: "right", text: String(t.price), fontWeight: 700 });
  });
  // The tower under the hand, or the kind that is to be placed.
  const [px, ty] = at.one;
  word(panel, "tower", px, ty, 24, { fontWeight: 700 }); word(panel, "stats", px, ty + u(32), 18, { fill: DIM });
  [["better0", "u"], ["better1", "i"]].forEach(([id, key], i) => {
    const b = button(panel, id, px, ty + u(62) + i * u(70), pw, u(62), KEYS[key]);
    cap(b, u(10), u(17), key); word(b, id + "-name", u(50), u(5), 22, { fontWeight: 700 }); word(b, id + "-says", u(50), u(32), 18, { fill: DIM }); word(b, id + "-price", pw - u(14), u(5), 22, { align: "right", fontWeight: 700 });
  });
  [["aim", "t", 0, 0.6], ["sell", "x", 0.6, 0.4]].forEach(([id, key, from, part]) => {
    const b = button(panel, id, px + from * (pw + pad), ty + u(202), part * (pw + pad) - pad, u(44), KEYS[key]);
    cap(b, u(8), u(8), key); word(b, id + "-word", u(46), u(11), 19);
  });
  // What comes next, at the lower end.
  const [nx, ny] = at.next;
  word(panel, "next", nx, ny, 24, { fontWeight: 700 });
  for (let i = 0; i < 3; i++) word(panel, "next" + i, nx + u(34), ny + u(34 + i * 28), 20, { fill: DIM });
  put.nextIcons = panel.add(group({ x: nx + u(14), y: ny + u(47) }));
  const b = button(panel, "call", nx, ny + u(126), pw, u(50), KEYS.n);
  cap(b, u(10), u(11), "n"); word(b, "call-word", u(50), u(11), 22, { fontWeight: 700 });
  word(panel, "keys", keysX, low + u(8), 20, { fill: DIM, width: keysWide });
  // The end lies over the map and is there only then.
  const end = put.end = panel.add(group({ id: "end", x: mx, y: my, visible: false, alpha: 0 })), w = COLS * s, h = ROWS * s;
  end.add(rect({ width: w, height: h, radius: 14 * k, fill: "#0d0718dd" }));
  word(end, "verdict", w / 2, h / 2 - u(140), 64, { align: "center", fontWeight: 700 }); word(end, "sum", w / 2, h / 2 - u(54), 24, { align: "center" });
  const fw = Math.min(w - u(40), u(520));
  end.add(text({ x: w / 2 - fw / 2, y: h / 2 - u(4), text: "Your name for the table", fontSize: u(18), fill: DIM }));
  makeField(end, w / 2 - fw / 2, h / 2 + u(24), fw);
  const half = (fw - pad) / 2, by = h / 2 + u(90);
  wordButton(end, "write", w / 2 - fw / 2, by, half, "enter", "write it", enterName); wordButton(end, "skip", w / 2 + pad / 2, by, half, "esc", "go on", () => leave(-1));
  // Their places on the stage, for the hover: they are the only buttons inside a group that is moved.
  for (const b of [buttons.write, buttons.skip]) { b.data.x += mx; b.data.y += my; state(b, false); }
  put.nextWave = -1; refresh(0);
}

// Gives back whether the coins are still being counted.
function refresh(dt) {
  if (!put.keys) return false;
  const gap = g.coins - coinsSeen;
  coinsSeen = Math.abs(gap) < 0.6 ? g.coins : coinsSeen + gap * (1 - Math.exp(-dt * 14));
  const t = mine(), kind = t ? t.kind : pick, k0 = kind && TOWERS[kind];
  to(put.lives, { text: g.lives + (g.lives === 1 ? " life" : " lives") }); to(put.coins, { text: Math.round(coinsSeen) + " coins" });
  to(put.wave, { text: g.wave ? `Wave ${g.wave} of ${WAVES}` : WAVES + " waves" });
  // The wave begins where the coins end, and in a narrow pane its state has a row of its own.
  const after = Math.max(put.coins.x + textWidth(put.coins.text, 28 * k, 700) + 24 * k, mx + 340 * k), narrow = COLS * s < 860 * k;
  to(put.wave, { x: after }); to(put.news, { x: narrow ? mx + 2 : Math.max(mx + 530 * k, after + textWidth(put.wave.text, 28 * k, 700) + 20 * k), y: put.wave.y + (narrow ? 38 : 4) * k });
  const waits = g.wait !== null && !g.over;
  to(put.news, { text: g.over ? "" : paused ? "paused, p goes on" : waits ? "next wave in " + Math.ceil(g.wait) : g.wave ? g.foes.length + g.queue.length + " to come" : L.says, fill: paused || waits ? "#ffb020" : DIM });
  to(put["pause-word"], { text: paused ? "go on" : "pause" }); to(put["speed-word"], { text: speed === 1 ? "speed x1" : "speed x2" });
  state(buttons.pause, !!g.over, paused, "#ffb020"); state(buttons.speed, !!g.over, speed === 2, "#00b0ff");
  state(buttons.menu, !!g.over); state(buttons.quit, false);
  for (const id of KINDS) state(buttons["buy-" + id], g.coins < TOWERS[id].price, pick === id && !sel, TOWERS[id].color);
  to(put.tower, { text: t ? k0.name + (sel ? "" : ", enter to choose it") : kind ? "Place a " + k0.name : "No tower chosen", fill: kind ? k0.color : DIM });
  const now = t || k0;
  to(put.stats, { text: now ? `hits ${now.hurt}   every ${now.every} s   reach ${now.range}` : "press 1 to 4, or click one" });
  [0, 1].forEach(i => {
    const better = k0 && k0.better[i], id = "better" + i, has = t && t.has.includes(i);
    to(buttons[id], { visible: !!better }); if (!better) return;
    to(put[id + "-name"], { text: better.name }); to(put[id + "-says"], { text: better.says }); to(put[id + "-price"], { text: has ? "has it" : String(better.price) });
    state(buttons[id], !sel || (!has && g.coins < better.price), !!has, k0.color);
  });
  for (const id of ["aim", "sell"]) { to(buttons[id], { visible: !!t }); state(buttons[id], !sel); }
  if (t) { to(put["aim-word"], { text: "aims: " + t.aim }); to(put["sell-word"], { text: "sell " + worth(t) }); }
  if (put.nextWave !== g.wave) {
    put.nextWave = g.wave;
    const plan = L.plan[g.wave] || [];
    to(put.next, { text: plan.length ? "Next, wave " + (g.wave + 1) : "No more waves" });
    for (const c of [...put.nextIcons.children]) c.remove();
    for (let i = 0; i < 3; i++) {
      const [foe, n] = plan[i] || [];
      to(put["next" + i], { text: foe ? `${n} ${n === 1 ? FOES[foe].name : FOES[foe].many}${FOES[foe].says ? ", " + FOES[foe].says : ""}` : "" });
      if (foe) put.nextIcons.add(foe === "plain" ? circle({ y: i * 28 * k, r: 8 * k, fill: FOES[foe].color }) : polygon({ y: i * 28 * k, points: SHAPES[foe].map(([a, b]) => [a * 9 * k, b * 9 * k]), fill: FOES[foe].color }));
    }
  }
  if (g.over && !put.end.visible) {
    to(put.verdict, { text: g.over === "won" ? "The core holds" : "The core is lost", fill: g.over === "won" ? "#2ee6a0" : "#ff3b4e" });
    to(put.sum, { text: g.over === "won" ? `${g.lives} of 20 lives left, ${g.killed} enemies stopped` : `in wave ${g.wave} of ${WAVES}, ${g.killed} enemies stopped` });
    put.end.visible = true; put.end.to({ alpha: 1 }, 200, "ease-out");
  } else if (!g.over && put.end.visible) { put.end.visible = false; put.end.alpha = 0; }
  to(put["call-word"], { text: g.over ? "it is over" : !callable() ? g.queue.length ? "still coming" : "the last wave" : g.wave ? `send it now, +${early() + (g.wait === null ? cleared() : 0)}` : "send the first wave" });
  state(buttons.call, !callable(), false);
  to(put.keys, { text: g.over ? "enter  write it down   esc  go on without   ctrl-c  quit" : KEYLINE });
  return coinsSeen !== g.coins;
}
function hover(e) {
  let id = null;
  for (const b in buttons) { const d = buttons[b].data, y = d.y; if (buttons[b].visible !== false && e.x >= d.x && e.x < d.x + d.w && e.y >= y && e.y < y + d.h) id = b; }
  if (id !== hot) { hot = id; view === "game" ? wake() : paint(); }
}
