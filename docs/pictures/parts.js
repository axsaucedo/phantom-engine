// The diagram of GETTING-STARTED.md: e2d test docs/pictures/parts.js, then "size 100x31", "wait 500" and "shot FILE.png".
stage.width = 1600; stage.height = 820;
const box = (id, x, y, w, title, sub, color) => stage.add(group({ id, x, y }, [
  rect({ width: w, height: 130, radius: 18, fill: "#1a0f30", stroke: color, strokeWidth: 2, glow: { size: 18, color, strength: 0.5 } }),
  text({ x: 24, y: 24, text: title, fontSize: 30, fontWeight: 700, fill: "#f1eaff" }),
  text({ x: 24, y: 72, width: w - 40, text: sub, fontSize: 21, fill: "#b9a9dd" })]));
const line = (points, words, x, y, color) => {
  stage.add(polyline({ points, stroke: color, strokeWidth: 3 }));
  const [a, b] = points.slice(-2), r = Math.atan2(b[1] - a[1], b[0] - a[0]), p = d => [b[0] - 16 * Math.cos(r + d), b[1] - 16 * Math.sin(r + d)];
  stage.add(polyline({ points: [p(0.5), b, p(-0.5)], stroke: color, strokeWidth: 3 }));
  stage.add(text({ x, y, text: words, fontSize: 21, fill: color }));
};
const PURPLE = "#a870ff", BLUE = "#00b0ff", PINK = "#ff5e87";
stage.add(text({ x: 60, y: 36, text: "The parts and what flows between them", fontSize: 38, fontWeight: 700, fill: "#f1eaff" }));
box("data", 60, 140, 380, "What it shows", "ph, session files, a folder, make", PURPLE);
box("app", 610, 140, 380, "A project", "dashboard, timeline, disk, monitor", PINK);
box("engine", 610, 420, 380, "e2d", "draws, and knows what is hit", BLUE);
box("ph", 610, 650, 380, "ph and Ghostty", "the pane and the window", PURPLE);
box("agent", 1160, 420, 380, "An agent", "e2d look and e2d test", PINK);
line([[440, 205], [606, 205]], "facts", 498, 168, PURPLE);
line([[740, 270], [740, 416]], "a scene of shapes", 540, 330, PINK);
line([[860, 420], [860, 274]], "clicks, keys, sizes", 880, 330, BLUE);
line([[740, 550], [740, 646]], "whole pictures", 578, 585, BLUE);
line([[860, 650], [860, 554]], "mouse and keys", 880, 585, PURPLE);
line([[990, 485], [1156, 485]], "a sheet, hints", 1034, 448, BLUE);
line([[1350, 420], [1350, 205], [994, 205]], "mends the code", 1085, 168, PINK);
