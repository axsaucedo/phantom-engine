// The waves of bench.rs for play, on branch canvas, to hold the other renderers against: play waves.js
stage.width = 2352; stage.height = 1518; stage.background = "#0d0718";
const colours = ["#a870ff", "#00b0ff", "#ff5e87"];
function wave(i, t) {
  const k = [0.0031, 0.0042, 0.0055][i], phase = i * 2 + [0.8, -1.1, 1.5][i] * t * 2, out = [];
  for (let j = 0; j < 200; j++) {
    const x = -20 + j * 2392 / 199, high = 90 + 70 * Math.sin(x * 0.002 + t * 0.7);
    out.push([x, 1080 + i * 88 + high * (0.7 * Math.sin(x * k + phase) + 0.3 * Math.sin(x * k * 2.3 - phase * 1.7))]);
  }
  return out;
}
function arc(i, part) {
  const at = p => { const a = (0.375 + 0.75 * p) * 2 * Math.PI; return `${450 + i * 726 + 230 * Math.cos(a)} ${440 + 230 * Math.sin(a)}`; };
  return `M ${at(0)} A 230 230 0 ${part > 2 / 3 ? 1 : 0} 1 ${at(part)}`;
}
const all = colours.map((color, i) => ({
  track: stage.add(path({ d: arc(i, 1), stroke: "#2a1650", strokeWidth: 32 })),
  bar: stage.add(path({ d: arc(i, 0.5), stroke: color, strokeWidth: 32, glow: { size: 35, color, strength: 1 } })),
  fill: stage.add(polygon({ points: wave(i, 0), alpha: 0.22, fill: { type: "linear", x1: 0, y1: 0, x2: 0, y2: 1, stops: [[0, color], [1, "#0d0718"]] } })),
  line: stage.add(polyline({ points: wave(i, 0), stroke: color, strokeWidth: 5, glow: { size: 35, color, strength: 1 } })),
}));
onFrame(t => all.forEach((n, i) => {
  const top = wave(i, t);
  n.line.points = top;
  n.fill.points = [...top, [2372, 1538], [-20, 1538]];
  n.bar.d = arc(i, 0.5 + 0.45 * Math.sin(t * 1.3 + i * 1.7));
}));
