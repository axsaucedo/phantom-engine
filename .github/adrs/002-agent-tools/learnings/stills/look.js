// What the three stills of the dashboard share: the early look of the project. Glass cards, a thin rim from blue over pink to purple, links with a small light in them, the orb of home.
load("widgets.js");
load("../../../../../apps/home/orb.glsl.js");
const INK = "#f1eaff", DIM = "#a99bc9", FAINT = "#6b5a8e", AMBER = HUES.blocked, NOW = 1798300000;
// Half of his screen: 105 by 61 cells, with one row for the line below.
const W = stage.width = 1680, H = stage.height = 1980;
stage.background = { type: "radial", cx: 0.5, cy: 0.42, r: 0.8, stops: [[0, "#170b2b"], [1, "#0a0514"]] };
const all = JSON.parse(readText(args[0])).filter(p => p.lead || p.state !== "none"), by = new Map(all.map(p => [p.pane, p]));
const phantom = all.find(p => p.lead), list = all.filter(p => !p.lead);
for (const p of all) {
  p.kids = list.filter(k => k.parent === p.pane && k !== p);
  p.is = p.state === "error" ? "error" : p.state === "blocked" || p.needs ? "blocked" : p.state;
  p.team = p.project.split("/").pop(); p.says = p.needs || p.message || p.about || "";
}
const age = p => { const m = Math.floor((NOW - p.waiting_since) / 60); return m < 60 ? m + " min" : Math.floor(m / 60) + " h " + m % 60 + " min"; };
const waits = list.filter(p => p.is === "blocked").sort((a, b) => a.waiting_since - b.waiting_since);
const words = (up, x, y, s, size, fill, more) => up.add(text({ x, y, text: s, fontSize: size, fill, ...more }));
const hue = s => ({ blocked: AMBER, done: HUES.done, error: HUES.error })[s];

// One session: a card of dark glass. Who rests steps back, who works has a light on its rim.
function glass(up, p, x, y, w, h, { size = 25, small = 20, lines = 1 } = {}) {
  const c = hue(p.is), quiet = p.is === "idle", live = p.is === "working", body = { width: w, height: h, radius: 18 }, round = 2 * (w + h) - 30;
  const g = up.add(group({ x, y, alpha: quiet ? 0.55 : 1 }));
  g.add(rect({ ...body, fill: { type: "linear", x2: 0, y2: 1, stops: [[0, "#24143f"], [1, "#130a22"]] }, stroke: c ?? NEON, strokeWidth: quiet ? 1.4 : 2.2, glow: { size: p.is === "blocked" ? 34 : 24, color: c ?? "#a870ff", strength: quiet ? 0.2 : p.is === "blocked" ? 1 : 0.75 } }));
  if (live) { const at = -((p.pane.length * 271 + p.pane.charCodeAt(0) * 53) % round); for (const [stroke, part, wide] of [["#a870ff", 0.16, 3], ["#ff5e87", 0.06, 3.6], ["#ffffff", 0.018, 4.2]]) g.add(rect({ ...body, stroke, strokeWidth: wide, dash: [part * round, (1 - part) * round], dashOffset: at + part * round })); }
  const s = g.add(sign(p.is, 13)); s.x = 20; s.y = lines ? 17 : h / 2 - 13;
  const right = p.is === "blocked" ? age(p) : "", rw = right ? textWidth(right, small, 600) + 22 : 0;
  words(g, 58, lines ? 13 : h / 2 - size * 0.66, p.pane, size, INK, { fontWeight: 650, width: w - 70 - rw, maxLines: 1 });
  if (right) words(g, w - 18, lines ? 17 : h / 2 - small * 0.66, right, small, AMBER, { fontWeight: 600, align: "right" });
  if (lines && p.says) words(g, 20, 20 + size * 1.3, p.says, small, p.is === "blocked" || p.is === "error" ? INK : DIM, { width: w - 38, maxLines: lines });
  return g;
}
// A link: a thin curve in the light of what it leads to, with small lights on it while that works.
function thread(up, [ax, ay], [bx, by], p, more = 0.5) {
  const m = (bx - ax) * more, d = "M" + [ax, ay] + "C" + [ax + m, ay, bx - m, by, bx, by], c = hue(p.is), quiet = p.is === "idle";
  up.add(path({ d, stroke: c ?? { ...NEON, y2: 0.4 }, strokeWidth: 2.4, alpha: quiet ? 0.35 : 0.85, glow: { size: 14, color: c ?? "#a870ff", strength: quiet ? 0.2 : 0.55 } }));
  if (p.is === "working") for (const t of [0.34, 0.72]) { const u = 1 - t, at = (a, b, c, e) => u ** 3 * a + 3 * u * u * t * b + 3 * u * t * t * c + t ** 3 * e; up.add(circle({ x: at(ax, ax + m, bx - m, bx), y: at(ay, ay, by, by), r: 4, fill: "#ffffff", glow: { size: 10, color: "#ff5e87" } })); }
}
const orb = (x, y, size, phase = 3.4) => stage.add(shader({ x: x - size / 2, y: y - size / 2, width: size, height: size, code: ORB, values: { clock: 4, phase, ripple: -1, r: 0, g: 0.6, b: 1, r2: 0.8, g2: 0.36, b2: 1, turn: 2.8, breathe: 0.3, pulse: 0, shiver: 0 } }));
function counts(x, y) { for (const s of ["blocked", "error", "done", "working", "idle"]) { const n = list.filter(p => p.is === s).length; if (!n) continue; const g = stage.add(sign(s, 14)); g.x = x; g.y = y; words(stage, x + 38, y - 3, String(n), 25, INK); x += 62 + textWidth(String(n), 25); } }
