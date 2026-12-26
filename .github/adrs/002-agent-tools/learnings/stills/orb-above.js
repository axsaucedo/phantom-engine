// Still 2, the orb above, the board below: the phantom is alive at the top, who waits stands right under it, and the projects are glass boards.
load("look.js");
const cx = W / 2, S = 980, oy = 345;
orb(cx, oy, S);
waits.forEach((p, i) => { const a = -0.9 + i * 0.62; stage.add(circle({ x: cx + Math.cos(a) * S * 0.375, y: oy + Math.sin(a) * S * 0.375, r: 11, fill: "#ffd890", glow: { size: 28, color: AMBER, strength: 1 } })); });
words(stage, cx, 668, phantom.says, 33, INK, { align: "center" });
words(stage, cx, 722, waits.length + " wait for you", 26, AMBER, { align: "center", fontWeight: 600 });
const g = stage.add(group({})), P = 34, gap = 24, w2 = (W - 2 * P - gap) / 2;
waits.forEach((p, i) => glass(g, p, P + (i % 2) * (w2 + gap), 790 + Math.floor(i / 2) * 150, w2, 126, { size: 29, small: 22, lines: 2 }));
// Who started whom: what a session started stands under it, a step to the right.
function nest(ps, up = null, depth = 0) { return ps.filter(p => up ? p.parent === up.pane : !ps.some(q => q.pane === p.parent)).flatMap(p => { p.step = depth; return [p, ...nest(ps, p, depth + 1)]; }); }
// The projects, in three columns, each a board of glass with its sessions in it.
const teams = [...new Set(list.map(p => p.team))].map(t => [t, nest(list.filter(p => p.team === t))]).sort((a, b) => b[1].length - a[1].length), tall = [0, 0, 0], w3 = (W - 2 * P - 2 * gap) / 3, y0 = 1106, R = 60;
for (const [team, ps] of teams) {
  const c = tall.indexOf(Math.min(...tall)), h = 62 + ps.length * R + 10, x = P + c * (w3 + gap), b = stage.add(group({ x, y: y0 + tall[c] })); tall[c] += h + gap;
  b.add(rect({ width: w3, height: h, radius: 20, fill: { type: "linear", x2: 0, y2: 1, stops: [[0, "#1b0f33"], [1, "#0f081d"]] }, stroke: NEON, strokeWidth: 1.6, alpha: 0.9, glow: { size: 16, color: "#a870ff", strength: 0.35 } }));
  words(b, 22, 14, team, 26, INK, { fontWeight: 650 }); words(b, 34 + textWidth(team, 26, 650), 17, String(ps.length), 23, FAINT);
  ps.forEach((p, i) => {
    const X = 22 + p.step * 30, last = ps.slice(0, i).findLastIndex(q => q.pane === p.parent);
    if (p.step) b.add(path({ d: "M" + (X - 18) + "," + (60 + last * R + 34) + "V" + (60 + i * R + 5) + "q0,10 10,10h2", stroke: "#5a4488", strokeWidth: 2 }));
    const y = 60 + i * R, quiet = p.is === "idle", s = b.add(sign(p.is, 12)); s.x = X; s.y = y + 3; s.alpha = quiet ? 0.6 : 1;
    words(b, X + 36, y - 2, p.pane, 23, quiet ? FAINT : p.is === "blocked" ? AMBER : INK, { fontWeight: 600 });
    const used = X + 36 + textWidth(p.pane, 23, 600) + 14; words(b, used, y + 1, quiet ? "rests" : p.is === "blocked" ? age(p) : p.says, 20, p.is === "blocked" ? AMBER : quiet ? "#7a68a6" : DIM, { width: w3 - used - 18, maxLines: 1 });
  });
}
