load("svg.js");
stage.background = { type: "radial", cx: 0.5, cy: 0.45, r: 0.7, stops: [[0, "#1c0e3a"], [1, "#0d0718"]] };

const R = 165, FROM = 135, SWEEP = 270, CY = 540;
const at = (cx, v, r = R) => { const a = (FROM + SWEEP * v / 100) * Math.PI / 180; return [cx + r * Math.cos(a), CY + r * Math.sin(a)]; };
const ring = (cx, v) => `M${at(cx, 0)} A${R} ${R} 0 ${SWEEP * v / 100 > 180 ? 1 : 0} 1 ${at(cx, v)}`;
const grad = (a, b) => ({ type: "linear", x1: 0, y1: 1, x2: 1, y2: 0, stops: [[0, a], [1, b]] });
const COOL = grad("#00b0ff", "#a870ff"), HOT = grad("#ffb020", "#ffd27a");

stage.add(svg(`<svg>
  <text x="800" y="150" text-anchor="middle" font-size="58" font-weight="700" fill="#f1eaff">System load</text>
  <text x="800" y="205" text-anchor="middle" font-size="30" fill="#b3a2dc">New readings every two seconds. Amber from 80%.</text>
</svg>`));

const gauges = [["Processor", 42], ["Memory", 67], ["Disk", 86]].map(([name, v], i) => {
  const cx = 300 + 500 * i;
  let ticks = "";
  for (let t = 0; t <= 100; t += 5) ticks += `M${at(cx, t, R - 34)} L${at(cx, t, R - (t % 25 ? 42 : 50))} `;
  stage.add(svg(`<svg><g id="g${i}">
    <rect x="${cx - 230}" y="300" width="460" height="540" rx="36" fill="#170c30" stroke="#3b2168" stroke-width="2"/>
    <path d="${ring(cx, 100)}" fill="none" stroke="#2e1a57" stroke-width="30"/>
    <circle cx="${at(cx, 0)[0]}" cy="${at(cx, 0)[1]}" r="15" fill="#2e1a57"/>
    <circle cx="${at(cx, 100)[0]}" cy="${at(cx, 100)[1]}" r="15" fill="#2e1a57"/>
    <path d="${ticks}" fill="none" stroke="#5d4791" stroke-width="3"/>
    <path id="arc${i}" d="${ring(cx, v)}" fill="none" stroke="#a870ff" stroke-width="30" glow="24"/>
    <circle id="start${i}" cx="${at(cx, 0)[0]}" cy="${at(cx, 0)[1]}" r="15" fill="#00b0ff"/>
    <circle id="end${i}" cx="${at(cx, v)[0]}" cy="${at(cx, v)[1]}" r="15" fill="#f1eaff" glow="20"/>
    <text id="num${i}" x="${cx}" y="${CY + 30}" text-anchor="middle" font-size="96" font-weight="700" fill="#f1eaff">${v}%</text>
    <text x="${cx}" y="790" text-anchor="middle" font-size="42" font-weight="600" fill="#d6c6ff">${name}</text>
  </g></svg>`));
  return { cx, v, from: v, goal: v, arc: find("arc" + i), start: find("start" + i), end: find("end" + i), num: find("num" + i) };
});

function draw(g) {
  const n = Math.round(g.v), hot = n >= 80;
  g.arc.d = ring(g.cx, Math.max(g.v, 0.5));
  g.arc.stroke = hot ? HOT : COOL;
  g.start.fill = hot ? "#ffb020" : "#00b0ff";
  [g.end.x, g.end.y] = at(g.cx, g.v);
  g.num.text = n + "%";
  g.num.fill = hot ? "#ffb020" : "#f1eaff";
}
gauges.forEach(draw);

setInterval(() => {
  for (const g of gauges) { g.from = g.v; g.goal = 5 + Math.floor(Math.random() * 94); }
  let time = 0;
  const stop = onFrame((t, dt) => {
    time = Math.min(1, time + Math.min(dt, 0.05) / 0.7);
    for (const g of gauges) { g.v = g.from + (g.goal - g.from) * (1 - (1 - time) ** 3); draw(g); }
    if (time === 1) stop();
  });
}, 2000);
