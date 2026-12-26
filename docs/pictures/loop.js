// How an agent checks its work, as a picture for GETTING-STARTED.md.
stage.width = 1600; stage.height = 1130; stage.background = "#0d0718";
const INK = "#f1eaff", DIM = "#a99bc9", PURPLE = "#a870ff", BLUE = "#00b0ff", PINK = "#ff5e87";
const put = n => stage.add(n);
function words(x, y, s, size, fill, align = "center", weight = 500) { put(text({ x, y, text: s, fontSize: size, fill, align, fontWeight: weight })); }
function arrow(points, color) {
  put(polyline({ points, stroke: color, strokeWidth: 3 }));
  const [a, b] = points.slice(-2), l = Math.hypot(b[0] - a[0], b[1] - a[1]), u = (b[0] - a[0]) / l, v = (b[1] - a[1]) / l;
  put(polyline({ points: [[b[0] - 16 * u - 9 * v, b[1] - 16 * v + 9 * u], b, [b[0] - 16 * u + 9 * v, b[1] - 16 * v - 9 * u]], stroke: color, strokeWidth: 3 }));
}

function box(x, y, w, title, more, color) {
  put(rect({ x, y, width: w, height: 110, radius: 18, fill: "#1a0f2e", stroke: color, strokeWidth: 2.5, glow: 14 }));
  words(x + w / 2, y + (more ? 14 : 32), title, 34, INK, "center", 700); if (more) words(x + w / 2, y + 60, more, 27, DIM);
}
box(560, 40, 560, "The agent writes", "or mends the file", PINK);
box(560, 210, 560, "e2d look", "", BLUE);
box(300, 390, 520, "A picture", "moments and sizes", PURPLE);
box(860, 390, 520, "Text", "mistakes, hints, cost", PURPLE);
box(560, 570, 560, "e2d test", "clicks, types, asks", BLUE);
box(560, 740, 560, "Text", "values, changes, ok or wrong", PURPLE);
box(560, 960, 400, "Another agent", "tries to break it", PINK);
box(1160, 960, 380, "You", "look and feel", PURPLE);
box(30, 570, 400, "The checks", "of the engine itself", BLUE);
arrow([[840, 150], [840, 206]], PINK);
arrow([[700, 320], [700, 386]], BLUE); arrow([[980, 320], [980, 386]], BLUE);
arrow([[700, 500], [700, 566]], PURPLE); arrow([[980, 500], [980, 566]], PURPLE);
arrow([[840, 680], [840, 736]], BLUE);
arrow([[760, 850], [760, 956]], PURPLE); words(780, 882, "all is as expected", 27, PURPLE, "left");
arrow([[960, 1015], [1156, 1015]], PINK); words(1058, 970, "nothing", 27, PINK);
arrow([[1120, 795], [1450, 795], [1450, 95], [1124, 95]], PURPLE); words(1290, 750, "wrong", 27, PURPLE);
arrow([[560, 1015], [15, 1015], [15, 95], [556, 95]], PINK); words(290, 970, "found a fault", 27, PINK);
arrow([[430, 625], [556, 625]], BLUE); words(230, 690, "so that it can be trusted", 27, BLUE);
