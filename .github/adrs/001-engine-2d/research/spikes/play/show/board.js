// Round 2's hardest test on the general layer: a board of cards, with a live build graph inside one of them. Drag the cards; click the failed step.
load("widgets.js");
const steps = { fetch: ["done", 1, []], compile: ["working", 0.4, ["fetch"]], docs: ["idle", 0, ["fetch"]], lint: ["error", 0.7, ["fetch"]], unit: ["idle", 0, ["compile"]], ship: ["blocked", 0, ["unit", "lint", "docs"]] };
const board = { Todo: ["Write the page", "Nightly build", "Pick a name"], Doing: ["Measure"], Done: [] };
const word = (s, o = {}) => text({ text: s, fontSize: 24, ...o });
function build() {
  const nodes = Object.fromEntries(Object.entries(steps).map(([name, [state, part]]) => [name, card([row([sign(state), word(name, { fontWeight: 650 })]), bar(part, 170)], { state, pad: 16 })]));
  nodes.lint.on("click", e => { if (steps.lint[0] === "error") { steps.lint[0] = "working"; show(); } e.stop(); });
  return graph(nodes, Object.entries(steps).flatMap(([b, [, , needs]]) => needs.map(a => [a, b, { state: steps[a][0] === "done" ? "done" : "idle", live: steps[a][0] === "done" && steps[b][0] === "working" }])), { gap: 44 });
}
const at = {};
function show() {
  stage.remove(...(stage.children ?? []));
  const cols = Object.entries(board).map(([name, cards]) => {
    const kids = cards.map(c => { const n = card([word(c), ...(c === "Nightly build" ? [build()] : [])], { id: c, w: 330 }); n.draggable = true; n.on("pointerdown", () => { n.parent.parent.toFront(); n.toFront(); }); n.on("drop", e => drop(c, e)); return n; });
    return card([row([word(name, { fontWeight: 650, fontSize: 28 }), word(String(cards.length), { fill: "#9d8fbd" })]), column(kids, { gap: 16 })], { w: 370, h: 620 });
  });
  const all = row(cols, { gap: 30, align: 0 });
  // The stage is as large as what is on it.
  stage.width = all.w + 160; stage.height = Math.max(all.h + 160, stage.width * 0.6); all.x = 80; all.y = (stage.height - all.h) / 2;
  Object.keys(board).forEach((n, i) => at[n] = [all.x + cols[i].x, all.x + cols[i].x + cols[i].w, cols[i]]);
  stage.add(all);
}
function drop(c, e) {
  const to = Object.keys(at).find(n => e.x >= at[n][0] && e.x <= at[n][1]);
  if (to) { const list = at[to][2].children.at(-1), others = (list.children ?? []).filter(k => k.id !== c && board[to].includes(k.id));
    const n = others.filter(k => { const [, y] = placeIn(k, stage); return y + k.h / 2 < e.y; }).length;
    for (const k in board) board[k] = board[k].filter(x => x !== c); board[to].splice(n, 0, c); }
  show();
}
show();
