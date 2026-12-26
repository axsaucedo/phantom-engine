// What happens at a click, as a picture for GETTING-STARTED.md.
stage.width = 1600; stage.height = 1030; stage.background = "#0d0718";
const INK = "#f1eaff", DIM = "#a99bc9", PURPLE = "#a870ff", BLUE = "#00b0ff", PINK = "#ff5e87";
const put = n => stage.add(n);
function words(x, y, s, size, fill, align = "center", weight = 500) { put(text({ x, y, text: s, fontSize: size, fill, align, fontWeight: weight })); }
function arrow(points, color) {
  put(polyline({ points, stroke: color, strokeWidth: 3 }));
  const [a, b] = points.slice(-2), l = Math.hypot(b[0] - a[0], b[1] - a[1]), u = (b[0] - a[0]) / l, v = (b[1] - a[1]) / l;
  put(polyline({ points: [[b[0] - 16 * u - 9 * v, b[1] - 16 * v + 9 * u], b, [b[0] - 16 * u + 9 * v, b[1] - 16 * v - 9 * u]], stroke: color, strokeWidth: 3 }));
}

const X = [170, 540, 930, 1390], C = [PURPLE, PURPLE, BLUE, PINK];
["You", "ph", "e2d", "The project"].forEach((s, i) => {
  put(polyline({ points: [[X[i], 120], [X[i], 1010]], stroke: C[i] + "60", strokeWidth: 2 }));
  put(rect({ x: X[i] - 130, y: 36, width: 260, height: 84, radius: 18, fill: "#1a0f2e", stroke: C[i], strokeWidth: 2.5, glow: 14 }));
  words(X[i], 56, s, 34, INK, "center", 700);
});
function step(a, b, y, s) { words((X[a] + X[b]) / 2, y - 42, s, 27, C[a]); arrow([[X[a], y], [X[b] + (b > a ? -4 : 4), y]], C[a]); }
function note(i, y, s, w) {
  put(rect({ x: X[i] - w / 2, y, width: w, height: 58, radius: 12, fill: "#241440", stroke: C[i], strokeWidth: 1.5 })); words(X[i], y + 12, s, 27, INK);
}
step(0, 1, 200, "click"); step(1, 2, 270, "the place in pixels");
note(2, 300, "which shape is there?", 340);
step(2, 3, 430, 'click on card "parser"');
note(3, 460, "chooses it, shows its words", 390);
step(3, 2, 590, "what changed in the scene");
note(2, 620, "draws the whole picture on the graphics card", 620);
step(2, 1, 760, "the picture"); step(1, 0, 840, "shown in the window");
note(2, 900, "nothing moves any more: no pictures, no cost", 620);
