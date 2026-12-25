stage.background = "#0d0718";

const sky = stage.add(shader({
  values: { flash: 0, hitX: 0, hitY: 0, hit: 0 },
  code: `
float hash(vec2 p) { return fract(sin(dot(p, vec2(127.1, 311.7))) * 43758.5453); }
float noise(vec2 p) {
  vec2 i = floor(p), f = fract(p);
  f = f * f * (3.0 - 2.0 * f);
  return mix(mix(hash(i), hash(i + vec2(1.0, 0.0)), f.x),
             mix(hash(i + vec2(0.0, 1.0)), hash(i + vec2(1.0, 1.0)), f.x), f.y);
}
float fbm(vec2 p) {
  float sum = 0.0, high = 0.5;
  for (int i = 0; i < 5; i++) {
    sum += high * noise(p);
    p = mat2(1.6, 1.2, -1.2, 1.6) * p + 3.1;
    high *= 0.5;
  }
  return sum;
}
// Thin slanted streaks: one drop in each cell of a tall grid, some cells empty.
float rain(vec2 p, float size, float speed) {
  p.x += p.y * 0.12;
  float column = floor(p.x * size);
  float y = p.y * 1.6 + iTime * speed * (0.8 + 0.4 * hash(vec2(column, size))) + hash(vec2(column, 7.0)) * 9.0;
  float there = step(0.72, hash(vec2(column, floor(y))));
  float across = 1.0 - smoothstep(0.0, 0.22, abs(fract(p.x * size) - 0.5));
  float along = smoothstep(0.0, 0.02, fract(y)) * (1.0 - smoothstep(0.02, 0.16, fract(y)));
  return there * across * along;
}
void mainImage(out vec4 fragColor, in vec2 fragCoord) {
  vec2 uv = fragCoord / iResolution.xy;
  vec2 p = vec2(uv.x * iResolution.x / iResolution.y, uv.y) * 2.6;
  float t = iTime * 0.12;
  vec2 bend = vec2(fbm(p + vec2(t, 0.0)), fbm(p + vec2(5.2, 1.3 - t)));
  float cloud = fbm(p + 2.2 * bend + vec2(t * 1.6, t * 0.4));
  vec3 color = mix(vec3(0.03, 0.015, 0.07), vec3(0.30, 0.14, 0.62), smoothstep(0.25, 0.85, cloud));
  color = mix(color, vec3(0.0, 0.42, 0.78), 0.55 * smoothstep(0.45, 0.85, bend.x) * cloud);
  color += vec3(0.95, 0.28, 0.45) * pow(cloud, 5.0) * 1.6 * bend.y;
  color *= 0.45 + 0.75 * uv.y;
  color += vec3(0.55, 0.50, 1.0) * flash * cloud * cloud * 1.6 * uv.y;
  vec2 far = (uv - vec2(hitX, hitY)) * vec2(iResolution.x / iResolution.y, 1.0);
  color += vec3(1.0, 0.45, 0.65) * hit * cloud * exp(-dot(far, far) * 9.0) * 1.8;
  color += vec3(0.55, 0.75, 1.0) * (0.45 * rain(p, 38.0, 2.6) + 0.22 * rain(p + 3.7, 70.0, 1.9)) * (1.0 + flash);
  fragColor = vec4(color, 1.0);
}`,
}));

stage.add(particles({ x: 0, y: 1000, width: 1600, height: 20, rate: 45, life: [3000, 7000], speed: [60, 240],
  direction: -80, spread: 50, size: [3, 8], sizeEnd: 0, color: "#ff5e87", colorEnd: "#a870ff", blend: "add" }));

// A point of light: white in the middle, then the colour, then nothing.
function soft(rgb) {
  return { type: "radial", cx: 0.5, cy: 0.5, r: 0.5, stops: [[0, "#ffffff"], [0.35, `rgba(${rgb},0.9)`], [1, `rgba(${rgb},0)`]] };
}
const bursts = stage.add(group({ blend: "add" }));

on("pointerdown", e => {
  Object.assign(sky.values, { hitX: e.x / 1600, hitY: 1 - e.y / 1000, hit: 1 });
  const node = bursts.add(group({ x: e.x, y: e.y }));
  const light = node.add(circle({ r: 260, fill: { type: "radial", cx: 0.5, cy: 0.5, r: 0.5,
    stops: [[0, "#ffffff"], [0.2, "#ff5e87"], [1, "rgba(168,112,255,0)"]] } }));
  const ring = node.add(circle({ r: 20, stroke: "#00b0ff", strokeWidth: 8, glow: 30 }));
  // Not a particles node: when its rate goes to 0, the sparks in the air vanish too.
  for (let i = 0; i < 70; i++) {
    const a = Math.random() * 2 * Math.PI, far = 80 + 420 * Math.random();
    const spark = node.add(circle({ r: 8 + 14 * Math.random(), fill: soft(["241,234,255", "255,94,135", "168,112,255", "0,176,255"][i % 4]) }));
    spark.to({ x: far * Math.cos(a), y: far * Math.sin(a) + 90, scale: 0 }, 700 + 1300 * Math.random(), "ease-out");
  }
  light.to({ scale: 0.3, alpha: 0 }, 700, "ease-out");
  ring.to({ r: 320, strokeWidth: 0, alpha: 0 }, 900, "ease-out");
  setTimeout(() => node.remove(), 2500);
});

// Far lightning: two quick flickers, then a pause of a few seconds.
let next = 2;
onFrame((t, dt) => {
  sky.values.hit *= Math.exp(-dt * 3);
  sky.values.flash *= Math.exp(-dt * 6);
  if (t > next) {
    sky.values.flash = 1;
    next = t + (Math.random() < 0.5 ? 0.15 : 2 + Math.random() * 4);
  }
});
