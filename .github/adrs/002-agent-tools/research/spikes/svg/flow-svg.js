load("svg.js");
stage.background = { type: "radial", cx: 0.5, cy: 0.5, r: 0.7, stops: [[0, "#1c0e3a"], [1, "#0d0718"]] };
stage.fps = 60;

const W = 290, H = 370;
const CARDS = [
  { name: "Read", note: "Take it all in", x: 215, y: 610, color: "#00b0ff" },
  { name: "Plan", note: "Choose the way", x: 605, y: 440, color: "#a870ff" },
  { name: "Build", note: "Piece by piece", x: 995, y: 610, color: "#ff5e87" },
  { name: "Check", note: "Make sure it holds", x: 1385, y: 440, color: "#a870ff" },
];
// Each drawing has its middle at 0 0.
const ART = [
  c => `<path d="M0 -48 C-25 -68 -60 -68 -86 -54 L-86 52 C-60 38 -25 40 0 58 C25 40 60 38 86 52 L86 -54 C60 -68 25 -68 0 -48 Z M0 -48 L0 58" fill="none" stroke="${c}" stroke-width="7" glow="14"/>
    <path d="M-68 -30 Q-45 -38 -18 -28 M-68 -5 Q-45 -13 -18 -3 M-68 20 Q-45 12 -18 22 M18 -28 Q45 -38 68 -30 M18 -3 Q45 -13 68 -5 M18 22 Q45 12 68 20" fill="none" stroke="#f1eaff" stroke-width="5"/>`,
  c => `<path d="M-62 46 C-62 -10 0 40 0 -6 C0 -44 40 -30 56 -46" fill="none" stroke="#f1eaff" stroke-width="6" stroke-dasharray="12 10"/>
    <circle cx="-62" cy="50" r="16" fill="none" stroke="${c}" stroke-width="7" glow="14"/>
    <circle cx="0" cy="-4" r="10" fill="${c}" glow="12"/>
    <path d="M58 -48 L58 -88 L96 -75 L58 -62" fill="${c}" stroke="${c}" stroke-width="6" glow="14"/>`,
  c => `<rect x="-84" y="14" width="80" height="50" rx="8" fill="${c}" glow="14"/>
    <rect x="4" y="14" width="80" height="50" rx="8" fill="#c8456f"/>
    <rect x="-40" y="-42" width="80" height="50" rx="8" fill="#ff8aa8"/>
    <rect x="-8" y="-92" width="80" height="34" rx="8" fill="none" stroke="#f1eaff" stroke-width="4" stroke-dasharray="10 8" transform="rotate(12 32 -75)"/>`,
  c => `<circle cx="-12" cy="-12" r="58" fill="#2a1452" stroke="${c}" stroke-width="9" glow="16"/>
    <path d="M30 30 L76 76" fill="none" stroke="${c}" stroke-width="18" glow="10"/>
    <path d="M-40 -12 L-19 10 L20 -34" fill="none" stroke="#f1eaff" stroke-width="11"/>`,
];

// From the right side of one card to the left side of the next.
const curves = CARDS.slice(1).map((b, i) => {
  const a = CARDS[i], p = [a.x + W / 2, a.y], q = [b.x - W / 2, b.y], m = (p[0] + q[0]) / 2;
  return [p, [m + 40, p[1]], [m - 40, q[1]], q];
});
const d = curves.map(([p, a, b, q]) => `M${p} C${a} ${b} ${q}`).join(" ");

stage.add(svg(`<svg>
  <text x="800" y="120" text-anchor="middle" font-size="58" font-weight="700" fill="#f1eaff">How the work flows</text>
  <text x="800" y="172" text-anchor="middle" font-size="30" fill="#b3a2dc">Click a step to bring it forward</text>
  <path d="${d}" fill="none" stroke="#5a3a99" stroke-width="7" glow="10"/>
</svg>`));

const trail = [];
for (let i = 11; i >= 0; i--) trail[i] = stage.add(svg(`<svg><circle r="${13 - i}" fill="${i ? "#00b0ff" : "#f1eaff"}" opacity="${1 - i / 13}" glow="${i ? 10 : 34}"/></svg>`));

const cards = CARDS.map((c, i) => {
  const left = c.x - W / 2, top = c.y - H / 2;
  stage.add(svg(`<svg><g id="s${i}" transform-origin="${c.x} ${c.y}">
    <rect id="box${i}" x="${left}" y="${top}" width="${W}" height="${H}" rx="32" fill="#1a0e36" stroke="#4a2c85" stroke-width="3"/>
    <circle cx="${c.x}" cy="${top}" r="28" fill="#0d0718" stroke="${c.color}" stroke-width="4"/>
    <text x="${c.x}" y="${top + 10}" text-anchor="middle" font-size="28" font-weight="700" fill="#f1eaff">${i + 1}</text>
    <g transform="translate(${c.x} ${c.y - 55})">${ART[i](c.color)}</g>
    <text x="${c.x}" y="${c.y + 95}" text-anchor="middle" font-size="50" font-weight="700" fill="#f1eaff">${c.name}</text>
    <text x="${c.x}" y="${c.y + 143}" text-anchor="middle" font-size="28" fill="#b3a2dc">${c.note}</text>
  </g></svg>`));
  return { node: find("s" + i), box: find("box" + i), color: c.color };
});

cards.forEach((card, i) => card.node.on("click", () => {
  cards.forEach((c, j) => {
    const on = i === j;
    c.box.set({ stroke: on ? c.color : "#4a2c85", strokeWidth: on ? 6 : 3, fill: on ? "#2b1757" : "#1a0e36", glow: on ? 45 : 0 });
    c.node.to({ scale: on ? 1.12 : 0.95, alpha: on ? 1 : 0.55 }, 200, "ease-out");
  });
  cards[i].node.toFront();
}));

const bez = ([p, a, b, q], t) => [0, 1].map(k => (1 - t) ** 3 * p[k] + 3 * (1 - t) ** 2 * t * a[k] + 3 * (1 - t) * t * t * b[k] + t ** 3 * q[k]);
const LEG = 0.9, IN = 0.35, ALL = curves.length * (LEG + IN) + 0.4;
// Where the light is, or null while it is inside a card.
function where(t) {
  t = ((t % ALL) + ALL) % ALL;
  const i = Math.floor(t / (LEG + IN)), u = (t - i * (LEG + IN)) / LEG;
  return i < curves.length && u <= 1 ? bez(curves[i], u) : null;
}
onFrame(t => {
  trail.forEach((dot, i) => {
    const p = where(t - i * 0.022);
    dot.visible = !!p;
    if (p) [dot.x, dot.y] = p;
  });
});
