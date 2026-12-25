stage.background = "#0d0718";

const sky = stage.add(shader({
  id: "sky", values: { flash: 0, fx: 0.5, fy: 0.5 },
  code: `
float hash(vec2 p) { return fract(sin(dot(p, vec2(127.1, 311.7))) * 43758.5453); }
float noise(vec2 p) {
  vec2 i = floor(p), f = fract(p);
  f = f * f * (3.0 - 2.0 * f);
  return mix(mix(hash(i), hash(i + vec2(1.0, 0.0)), f.x),
             mix(hash(i + vec2(0.0, 1.0)), hash(i + vec2(1.0, 1.0)), f.x), f.y);
}
float fbm(vec2 p) {
  float v = 0.0, a = 0.5;
  for (int i = 0; i < 5; i++) { v += a * noise(p); p = mat2(1.6, 1.2, -1.2, 1.6) * p; a *= 0.5; }
  return v;
}
void mainImage(out vec4 fragColor, in vec2 fragCoord) {
  vec2 uv = fragCoord / iResolution.xy;
  vec2 p = vec2(uv.x * iResolution.x / iResolution.y, uv.y) * 2.6;
  float t = iTime * 0.12;
  vec2 q = vec2(fbm(p + vec2(t, 0.0)), fbm(p + vec2(5.2, 1.3 - t)));
  float c = fbm(p + 2.4 * q + vec2(t * 1.6, -t * 0.4));
  float d = smoothstep(0.25, 0.85, c);
  vec3 col = mix(vec3(0.05, 0.027, 0.094), vec3(0.30, 0.13, 0.55), d);
  col = mix(col, vec3(0.0, 0.42, 0.75), smoothstep(0.45, 0.8, q.x) * 0.55 * d);
  col = mix(col, vec3(1.0, 0.37, 0.53), smoothstep(0.55, 0.85, q.y) * 0.5 * d);
  float far = distance(uv * vec2(1.6, 1.0), vec2(fx, 1.0 - fy) * vec2(1.6, 1.0));
  col += flash * vec3(0.66, 0.6, 1.0) * (0.12 + 0.9 * d * exp(-far * 2.5));
  col *= 0.8 + 0.7 * uv.y;
  fragColor = vec4(col, 1.0);
}`
}));

const ctx = canvas();

stage.add(particles({                      // dust that rises from the hills
  x: 0, y: 900, width: 1600, height: 100, rate: 40, life: [3000, 6000], speed: [30, 110], direction: -80, spread: 50,
  size: [2, 5], sizeEnd: 0, color: "#ff5e87", colorEnd: "#a870ff00", blend: "add"
}));

// rain as streaks
const rain = Array.from({ length: 170 }, () => ({ x: Math.random() * 1900, y: Math.random() * 1000, z: 0.4 + Math.random() * 0.6 }));

let bolt = null, nextBolt = 1.5, now = 0;
let bursts = [];

function flashAt(x, y, power) {
  sky.values.fx = x / 1600; sky.values.fy = y / 1000;
  sky.values.flash = Math.max(sky.values.flash, power);
}

function strike() {
  let x = 200 + Math.random() * 1200, y = -10;
  const points = [[x, y]];
  while (y < 830) { x += (Math.random() - 0.5) * 110; y += 25 + Math.random() * 45; points.push([x, y]); }
  bolt = { points, at: now };
  flashAt(points[4][0], 200, 1.1);
}

stage.on("click", e => {
  const { x, y } = e;
  // the sparks are drawn by hand: a particles node loses all it has when its rate goes to 0
  const sparks = Array.from({ length: 70 }, () => {
    const a = Math.random() * Math.PI * 2, v = 150 + 850 * Math.random();
    return { vx: Math.cos(a) * v, vy: Math.sin(a) * v - 150, life: 0.7 + 1.3 * Math.random(), size: 2 + 5 * Math.random(), color: ["#ffd9e6", "#ff5e87", "#a870ff", "#00b0ff"][Math.floor(Math.random() * 4)] };
  });
  bursts.push({ x, y, at: now, sparks });
  flashAt(x, y, 1.6);
});

