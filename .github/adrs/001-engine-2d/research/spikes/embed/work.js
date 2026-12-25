const nodes = []; for (let i = 0; i < N; i++) nodes.push({ type: "circle", id: "n" + i, x: 0, y: 0, r: 5, fill: "#ff5e87" });
function step(t) { for (let i = 0; i < N; i++) { const a = i * 0.1 + t; nodes[i].x = 800 + Math.cos(a) * i * 0.5; nodes[i].y = 500 + Math.sin(a) * i * 0.5; } }
function frame(t) { step(t); return JSON.stringify({ children: nodes }); }
