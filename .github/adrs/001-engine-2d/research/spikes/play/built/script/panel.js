stage.background = { type: "radial", cx: 0.5, cy: 0.35, r: 0.8, stops: [[0, "#1d0f38"], [1, "#0d0718"]] };

const waveLayer = stage.add(group({}));
const gaugeLayer = stage.add(group({}));
let gauges = [];                       // { name, value, target, arc, tip, label }
let load = Array(10).fill(0), loadTarget = load;

// The dial opens at the bottom: it runs 270 degrees, clockwise from the lower left.
function at(r, part) {
  const a = (135 + 270 * part) * Math.PI / 180;
  return [r * Math.cos(a), r * Math.sin(a)];
}
function arc(r, part) {
  const [x0, y0] = at(r, 0), [x1, y1] = at(r, part);
  return `M ${x0} ${y0} A ${r} ${r} 0 ${part > 2 / 3 ? 1 : 0} 1 ${x1} ${y1}`;
}

function makeGauges(list) {
  for (const g of gauges) g.node.remove();
  const step = 1500 / list.length, r = Math.min(195, step * 0.4);
  gauges = list.map((g, i) => {
    const ring = circle({ r: r * 0.76, stroke: "#a870ff", strokeWidth: 3, dash: [3, 13], alpha: 0.45,
      animate: { rotation: { from: 0, to: i % 2 ? -360 : 360, duration: 40000, repeat: true, ease: "linear" } } });
    const track = path({ d: arc(r, 1), stroke: "#2a1650", strokeWidth: 22 });
    const bar = path({ d: arc(r, 0.001), strokeWidth: 22, stroke: "#a870ff", glow: { size: 30, color: "#a870ff", strength: 1 } });
    const tip = circle({ r: 15, fill: "#f1eaff", glow: { size: 40, color: "#ff5e87", strength: 1 } });
    const label = text({ y: -r * 0.3, text: "0%", fontSize: r * 0.46, fontWeight: 700, align: "center", fill: "#f1eaff" });
    const name = text({ y: r * 0.85, text: g.name, fontSize: r * 0.22, fontWeight: 500, align: "center", fill: "#a870ff" });
    const node = gaugeLayer.add(group({ id: g.name, x: 50 + step * (i + 0.5), y: 300 }, [ring, track, bar, tip, label, name]));
    return { name: g.name, value: 0, target: g.value, node, bar, tip, label, r };
  });
}

function drawGauge(g) {
  const part = Math.max(0.001, Math.min(1, g.value));
  g.bar.d = arc(g.r, part);
  g.bar.stroke = mix(part);
  g.bar.glow = { size: 30, color: mix(part), strength: 1 };
  g.tip.set({ x: at(g.r, part)[0], y: at(g.r, part)[1] });
  g.label.text = Math.round(g.value * 100) + "%";
}

// Blue when low, purple in the middle, pink when high.
function mix(p) {
  const stops = [[0, 176, 255], [168, 112, 255], [255, 94, 135]];
  const i = p < 0.5 ? 0 : 1, f = p * 2 - i;
  return "rgb(" + stops[i].map((c, k) => Math.round(c + (stops[i + 1][k] - c) * f)).join(",") + ")";
}

let last = "";
async function read() {
  let data, raw;
  try {
    raw = await readText("data.json");
    if (raw === last) return;
    data = JSON.parse(raw);
  } catch (e) { return; }              // half written: the next look gets it
  last = raw;
  if (data.gauges.map(g => g.name).join() !== gauges.map(g => g.name).join()) makeGauges(data.gauges);
  data.gauges.forEach((g, i) => gauges[i].target = g.value);
  // Always ten numbers, however many there are in the file.
  loadTarget = load.map((_, i) => sample(data.load, i / 9));
}
function sample(list, part) {
  if (!list.length) return 0;
  const p = part * (list.length - 1), i = Math.floor(p), f = p - i, s = f * f * (3 - 2 * f);
  return list[i] + ((list[i + 1] ?? list[i]) - list[i]) * s;
}

const waves = [["#a870ff", 0.0045, 0.8], ["#00b0ff", 0.0062, -1.1], ["#ff5e87", 0.0081, 1.5]].map(([color, k, speed], i) => ({
  k, speed, phase: i * 2, y: 730 + i * 60,
  fill: waveLayer.add(polygon({ points: [[0, 1000], [1600, 1000], [1600, 900]], alpha: 0.22,
    fill: { type: "linear", x1: 0, y1: 0, x2: 0, y2: 1, stops: [[0, color], [1, "#0d0718"]] } })),
  line: waveLayer.add(polyline({ points: [[0, 900], [1600, 900]], stroke: color, strokeWidth: 5, glow: { size: 24, color, strength: 1 } })),
}));

onFrame((t, dt) => {
  const near = 1 - Math.exp(-dt * 5);
  for (const g of gauges) {
    if (g.value === g.target) continue;
    g.value += (g.target - g.value) * near;
    if (Math.abs(g.target - g.value) < 0.0005) g.value = g.target;
    drawGauge(g);
  }
  load = load.map((v, i) => v + (loadTarget[i] - v) * near);
  const mean = load.reduce((a, b) => a + b, 0) / load.length;
  for (const w of waves) {
    w.phase += w.speed * (0.4 + 3 * mean) * dt;
    const top = [];
    for (let x = -20; x <= 1620; x += 10) {
      const high = 8 + 120 * sample(load, Math.max(0, Math.min(1, x / 1600)));
      top.push([x, w.y + high * (0.7 * Math.sin(x * w.k + w.phase) + 0.3 * Math.sin(x * w.k * 2.3 - w.phase * 1.7))]);
    }
    w.line.points = top;
    w.fill.points = [...top, [1620, 1020], [-20, 1020]];
  }
});

read();
setInterval(read, 250);
