// The orb: a ball of slow fire, lit from inside. home.js gives it the numbers of a mood and a clock.
const ORB = `
float hash(vec3 p) { p = fract(p * 0.3183099 + 0.1); p *= 17.0; return fract(p.x * p.y * p.z * (p.x + p.y + p.z)); }
float noise(vec3 p) {
  vec3 i = floor(p), f = fract(p);
  f = f * f * (3.0 - 2.0 * f);
  return mix(mix(mix(hash(i), hash(i + vec3(1, 0, 0)), f.x), mix(hash(i + vec3(0, 1, 0)), hash(i + vec3(1, 1, 0)), f.x), f.y),
             mix(mix(hash(i + vec3(0, 0, 1)), hash(i + vec3(1, 0, 1)), f.x), mix(hash(i + vec3(0, 1, 1)), hash(i + vec3(1, 1, 1)), f.x), f.y), f.z);
}
float fbm(vec3 p) {
  float v = 0.0, a = 0.5;
  for (int i = 0; i < 4; i++) { v += a * noise(p); p = p * 2.03 + 7.1; a *= 0.5; }
  return v;
}
void mainImage(out vec4 fragColor, in vec2 fragCoord) {
  vec2 p = (fragCoord * 2.0 - iResolution.xy) / iResolution.y;
  p += shiver * 0.010 * vec2(sin(clock * 53.0), cos(clock * 67.0));
  float d = length(p), beat = pow(0.5 + 0.5 * sin(clock * 3.6), 3.0);
  vec2 way = p / max(d, 0.001);
  float R = 0.5 + breathe * 0.022 * sin(clock * 1.3) + pulse * 0.035 * beat;
  R += (0.012 + 0.02 * shiver) * (noise(vec3(way * 1.7, phase * 0.9)) - 0.5) + shiver * 0.02 * (noise(vec3(way * 9.0, clock * 6.0)) - 0.5);
  float q = d / R;
  vec3 base = vec3(r, g, b), other = vec3(r2, g2, b2), white = vec3(1.0, 0.96, 1.0);

  // A ball that turns, and whose middle is wound up further than its rim.
  float z = sqrt(max(0.0, 1.0 - q * q)), wind = turn * (1.0 - q) + phase * 0.5, turned = phase * 0.6;
  vec2 s = mat2(cos(wind), -sin(wind), sin(wind), cos(wind)) * p / R;
  vec3 v = vec3(s.x * cos(turned) + z * sin(turned), s.y, z * cos(turned) - s.x * sin(turned));
  float bend = fbm(v * 1.7 + vec3(0.0, phase * 0.35, 0.0));
  float f = fbm(v * 2.1 + bend * 2.4 - vec3(phase * 0.2));
  float vein = pow(1.0 - abs(2.0 * f - 1.0), 9.0);
  vec3 body = mix(base * 0.10, mix(base, other, smoothstep(0.35, 0.7, bend)), smoothstep(0.3, 0.75, f)) * (0.5 + 0.7 * z);
  body += mix(other, white, 0.45) * vein * (0.35 + 0.5 * z);
  body += base * pow(1.0 - z, 2.2) * 1.15 + mix(base, white, 0.6) * pow(1.0 - z, 7.0) * 0.7;
  body += white * 0.16 * exp(-7.0 * length(p / R - vec2(-0.36, 0.42)));
  body *= 1.0 + pulse * 0.5 * beat;

  // What is brighter than bright goes to white and keeps its hue: amber must not become yellow.
  float top = max(body.r, max(body.g, body.b));
  if (top > 1.0) body = mix(body / top, white, min(0.6, (top - 1.0) * 0.35));

  float inside = smoothstep(1.012, 0.985, q), out_ = max(d - R, 0.0);
  float flame = fbm(vec3(way * 1.8, phase * 0.5 - out_ * 2.0));
  float halo = (exp(-out_ * 15.0) * 0.55 + exp(-out_ * 5.0) * (0.12 + 0.75 * flame * flame)) * (1.0 + pulse * 0.6 * (beat - 0.4));
  halo *= smoothstep(1.0, 0.62, d);
  float wave = ripple < 0.0 ? 0.0 : exp(-pow((d - R - ripple * 0.5) * 26.0, 2.0)) * (1.0 - ripple) * smoothstep(1.0, 0.85, d) * 0.7;
  vec3 col = mix(mix(base, other, 0.35 * smoothstep(0.4, 0.7, flame)), body, inside);
  col = mix(col, mix(base, white, 0.6), wave);
  // A grain of half a step, or a faint light shows rings.
  float a = max(inside, halo) + wave * (1.0 - inside) + (hash(vec3(fragCoord, 1.0)) - 0.5) / 160.0 * (1.0 - inside) * step(0.004, halo);
  fragColor = vec4(min(col, 1.0), clamp(a, 0.0, 1.0));
}`;
