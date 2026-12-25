// Drawn once and then at rest: nothing is sent any more. In a ph pane with --neon the shader of ph gives this colour its turning light.
const N = "#b82cff";
stage.background = "#000000";
for (let i = 0; i < 6; i++) stage.add(circle({ x: 520, y: 500, r: 60 + i * 58, stroke: N, strokeWidth: 7, dash: [90 + i * 30, 40], rotation: i * 37 }));
stage.add(polyline({ points: Array.from({ length: 60 }, (_, i) => [900 + i * 11, 420 + 110 * Math.sin(i / 5) * Math.sin(i / 19)]), stroke: N, strokeWidth: 8 }));
stage.add(text({ x: 900, y: 620, text: "lit by the terminal", fontSize: 64, fontWeight: 700, fill: N }));
stage.add(text({ x: 900, y: 720, width: 600, text: "This picture was sent once. What moves here is drawn by the shader of ph.", fontSize: 28, fill: "#9d8fbd" }));
