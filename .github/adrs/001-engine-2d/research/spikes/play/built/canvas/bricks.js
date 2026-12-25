stage.background = { type: "linear", x1: 0, y1: 0, x2: 0, y2: 1, stops: [[0, "#0d0718"], [0.7, "#1c0c38"], [1, "#0d0718"]] };

const ctx = canvas();          // first, so that it lies under the nodes
const colors = ["#ff5e87", "#a870ff", "#00b0ff"];
const R = 16, PW = 230, PH = 24, PY = 900, BW = 168, BH = 46;

const score = stage.add(text({ id: "score", x: 800, y: 22, text: "0", fontSize: 64, fontWeight: 800, align: "center", fill: "#f1eaff", glow: { size: 20, color: "#a870ff", strength: 0.8 } }));
const paddle = stage.add(rect({ id: "paddle", x: 800 - PW / 2, y: PY, width: PW, height: PH, radius: 12, fill: "#00b0ff", glow: 28 }));
const ball = stage.add(circle({ id: "ball", x: 800, y: 600, r: R, fill: "#f1eaff", glow: { size: 36, color: "#ff5e87", strength: 1 } }));

let bricks = [], gone = 0, vx = 0, vy = 0, hold = 0, again = 0;
let trail = [], bits = [], rings = [], flash = 0;

function wall() {
  gone = 0; score.text = "0";
  bricks = Array.from({ length: 24 }, (_, i) => {
    const col = i % 8, row = Math.floor(i / 8);
    return stage.add(rect({
      id: "b" + i, x: 64 + col * (BW + 18), y: 130 + row * (BH + 18), width: BW, height: BH, radius: 10,
      fill: { type: "linear", x1: 0, y1: 0, x2: 0, y2: 1, stops: [[0, colors[row]], [1, colors[row] + "99"]] },
      glow: { size: 16, color: colors[row], strength: 0.6 }
    }));
  });
}

function serve() {
  ball.x = 800; ball.y = 560;
  const a = (Math.random() - 0.5) * 0.9;
  vx = Math.sin(a) * 640; vy = Math.cos(a) * 640;
  hold = 0.6; trail = [];
}

function ring(x, y, color) { rings.push({ x, y, color, age: 0 }); }

function hit(b) {
  bricks.splice(bricks.indexOf(b), 1);
  b.remove();
  score.text = String(++gone);
  score.scale = 1.25; score.to({ scale: 1 }, 200, "ease-out");
  const color = b.glow.color;
  for (let i = 0; i < 22; i++) {
    bits.push({ x: b.x + Math.random() * BW, y: b.y + Math.random() * BH, vx: (Math.random() - 0.5) * 500 + vx * 0.2, vy: (Math.random() - 0.7) * 400, s: 5 + Math.random() * 12, a: Math.random() * 6, color, age: 0 });
  }
  ring(ball.x, ball.y, color);
  flash = 1;
  // a little faster with each brick
  const speed = Math.min(1050, Math.hypot(vx, vy) * 1.02), k = speed / Math.hypot(vx, vy);
  vx *= k; vy *= k;
  if (!bricks.length) again = 2.5;
}

// turns the ball at a box; true if it touched
function bounce(x, y, w, h) {
  const nx = Math.max(x, Math.min(ball.x, x + w)), ny = Math.max(y, Math.min(ball.y, y + h));
  const dx = ball.x - nx, dy = ball.y - ny;
  if (dx * dx + dy * dy > R * R) return false;
  if (Math.abs(dx) > Math.abs(dy)) vx = Math.abs(vx) * Math.sign(dx);
  else vy = Math.abs(vy) * (dy ? Math.sign(dy) : -Math.sign(vy));
  return true;
}

function move(dt) {
  ball.x += vx * dt; ball.y += vy * dt;
  if (ball.x < R) { ball.x = R; vx = Math.abs(vx); ring(0, ball.y, "#a870ff"); }
  if (ball.x > 1600 - R) { ball.x = 1600 - R; vx = -Math.abs(vx); ring(1600, ball.y, "#a870ff"); }
  if (ball.y < R) { ball.y = R; vy = Math.abs(vy); ring(ball.x, 0, "#a870ff"); }
  const b = bricks.find(b => bounce(b.x, b.y, BW, BH));
  if (b) hit(b);
  if (vy > 0 && ball.y < PY + PH && ball.y + R > PY && ball.x > paddle.x - R && ball.x < paddle.x + PW + R) {
    // where it lands on the paddle says where it goes
    const a = Math.max(-1, Math.min(1, (ball.x - paddle.x - PW / 2) / (PW / 2))) * 1.0;
    const speed = Math.hypot(vx, vy);
    vx = Math.sin(a) * speed; vy = -Math.cos(a) * speed;
    ball.y = PY - R;
    ring(ball.x, PY, "#00b0ff");
  }
  if (ball.y > 1000 + R) serve();
}

