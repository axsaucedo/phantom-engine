// The diagram of game-learnings.md: e2d test layer.js, then "size 100x40", "wait 300" and "shot FILE.png".
stage.width = 1600; stage.background = "#0d0718";
const INK = "#f1eaff", DIM = "#a99bc9", PURPLE = "#a870ff", BLUE = "#00b0ff", PINK = "#ff5e87";
const words = (x, y, s, size, fill) => stage.add(text({ x, y, text: s, fontSize: size, fill, align: "center", fontWeight: size > 30 ? 700 : 500 }));
function box(x, y, w, title, more, color) { stage.add(rect({ x, y, width: w, height: 116, radius: 18, fill: "#1a0f2e", stroke: color, strokeWidth: 2.5, glow: 14 })); words(x + w / 2, y + 16, title, 34, INK); words(x + w / 2, y + 65, more, 27, DIM); }
function arrow(points, color) { stage.add(polyline({ points, stroke: color, strokeWidth: 3 })); const [a, b] = points.slice(-2), l = Math.hypot(b[0] - a[0], b[1] - a[1]), u = (b[0] - a[0]) / l, v = (b[1] - a[1]) / l; stage.add(polyline({ points: [[b[0] - 16 * u - 9 * v, b[1] - 16 * v + 9 * u], b, [b[0] - 16 * u + 9 * v, b[1] - 16 * v - 9 * u]], stroke: color, strokeWidth: 3 })); }
stage.height = 640;
box(60, 30, 460, "Diagram editor", "the next test", PINK); box(570, 30, 460, "home, disk ...", "as they are", PURPLE); box(1080, 30, 460, "Your next tool", "", PURPLE);
arrow([[290, 146], [290, 226]], PINK); arrow([[1310, 146], [1310, 226]], PURPLE);
box(60, 230, 1480, "A layer for user interfaces, in JavaScript", "text field, list and table, button, dialog, focus, rows and columns", BLUE);
arrow([[800, 346], [800, 436]], BLUE); words(1130, 372, "needs only two new things below", 27, BLUE);
box(60, 440, 1480, "The engine", "shapes, motion, hand and keys. New: where a letter stands, and paste", PURPLE);
