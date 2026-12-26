// N shapes that all move by code: args are N, how (nodes, path, some), as in the other engines of compare.
const N = +args[0], how = args[1] ?? "nodes", W = 2352, H = 1470, INK = ["#a870ff", "#00b0ff", "#ff5e87"];
stage.width = W; stage.height = H;
let s = 7; const rnd = () => (s = s * 16807 % 2147483647) / 2147483647;
const dots = Array.from({ length: N }, (_, i) => ({ x: rnd() * W, y: rnd() * H, vx: rnd() * 4 - 2, vy: rnd() * 4 - 2, c: i % 3 }));
const step = d => { d.x += d.vx; d.y += d.vy; if (d.x < 0 || d.x > W) d.vx = -d.vx; if (d.y < 0 || d.y > H) d.vy = -d.vy; };
if (how === "path") {
  const lines = INK.map(fill => stage.add(path({ fill, d: "" })));
  onFrame(() => { const p = ["", "", ""]; for (const d of dots) { step(d); p[d.c] += "M" + (d.x - 6).toFixed(1) + " " + d.y.toFixed(1) + "a6 6 0 1 0 12 0a6 6 0 1 0 -12 0"; } p.forEach((d, i) => lines[i].d = d); });
} else {
  const nodes = dots.map(d => stage.add(circle({ x: d.x, y: d.y, r: 6, fill: INK[d.c] }))), moving = how === "some" ? N / 100 : N;
  onFrame(() => { for (let i = 0; i < moving; i++) { const d = dots[i], n = nodes[i]; step(d); n.x = d.x; n.y = d.y; } });
}