wall();
serve();

function draw(t) {
  ctx.clearRect(0, 0, 1600, 1000);
  // the ground: a floor of lines that comes nearer
  ctx.lineWidth = 2;
  for (let i = 0; i < 12; i++) {
    const p = (i + (t * 0.6) % 1) / 12, y = 640 + 360 * p * p;
    ctx.strokeStyle = "rgba(168, 112, 255, " + 0.4 * p + ")";
    ctx.beginPath(); ctx.moveTo(0, y); ctx.lineTo(1600, y); ctx.stroke();
  }
  const fade = ctx.createLinearGradient(0, 640, 0, 1000);
  fade.addColorStop(0, "rgba(168, 112, 255, 0)"); fade.addColorStop(1, "rgba(168, 112, 255, 0.4)");
  ctx.strokeStyle = fade;
  for (let i = -12; i <= 12; i++) { ctx.beginPath(); ctx.moveTo(800 + i * 70, 640); ctx.lineTo(800 + i * 210, 1000); ctx.stroke(); }

  ctx.save();
  ctx.globalCompositeOperation = "lighter";
  // the light of the ball
  const reach = 260 + 160 * flash;
  const light = ctx.createRadialGradient(ball.x, ball.y, 0, ball.x, ball.y, reach);
  light.addColorStop(0, "rgba(255, 94, 135, " + (0.35 + 0.3 * flash) + ")");
  light.addColorStop(0.45, "rgba(255, 94, 135, " + (0.1 + 0.1 * flash) + ")");
  light.addColorStop(1, "rgba(255, 94, 135, 0)");
  ctx.fillStyle = light;
  ctx.beginPath(); ctx.arc(ball.x, ball.y, reach, 0, Math.PI * 2); ctx.fill();
  // its trail
  trail.forEach((p, i) => {
    const k = 1 - p.age / 0.4, next = trail[i + 1] || ball;
    ctx.strokeStyle = "rgba(255, 94, 135, " + 0.8 * k * k + ")";
    ctx.lineWidth = 2 * R * k;
    ctx.beginPath(); ctx.moveTo(p.x, p.y); ctx.lineTo(next.x, next.y); ctx.stroke();
  });
  for (const r of rings) {
    const k = r.age / 0.5;
    ctx.globalAlpha = 1 - k; ctx.strokeStyle = r.color; ctx.lineWidth = 8 * (1 - k) + 1;
    ctx.beginPath(); ctx.arc(r.x, r.y, 10 + 110 * (1 - (1 - k) * (1 - k)), 0, Math.PI * 2); ctx.stroke();
  }
  for (const b of bits) {
    ctx.save();
    ctx.globalAlpha = 1 - b.age / 0.9; ctx.fillStyle = b.color;
    ctx.translate(b.x, b.y); ctx.rotate(b.a + b.age * 8);
    ctx.fillRect(-b.s / 2, -b.s / 4, b.s, b.s / 2);
    ctx.restore();
  }
  ctx.restore();
}

onFrame((t, dt) => {
  paddle.x = Math.max(0, Math.min(1600 - PW, pointer.x - PW / 2));
  if (again > 0) { again -= dt; if (again <= 0) { wall(); serve(); } }
  else if (hold > 0) hold -= dt;
  else {
    trail.push({ x: ball.x, y: ball.y, age: 0 });
    // small steps, so that nothing is flown through
    const n = Math.ceil(dt / 0.004);
    for (let i = 0; i < n && hold <= 0 && again <= 0; i++) move(dt / n);
  }
  flash *= Math.exp(-dt * 5);
  for (const p of trail) p.age += dt;
  for (const r of rings) r.age += dt;
  for (const b of bits) { b.age += dt; b.vy += 1100 * dt; b.x += b.vx * dt; b.y += b.vy * dt; }
  trail = trail.filter(p => p.age < 0.4);
  rings = rings.filter(r => r.age < 0.5);
  bits = bits.filter(b => b.age < 0.9);
  draw(t);
});
