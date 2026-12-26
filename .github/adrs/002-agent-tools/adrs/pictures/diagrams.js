// The diagrams of proposed-adrs.md: e2d test diagrams.js 1, then "size 100x40", "wait 300" and "shot FILE.png".
stage.width = 1600; stage.background = "#0d0718";
const INK = "#f1eaff", DIM = "#a99bc9", PURPLE = "#a870ff", BLUE = "#00b0ff", PINK = "#ff5e87";
const words = (x, y, s, size, fill) => stage.add(text({ x, y, text: s, fontSize: size, fill, align: "center", fontWeight: size > 30 ? 700 : 500 }));
function box(x, y, w, title, more, color) { stage.add(rect({ x, y, width: w, height: 116, radius: 18, fill: "#1a0f2e", stroke: color, strokeWidth: 2.5, glow: 14 })); words(x + w / 2, y + 16, title, 34, INK); words(x + w / 2, y + 65, more, 27, DIM); }
function arrow(points, color) { stage.add(polyline({ points, stroke: color, strokeWidth: 3 })); const [a, b] = points.slice(-2), l = Math.hypot(b[0] - a[0], b[1] - a[1]), u = (b[0] - a[0]) / l, v = (b[1] - a[1]) / l; stage.add(polyline({ points: [[b[0] - 16 * u - 9 * v, b[1] - 16 * v + 9 * u], b, [b[0] - 16 * u + 9 * v, b[1] - 16 * v - 9 * u]], stroke: color, strokeWidth: 3 })); }
if (args[0] === "1") {
  stage.height = 800;
  box(500, 30, 600, "The script changes a field", "ball.x = 300", PINK);
  arrow([[660, 146], [380, 256]], BLUE); words(400, 170, "only x, y or turn", 27, BLUE);
  arrow([[940, 146], [1220, 256]], PURPLE); words(1210, 170, "anything else", 27, PURPLE);
  box(80, 260, 600, "New: as a number", "place, which field, value", BLUE);
  box(920, 260, 600, "Today: as text", "the whole node, read and built anew", PURPLE);
  arrow([[380, 376], [660, 486]], BLUE); arrow([[1220, 376], [940, 486]], PURPLE);
  box(500, 490, 600, "One scene", "must be the same from both sides", PINK);
  arrow([[800, 606], [800, 666]], PINK); box(500, 670, 600, "One way to draw", "stays as it is", PURPLE);
} else {
  stage.height = 780;
  box(500, 30, 600, "Now: js alone", "about 15 lines", PINK);
  arrow([[800, 146], [800, 216]], PINK);
  box(400, 220, 800, "Round 3: the fair test", "4 tasks, 3 ways, 5 runs each", BLUE);
  arrow([[600, 336], [380, 446]], BLUE); words(350, 360, "clearly better", 27, BLUE);
  arrow([[1000, 336], [1220, 446]], PURPLE); words(1240, 360, "not better", 27, PURPLE);
  box(80, 450, 600, "A decision for you", "which of the tools are built", PINK);
  box(920, 450, 600, "js stays, no more", "the work goes into the game", PURPLE);
  words(800, 640, "What counts as clearly better is written down before the first run.", 29, DIM);
}
