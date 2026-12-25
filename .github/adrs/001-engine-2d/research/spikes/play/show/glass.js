stage.add(shader({ code: `
float hash(vec2 p) { return fract(sin(dot(p, vec2(127.1, 311.7))) * 43758.5453); }
float noise(vec2 p) { vec2 i = floor(p), f = fract(p); f = f * f * (3.0 - 2.0 * f);
  return mix(mix(hash(i), hash(i + vec2(1, 0)), f.x), mix(hash(i + vec2(0, 1)), hash(i + vec2(1, 1)), f.x), f.y); }
void mainImage(out vec4 fragColor, in vec2 fragCoord) {
  vec2 uv = fragCoord / iResolution.y; float v = 0.0, a = 0.5; mat2 m = mat2(0.8, 0.6, -0.6, 0.8);
  for (int i = 0; i < 5; i++) { v += a * noise(uv * 4.0 + iTime * 0.3); uv = m * uv * 2.0; a *= 0.5; }
  vec3 col = mix(vec3(0.05, 0.02, 0.10), vec3(0.66, 0.44, 1.0), smoothstep(0.35, 0.9, v)) + vec3(1.0, 0.37, 0.53) * pow(v, 6.0) * power;
  fragColor = vec4(col, 1.0);
}`, values: { power: 3 } }));
stage.add(circle({ x: 400, y: 500, r: 160, fill: "#ff5e87", glow: 60 }));
stage.add(text({ x: 700, y: 420, text: "over a shader", fontSize: 90, fontWeight: 800 }));
// Bends what is under it, in a box of its own.
stage.add(shader({ x: 250, y: 300, width: 900, height: 420, code: `void mainImage(out vec4 c, in vec2 p) {
  vec2 uv = p / iResolution.xy; float d = distance(p, iResolution.xy * 0.5);
  uv += 0.012 * sin(d * 0.06 - iTime * 6.0); c = texture(iChannel0, uv); }` }));
stage.add(rect({ x: 250, y: 300, width: 900, height: 420, stroke: "#00b0ff", strokeWidth: 2 }));
