// Four steps joined by curves, with a light that runs along them. Click a card to pick it.
stage.background = { type: "radial", cx: 0.5, cy: 0.5, r: 0.75, stops: [[0, "#1c0d38"], [1, "#0d0718"]] };

stage.add(text({ x: 800, y: 80, text: "How the work flows", fontSize: 72, fontWeight: 700, fill: "#f1eaff", align: "center" }));
stage.add(text({ x: 800, y: 178, text: "click a step to look at it", fontSize: 32, fill: "#a99bcf", align: "center" }));

const W = 300, H = 360;
const steps = [
  { name: "Read", note: "take it in", color: "#a870ff", x: 200, y: 460 },
  { name: "Plan", note: "pick a way", color: "#00b0ff", x: 600, y: 660 },
  { name: "Build", note: "make it real", color: "#ff5e87", x: 1000, y: 460 },
  { name: "Check", note: "see it holds", color: "#c58cff", x: 1400, y: 660 },
];

// lines: from the right side of one card to the left side of the next, under the cards
const curves = [0, 1, 2].map((i) => {
  const a = steps[i], b = steps[i + 1];
  const p = [[a.x + W / 2, a.y], [a.x + W / 2 + 90, a.y], [b.x - W / 2 - 90, b.y], [b.x - W / 2, b.y]];
  stage.add(path({ d: "M" + p[0] + "C" + p[1] + " " + p[2] + " " + p[3], stroke: "#6b46b5", strokeWidth: 5, glow: { size: 12, color: "#a870ff", strength: 0.5 } }));
  return p;
});

// each drawing is made round 0,0
const pen = (c, extra) => ({ stroke: c, strokeWidth: 8, glow: { size: 16, color: c, strength: 0.7 }, ...extra });
const drawings = [
  (c) => [ // an open book
    path(pen(c, { d: "M0 -40 C-24 -60 -58 -60 -82 -50 L-82 48 C-58 38 -24 38 0 58 C24 38 58 38 82 48 L82 -50 C58 -60 24 -60 0 -40 Z M0 -40 L0 58" })),
    path({ d: "M-62 -24 Q-42 -30 -22 -20 M-62 2 Q-42 -4 -22 6 M22 -20 Q42 -30 62 -24 M22 6 Q42 -4 62 2", stroke: "#f1eaff", strokeWidth: 6 }),
  ],
  (c) => [ // a route with a flag
    path(pen(c, { d: "M-68 52 C-10 62 -70 -4 -4 2 C40 6 44 -6 48 -20", dash: [14, 14] })),
    circle(pen(c, { x: -70, y: 52, r: 13, fill: "#f1eaff" })),
    path(pen(c, { d: "M48 -22 L48 -70 L90 -55 L48 -38" })),
  ],
  (c) => [ // bricks
    ...[[-86, 16], [2, 16], [-42, -30]].map(([x, y]) => rect(pen(c, { x, y, width: 80, height: 40, radius: 8, fill: c + "33" }))),
    rect({ x: -6, y: -84, width: 66, height: 34, radius: 8, stroke: "#f1eaff", strokeWidth: 6, rotation: 8 }),
  ],
  (c) => [ // a magnifying glass with a tick
    circle(pen(c, { x: -12, y: -12, r: 56 })),
    line(pen(c, { x1: 30, y1: 30, x2: 72, y2: 72, strokeWidth: 15 })),
    path({ d: "M-38 -12 L-18 8 L18 -32", stroke: "#f1eaff", strokeWidth: 10 }),
  ],
];

let picked = null;
const cards = steps.map((s, i) => {
  const card = stage.add(group({ id: "s" + i, x: s.x, y: s.y }));
  const face = card.add(rect({ x: -W / 2, y: -H / 2, width: W, height: H, radius: 34, fill: "#170c2f", stroke: s.color + "88", strokeWidth: 3 }));
  card.add(circle({ x: 0, y: -58, r: 108, fill: { type: "radial", cx: 0.5, cy: 0.5, r: 0.5, stops: [[0, s.color + "33"], [1, s.color + "00"]] } }));
  card.add(group({ x: 0, y: -58 }, drawings[i](s.color)));
  card.add(text({ x: 0, y: 60, text: s.name, fontSize: 56, fontWeight: 700, fill: "#f1eaff", align: "center" }));
  card.add(text({ x: 0, y: 130, text: s.note, fontSize: 36, fill: "#b9abdd", align: "center" }));
  const c = { card, face, color: s.color };
  card.on("click", () => pick(c));
  return c;
});

function pick(c) {
  picked = c;
  c.card.toFront();
  for (const o of cards) {
    const on = o === c;
    o.face.set({ fill: on ? "#2a1552" : "#170c2f", stroke: on ? o.color : o.color + "88", strokeWidth: on ? 7 : 3, glow: on ? { size: 60, color: o.color, strength: 1 } : 0 });
    o.card.to({ scale: on ? 1.12 : 0.95, alpha: on ? 1 : 0.6 }, 200, "ease-out");
  }
}

// the light and its tail; it passes behind the cards, so it is seen on the lines
const light = [7, 6, 5, 4, 3, 2, 1, 0].map((k) =>
  circle({ x: 0, y: 0, r: 13 - k * 1.3, fill: k ? "#7fd4ff" : "#ffffff", alpha: 1 - k * 0.11, glow: k ? 0 : { size: 40, color: "#00b0ff", strength: 1 } }));
light.forEach((l) => stage.add(l));
for (const c of cards) c.card.toFront();

function at(u) {
  const i = Math.min(2, Math.floor(u)), v = u - i, m = 1 - v, p = curves[i];
  return [0, 1].map((k) => m * m * m * p[0][k] + 3 * m * m * v * p[1][k] + 3 * m * v * v * p[2][k] + v * v * v * p[3][k]);
}

stage.fps = 30;
onFrame((t) => {
  const u = (t / 1.1) % 3;
  light.forEach((l, j) => {
    const k = 7 - j, w = u - k * 0.028;
    l.visible = w >= 0 && Math.floor(w) === Math.floor(u);
    if (l.visible) [l.x, l.y] = at(w);
  });
});
