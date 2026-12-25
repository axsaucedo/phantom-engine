const CX = 800, CY = 430, SIZE = 820;

// r g b: colour; speed: how fast the inside moves; turn: swirl; breathe, pulse, shiver: how much of each
const MOODS = {
  idle:    { r: 0.66, g: 0.44, b: 1.00, speed: 0.25, turn: 0.4, breathe: 1.0, pulse: 0, shiver: 0 },
  working: { r: 0.00, g: 0.69, b: 1.00, speed: 0.80, turn: 2.6, breathe: 0.2, pulse: 0, shiver: 0 },
  blocked: { r: 1.00, g: 0.69, b: 0.13, speed: 0.35, turn: 0.6, breathe: 0.0, pulse: 1, shiver: 0 },
  done:    { r: 0.18, g: 0.90, b: 0.63, speed: 0.20, turn: 0.3, breathe: 0.5, pulse: 0, shiver: 0 },
  error:   { r: 1.00, g: 0.23, b: 0.31, speed: 0.90, turn: 0.8, breathe: 0.0, pulse: 0, shiver: 1 },
};

const code = `
float hash(vec2 p) { return fract(sin(dot(p, vec2(127.1, 311.7))) * 43758.5453); }
float noise(vec2 p) {
  vec2 i = floor(p), f = fract(p);
  f = f * f * (3.0 - 2.0 * f);
  return mix(mix(hash(i), hash(i + vec2(1, 0)), f.x), mix(hash(i + vec2(0, 1)), hash(i + vec2(1, 1)), f.x), f.y);
}
float fbm(vec2 p) {
  float v = 0.0, a = 0.5;
  for (int i = 0; i < 4; i++) { v += a * noise(p); p = p * 2.03 + 7.1; a *= 0.5; }
  return v;
}
void mainImage(out vec4 fragColor, in vec2 fragCoord) {
  vec2 p = (fragCoord * 2.0 - iResolution.xy) / iResolution.y;
  p += shiver * 0.014 * vec2(sin(clock * 53.0), cos(clock * 67.0));
  float d = length(p);
  float ang = atan(p.y, p.x);
  float R = 0.46 + breathe * 0.028 * sin(clock * 1.4) + pulse * 0.04 * pow(0.5 + 0.5 * sin(clock * 4.2), 3.0);
  R += 0.008 * sin(ang * 3.0 + phase * 2.0) + 0.006 * sin(ang * 5.0 - phase * 3.0);
  R += shiver * 0.012 * sin(ang * 23.0 + clock * 40.0);
  float q = d / R;

  // the inside: noise on a disc that is twisted more towards the middle
  float a = turn * (1.0 - q) + phase * 0.7;
  mat2 m = mat2(cos(a), -sin(a), sin(a), cos(a));
  vec2 s = m * p * 4.0;
  float n = fbm(s + fbm(s + vec2(phase * 0.6, -phase * 0.4)) * 1.8);

  vec3 base = vec3(r, g, b);
  float z = sqrt(max(0.0, 1.0 - q * q));
  vec3 body = base * (0.12 + 1.5 * n * n) * (0.45 + 0.7 * z);
  body += base * pow(1.0 - z, 2.0) * 1.1;
  body += vec3(1.0) * pow(max(0.0, n - 0.45) * 1.8, 2.0) * 0.8;
  body += vec3(1.0) * 0.2 * exp(-9.0 * length(p / R - vec2(-0.32, 0.38)));
  body *= 1.0 + pulse * 0.45 * pow(0.5 + 0.5 * sin(clock * 4.2), 3.0);

  float inside = smoothstep(1.02, 0.97, q);
  float halo = exp(-max(d - R, 0.0) * 6.5) * (0.65 + 0.25 * fbm(vec2(ang * 3.0, d * 5.0 - phase)));
  halo *= smoothstep(1.0, 0.7, d) * (1.0 + pulse * 0.5 * sin(clock * 4.2));

  float wave = 0.0;
  if (ripple >= 0.0) {
    float w = R + ripple * 0.55;
    wave = exp(-pow((d - w) * 22.0, 2.0)) * max(0.0, 1.0 - ripple / 1.0) * smoothstep(1.0, 0.85, d);
  }
  vec3 col = mix(base, body, inside);
  col = mix(col, vec3(0.95, 0.92, 1.0), clamp(wave * 0.8, 0.0, 1.0));
  float alpha = clamp(max(inside, halo * 0.8) + wave, 0.0, 1.0);
  fragColor = vec4(min(col, 1.0), alpha);
}`;