// where a spark is after s seconds: slowed by the air, pulled down
function sparkAt(b, p, s) {
  const way = (1 - Math.exp(-2 * s)) / 2;
  return [b.x + p.vx * way, b.y + p.vy * way + 160 * s * s];
}

onFrame((t, dt) => {
  now = t;
  sky.values.flash *= Math.exp(-dt * 4);
  if (t > nextBolt) { strike(); nextBolt = t + 2.5 + Math.random() * 4; }
  ctx.clearRect(0, 0, 1600, 1000);

  if (bolt) {
    const age = t - bolt.at;
    if (age > 0.5) bolt = null;
    else {
      ctx.save();
      ctx.globalAlpha = (1 - age / 0.5) * (Math.sin(age * 70) > -0.4 ? 1 : 0.35);
      ctx.lineJoin = "round"; ctx.shadowColor = "#a870ff"; ctx.shadowBlur = 50;
      ctx.beginPath();
      bolt.points.forEach(([x, y], i) => i ? ctx.lineTo(x, y) : ctx.moveTo(x, y));
      ctx.strokeStyle = "rgba(168, 112, 255, 0.45)"; ctx.lineWidth = 16; ctx.stroke();
      ctx.strokeStyle = "#ffffff"; ctx.lineWidth = 4; ctx.stroke();
      ctx.restore();
    }
  }

  ctx.lineCap = "round";
  for (const r of rain) {
    r.y += 1300 * r.z * dt; r.x -= 260 * r.z * dt;
    if (r.y > 1000) { r.y = -60; r.x = Math.random() * 1900; }
    ctx.strokeStyle = "rgba(150, 190, 255, " + 0.45 * r.z + ")";
    ctx.lineWidth = 2.5 * r.z;
    ctx.beginPath(); ctx.moveTo(r.x, r.y); ctx.lineTo(r.x + 10 * r.z, r.y - 50 * r.z); ctx.stroke();
  }

  // hills
  for (let h = 0; h < 2; h++) {
    ctx.fillStyle = h ? "#0a0512" : "#1a0d30";
    ctx.beginPath(); ctx.moveTo(0, 1000);
    for (let x = 0; x <= 1600; x += 20)
      ctx.lineTo(x, 850 + h * 65 + 40 * Math.sin(x * 0.004 + h * 2) + 18 * Math.sin(x * 0.013 + h * 5));
    ctx.lineTo(1600, 1000); ctx.closePath(); ctx.fill();
  }

  // the light and the rings of the bursts
  bursts = bursts.filter(b => t - b.at < 2);
  ctx.save();
  ctx.globalCompositeOperation = "lighter";
  for (const b of bursts) {
    const age = t - b.at;
    for (const p of b.sparks) {
      const left = 1 - age / p.life;
      if (left <= 0) continue;
      const [x1, y1] = sparkAt(b, p, Math.max(0, age - 0.05)), [x2, y2] = sparkAt(b, p, age);
      ctx.globalAlpha = Math.min(1, left * 1.6);
      ctx.strokeStyle = p.color; ctx.lineWidth = p.size * (0.4 + 0.6 * left);
      ctx.beginPath(); ctx.moveTo(x1, y1); ctx.lineTo(x2 + 0.1, y2); ctx.stroke();
    }
    ctx.globalAlpha = 1;
    const k = age / 1.2;
    if (k >= 1) continue;
    const out = 1 - Math.pow(1 - k, 3), fade = 1 - k;
    const r = 60 + 300 * out;
    const g = ctx.createRadialGradient(b.x, b.y, 0, b.x, b.y, r);
    g.addColorStop(0, "rgba(255, 240, 250, " + fade * fade + ")");
    g.addColorStop(0.3, "rgba(255, 94, 135, " + 0.5 * fade * fade + ")");
    g.addColorStop(1, "rgba(168, 112, 255, 0)");
    ctx.fillStyle = g;
    ctx.beginPath(); ctx.arc(b.x, b.y, r, 0, Math.PI * 2); ctx.fill();
    ctx.strokeStyle = "rgba(0, 176, 255, " + fade + ")";
    ctx.lineWidth = 1 + 6 * fade;
    ctx.beginPath(); ctx.arc(b.x, b.y, 20 + 400 * out, 0, Math.PI * 2); ctx.stroke();
  }
  ctx.restore();
});
