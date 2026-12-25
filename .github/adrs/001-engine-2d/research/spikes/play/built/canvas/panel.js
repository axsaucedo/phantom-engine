stage.background = { type: "linear", x1: 0, y1: 0, x2: 0, y2: 1, stops: [[0, "#160a2b"], [1, "#0d0718"]] };

const colors = ["#a870ff", "#00b0ff", "#ff5e87"];
const START = Math.PI * 0.75, SWEEP = Math.PI * 1.5;
const ctx = canvas();          // first, so that the texts lie over it
let gauges = [];               // { name, shown, target, node, value, x, y, r, color }
let load = [], loadTarget = [];
let phase = 0;

function build(list) {
  for (const g of gauges) g.node.remove();
  const old = gauges;
  const step = 1600 / list.length;
  const r = Math.min(190, step * 0.36);
  gauges = list.map((g, i) => {
    const before = old.find(o => o.name === g.name);
    const x = step * (i + 0.5), y = 330;
    const value = text({ x: 0, y: -r * 0.36, text: "0%", fontSize: r * 0.44, fontWeight: 700, align: "center", fill: "#f1eaff" });
    const name = text({ x: 0, y: r * 0.62, text: g.name, fontSize: r * 0.19, fontWeight: 500, align: "center", fill: colors[i % 3] });
    const node = stage.add(group({ id: g.name, x, y }, [value, name]));
    return { name: g.name, shown: before ? before.shown : 0, target: g.value, node, value, x, y, r, color: colors[i % 3] };
  });
}

async function read() {
  let data;
  try { data = JSON.parse(await readText("data.json")); } catch (e) { return; }   // half written: the next look gets it
  if (!data || !Array.isArray(data.gauges)) return;
  if (data.gauges.map(g => g.name).join("\n") !== gauges.map(g => g.name).join("\n")) build(data.gauges);
  data.gauges.forEach((g, i) => { gauges[i].target = g.value; });
  loadTarget = data.load || [];
}
read();
setInterval(read, 250);

function drawGauge(g, t) {
  const v = Math.max(0, Math.min(1, g.shown)), end = START + SWEEP * v;
  ctx.save();
  ctx.translate(g.x, g.y);
  // the face
  const face = ctx.createRadialGradient(0, 0, 0, 0, 0, g.r * 1.15);
  face.addColorStop(0, "#2a1550");
  face.addColorStop(1, "#120924");
  ctx.fillStyle = face;
  ctx.beginPath(); ctx.arc(0, 0, g.r * 1.15, 0, Math.PI * 2); ctx.fill();
  ctx.strokeStyle = "#3a2263"; ctx.lineWidth = 2; ctx.stroke();
  // the marks
  for (let i = 0; i <= 40; i++) {
    const a = START + SWEEP * i / 40, big = i % 10 === 0;
    ctx.strokeStyle = i / 40 <= v ? g.color : "#4a3275";
    ctx.lineWidth = big ? 4 : 2;
    ctx.beginPath();
    ctx.moveTo(Math.cos(a) * g.r * (big ? 0.74 : 0.79), Math.sin(a) * g.r * (big ? 0.74 : 0.79));
    ctx.lineTo(Math.cos(a) * g.r * 0.84, Math.sin(a) * g.r * 0.84);
    ctx.stroke();
  }
  // the ring
  ctx.lineCap = "round";
  ctx.lineWidth = g.r * 0.11;
  ctx.strokeStyle = "#26154a";
  ctx.beginPath(); ctx.arc(0, 0, g.r * 0.97, START, START + SWEEP); ctx.stroke();
  if (v > 0.002) {
    ctx.shadowColor = g.color;
    ctx.shadowBlur = 26 + 8 * Math.sin(t * 2 + g.x);
    ctx.strokeStyle = g.color;
    ctx.beginPath(); ctx.arc(0, 0, g.r * 0.97, START, end); ctx.stroke();
    ctx.fillStyle = "#f1eaff";
    ctx.beginPath(); ctx.arc(Math.cos(end) * g.r * 0.97, Math.sin(end) * g.r * 0.97, g.r * 0.035, 0, Math.PI * 2); ctx.fill();
  }
  ctx.restore();
}

// the load at a part of the width, smooth between its numbers
function loadAt(p) {
  if (!load.length) return 0;
  const f = p * (load.length - 1), i = Math.floor(f), k = f - i;
  const a = load[i], b = load[Math.min(i + 1, load.length - 1)];
  return a + (b - a) * k * k * (3 - 2 * k);
}

function drawWaves(mean) {
  const mid = 790;
  for (let w = 0; w < 5; w++) {
    const c = colors[w % 3];
    ctx.save();
    ctx.beginPath();
    for (let x = 0; x <= 1600; x += 10) {
      const p = x / 1600;
      const high = 6 + 130 * loadAt(p) * (1 - w * 0.13);
      const y = mid + high * (0.65 * Math.sin(p * (9 + w * 2.3) - phase * (1 + w * 0.22) + w * 1.3)
                            + 0.35 * Math.sin(p * (21 + w * 3) - phase * 1.9 + w));
      if (x === 0) ctx.moveTo(x, y); else ctx.lineTo(x, y);
    }
    ctx.globalAlpha = w === 0 ? 1 : 0.75 - w * 0.1;
    ctx.strokeStyle = c;
    ctx.lineWidth = w === 0 ? 6 : 3;
    ctx.shadowColor = c;
    ctx.shadowBlur = 14 + 22 * mean;
    ctx.stroke();
    ctx.restore();
    if (w === 0) {
      ctx.save();
      ctx.lineTo(1600, 1000); ctx.lineTo(0, 1000); ctx.closePath();
      const fill = ctx.createLinearGradient(0, mid - 130, 0, 1000);
      fill.addColorStop(0, c + "40");
      fill.addColorStop(1, c + "00");
      ctx.fillStyle = fill;
      ctx.fill();
      ctx.restore();
    }
  }
}

onFrame((t, dt) => {
  const k = 1 - Math.exp(-dt * 4.5);
  for (const g of gauges) {
    g.shown += (g.target - g.shown) * k;
    if (Math.abs(g.target - g.shown) < 0.0005) g.shown = g.target;
    g.value.text = Math.round(g.shown * 100) + "%";
  }
  load = loadTarget.map((v, i) => (load[i] || 0) + (v - (load[i] || 0)) * k);
  const mean = load.length ? load.reduce((a, b) => a + b, 0) / load.length : 0;
  phase += dt * (0.5 + 5 * mean);
  ctx.clearRect(0, 0, 1600, 1000);
  drawWaves(mean);
  for (const g of gauges) drawGauge(g, t);
});
