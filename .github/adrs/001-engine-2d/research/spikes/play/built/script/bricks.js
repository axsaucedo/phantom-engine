stage.background = { type: "radial", cx: 0.5, cy: 0.3, r: 0.9, stops: [[0, "#21103f"], [1, "#0d0718"]] };

const W = 1600, R = 16, SPEED = 850, PADDLE_Y = 910;
const COLORS = ["#ff5e87", "#a870ff", "#00b0ff"];

stage.add(particles({ width: W, height: 1000, rate: 14, life: [3000, 6000], speed: [10, 40], direction: -90, spread: 60,
  size: [2, 5], sizeEnd: 0, color: "#a870ff", colorEnd: "#00b0ff", alpha: 0.5 }));
const count = stage.add(text({ id: "score", x: 60, y: 36, text: "0", fontSize: 64, fontWeight: 700, fill: "#f1eaff" }));
const label = stage.add(text({ x: 60, y: 62, text: "of 24", fontSize: 30, fill: "#a870ff" }));
const note = stage.add(text({ x: W / 2, y: 560, text: "", fontSize: 44, fontWeight: 600, align: "center", fill: "#f1eaff", glow: 20 }));

const TAIL = 30, trail = [];
let been = [];                         // where the ball was, a few units apart, newest first
for (let i = 0; i < TAIL; i++)
  trail.push(stage.add(circle({ x: W / 2, y: 700, r: R * (1 - i / TAIL), fill: "#ff5e87", alpha: 0.22 * (1 - i / TAIL), blend: "add" })));
const effects = stage.add(group({}));
const paddle = stage.add(rect({ id: "paddle", x: W / 2, y: PADDLE_Y, width: 240, height: 26, radius: 13, pivot: [120, 0],
  fill: { type: "linear", x1: 0, y1: 0, x2: 1, y2: 0, stops: [[0, "#00b0ff"], [1, "#a870ff"]] }, glow: { size: 34, color: "#a870ff", strength: 1 } }));
const ball = stage.add(circle({ id: "ball", x: W / 2, y: 700, r: R, fill: "#f1eaff", glow: { size: 40, color: "#ff5e87", strength: 1 } }));

const colors = new Map();
let bricks = [], gone = 0, vx = 0, vy = 0;

function build() {
  for (let i = 0; i < 24; i++) {
    const color = COLORS[Math.floor(i / 8)];
    const b = stage.add(rect({ id: "b" + i, x: 78 + (i % 8) * 182, y: 160 + Math.floor(i / 8) * 76, width: 170, height: 60, radius: 12,
      fill: { type: "linear", x1: 0, y1: 0, x2: 0, y2: 1, stops: [[0, color], [1, "#2a1650"]] }, stroke: color, strokeWidth: 3, glow: { size: 16, color, strength: 0.7 }, alpha: 0 }));
    colors.set(b, color);
    setTimeout(() => b.to({ alpha: 1 }, 200, "ease-out"), i * 25);
    bricks.push(b);
  }
  effects.toFront();
  gone = 0;
  showScore();
}
function showScore() {
  count.text = String(gone);
  label.x = 60 + textWidth(count.text, 64, 700) + 16;
}
function start() {
  ball.set({ x: W / 2, y: 700, scale: 0 });
  been = Array(TAIL).fill([ball.x, ball.y]);
  vx = vy = 0;
  ball.to({ scale: 1 }, 400, "elastic");
  setTimeout(() => aim((Math.random() - 0.5) * 60), 600);
}
// 0 degrees is straight up.
function aim(degrees) {
  vx = SPEED * Math.sin(degrees * Math.PI / 180);
  vy = -SPEED * Math.cos(degrees * Math.PI / 180);
}

function hit(b) {
  bricks = bricks.filter(o => o !== b);
  b.remove();
  gone++;
  showScore();
  count.to({ scale: 1.25 }, 60).then(() => count.to({ scale: 1 }, 200, "ease-out"));
  sparks(b.x, b.y, b.width, b.height, colors.get(b));
  if (!bricks.length) note.text = "All gone. Click to play again.";
}
// Not a particles node: when its rate goes to 0, the sparks in the air vanish too.
function sparks(x, y, width, height, color) {
  for (let i = 0; i < 26; i++) {
    const a = Math.random() * 2 * Math.PI, far = 40 + 160 * Math.random();
    const s = effects.add(circle({ x: x + width * Math.random(), y: y + height * Math.random(), r: 3 + 6 * Math.random(), fill: i % 3 ? color : "#f1eaff", blend: "add" }));
    s.to({ x: s.x + far * Math.cos(a), y: s.y + far * Math.sin(a) + 60, scale: 0 }, 400 + 500 * Math.random(), "ease-out").then(() => s.remove());
  }
}

function bounceOff(b) {
  const dx = ball.x - Math.max(b.x, Math.min(b.x + b.width, ball.x));
  const dy = ball.y - Math.max(b.y, Math.min(b.y + b.height, ball.y));
  if (dx * dx + dy * dy > R * R) return false;
  // The side that is less deep in is the one it came through.
  const inX = b.width / 2 + R - Math.abs(ball.x - b.x - b.width / 2);
  const inY = b.height / 2 + R - Math.abs(ball.y - b.y - b.height / 2);
  if (inX < inY) vx = Math.abs(vx) * Math.sign(ball.x - b.x - b.width / 2);
  else vy = Math.abs(vy) * Math.sign(ball.y - b.y - b.height / 2);
  return true;
}

function step(dt) {
  ball.x += vx * dt;
  ball.y += vy * dt;
  if (ball.x < R) { ball.x = R; vx = Math.abs(vx); }
  if (ball.x > W - R) { ball.x = W - R; vx = -Math.abs(vx); }
  if (ball.y < R) { ball.y = R; vy = Math.abs(vy); }
  const brick = bricks.find(bounceOff);
  if (brick) hit(brick);
  const off = ball.x - paddle.x;
  if (vy > 0 && ball.y > PADDLE_Y - R && ball.y < PADDLE_Y + 26 && Math.abs(off) < 120 + R) {
    ball.y = PADDLE_Y - R;
    aim(off / 136 * 58);
    paddle.to({ y: PADDLE_Y + 12 }, 50).then(() => paddle.to({ y: PADDLE_Y }, 200, "ease-out"));
  }
  if (ball.y > 1000 + R) start();
}

on("pointermove", e => paddle.x = Math.max(120, Math.min(W - 120, e.x)));
on("pointerdown", () => {
  if (bricks.length) return;
  note.text = "";
  build();
});
onFrame((t, dt) => {
  // Small steps, so that a slow frame does not carry the ball through a brick.
  const steps = Math.ceil(dt * SPEED / 8);
  for (let i = 0; i < steps; i++) {
    step(dt / steps);
    been.unshift([ball.x, ball.y]);
  }
  been.length = TAIL;
  trail.forEach((c, i) => c.set({ x: been[i][0], y: been[i][1] }));
});

build();
start();
