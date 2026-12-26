// The loop of an agent, as a picture for GETTING-STARTED.md.
stage.width = 1600; stage.height = 1130; stage.background = "#0d0718";
const INK = "#f1eaff", DIM = "#a99bc9", PURPLE = "#a870ff", BLUE = "#00b0ff", PINK = "#ff5e87";
const put = n => stage.add(n);
function words(x, y, s, size, fill, align = "center", weight = 500) { put(text({ x, y, text: s, fontSize: size, fill, align, fontWeight: weight })); }
function arrow(points, color) {
  put(polyline({ points, stroke: color, strokeWidth: 3 }));
  const [a, b] = points.slice(-2), l = Math.hypot(b[0] - a[0], b[1] - a[1]), u = (b[0] - a[0]) / l, v = (b[1] - a[1]) / l;
  put(polyline({ points: [[b[0] - 16 * u - 9 * v, b[1] - 16 * v + 9 * u], b, [b[0] - 16 * u + 9 * v, b[1] - 16 * v - 9 * u]], stroke: color, strokeWidth: 3 }));
}

function box(y, title, more, color) {
  put(rect({ x: 480, y, width: 640, height: 110, radius: 18, fill: "#1a0f2e", stroke: color, strokeWidth: 2.5, glow: 14 }));
  words(800, y + (more ? 14 : 32), title, 34, INK, "center", 700); if (more) words(800, y + 60, more, 27, DIM);
}
box(40, "Reads the page, once", "", PURPLE);
box(220, "Writes or mends the file", "", PINK);
box(400, "e2d look", "mistakes, hints and a picture", BLUE);
box(610, "e2d test", "clicks, and compares", BLUE);
box(800, "Another agent", "tries to break it", PINK);
box(980, "You", "look at it, and feel it", PURPLE);
arrow([[800, 150], [800, 216]], PURPLE); arrow([[800, 330], [800, 396]], PINK);
arrow([[800, 510], [800, 606]], BLUE); words(820, 538, "nothing is wrong, and it looks good", 27, BLUE, "left");
arrow([[800, 720], [800, 796]], BLUE); words(820, 738, "all as expected", 27, BLUE, "left");
arrow([[800, 910], [800, 976]], PINK); words(820, 924, "found nothing", 27, PINK, "left");
arrow([[480, 455], [400, 455], [400, 300], [476, 300]], BLUE); words(380, 360, "something is wrong", 27, BLUE, "right");
arrow([[480, 665], [130, 665], [130, 275], [476, 275]], BLUE); words(150, 560, "not as expected", 27, BLUE, "left");
arrow([[1120, 855], [1320, 855], [1320, 275], [1124, 275]], PINK); words(1340, 550, "found a fault", 27, PINK, "left");