stage.background = "#0d0718";

const look = Object.assign({ load: 0 }, MOODS.idle);
const values = Object.assign({ phase: 0, clock: 0, ripple: -1 }, look);
delete values.load; delete values.speed;
const orb = stage.add(shader({ id: "orbLight", x: CX - SIZE / 2, y: CY - SIZE / 2, width: SIZE, height: SIZE, code, values }));
const hit = stage.add(circle({ id: "orb", x: CX, y: CY, r: 190, fill: "rgba(0,0,0,0)" }));
const lightLayer = stage.add(group({}));
const says = stage.add(text({ id: "says", x: 100, width: 1400, y: 865, text: "", fontSize: 44, align: "center", fill: "#f1eaff", alpha: 1 }));

let mood = { state: "idle", load: 0, says: "", waiting: 0 };
function read() {
  try { mood = JSON.parse(readText("mood.json")); } catch (e) { /* half written: keep the last */ }
}
read();
Object.assign(look, MOODS[mood.state] || MOODS.idle, { load: mood.load || 0 });

const lights = [];
let phase = 0, orbit = 0, since = -1, sinceRead = 0;

hit.on("click", () => { since = 0; });

onFrame((t, dt) => {
  sinceRead += dt;
  if (sinceRead > 0.2) { sinceRead = 0; read(); }

  const k = 1 - Math.exp(-dt * 3);
  const target = MOODS[mood.state] || MOODS.idle;
  for (const n in target) look[n] += (target[n] - look[n]) * k;
  look.load += ((mood.load || 0) - look.load) * k;

  // load only speeds up work; the phase is summed, so a change of speed never jumps
  const working = Math.min(1, look.turn / MOODS.working.turn);
  const speed = look.speed * (1 + working * (look.load * 2 - 0.5));
  phase += dt * speed;
  orbit += dt * (0.25 + speed * 0.35);
  if (since >= 0) { since += dt; if (since > 1.2) since = -1; }

  const v = orb.values;
  for (const n of ["r", "g", "b", "turn", "breathe", "pulse", "shiver"]) v[n] = look[n];
  v.phase = phase; v.clock = t; v.ripple = since;

  const want = Math.max(0, mood.waiting | 0);
  while (lights.length < want) {
    const i = lights.length;
    const n = lightLayer.add(circle({ id: "wait" + i, x: CX, y: CY, r: 13, fill: "#f1eaff", glow: { size: 34, color: "#a870ff", strength: 1 }, alpha: 0 }));
    lights.push({ node: n, angle: null });
  }
  const colour = "rgb(" + [look.r, look.g, look.b].map(c => Math.round(c * 255)).join(",") + ")";
  for (let i = lights.length - 1; i >= 0; i--) {
    const l = lights[i], n = l.node;
    const goal = i < want ? i / want * Math.PI * 2 : l.angle;
    if (l.angle === null) l.angle = goal;
    l.angle += Math.atan2(Math.sin(goal - l.angle), Math.cos(goal - l.angle)) * k;
    const a = l.angle + orbit;
    n.x = CX + Math.cos(a) * 290;
    n.y = CY + Math.sin(a) * 290 + Math.sin(t * 2 + i * 1.7) * 8;
    n.glow = { size: 34, color: colour, strength: 1 };
    n.alpha += ((i < want ? 1 : 0) - n.alpha) * k;
    if (i >= want && n.alpha < 0.02 && i === lights.length - 1) { n.remove(); lights.pop(); }
  }

  // the words fade out, change, and fade in
  const next = String(mood.says || "");
  if (says.text !== next) {
    says.alpha = Math.max(0, says.alpha - dt * 3);
    if (says.alpha === 0 || says.text === "") says.text = next;
  } else says.alpha = Math.min(1, says.alpha + dt * 3);
});
