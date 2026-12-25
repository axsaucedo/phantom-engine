//! The same effects in the language of Shadertoy, for a pass over the picture on the graphics card.

const NEON: &str = "vec3 neon(float a) { float t = fract(a) * 3.0; vec3 B = vec3(0.0, 0.69, 1.0), P = vec3(1.0, 0.369, 0.529), V = vec3(0.659, 0.439, 1.0);
  return t < 1.0 ? mix(B, P, t) : t < 2.0 ? mix(P, V, t - 1.0) : mix(V, B, t - 2.0); }\n";

/// The text for a letter, without what it shares with others.
pub fn code(what: char) -> Option<String> {
    let own = match what {
        'g' => "void mainImage(out vec4 o, in vec2 p) {
  vec2 uv = p / iResolution.xy; vec3 g = vec3(0);
  for (int l = 3; l < 7; l++) for (int k = 0; k < 4; k++) {
    vec2 off = vec2(k < 2 ? -0.5 : 0.5, k % 2 == 0 ? -0.5 : 0.5) * exp2(float(l));
    g += max(textureLod(iChannel0, uv + off / iResolution.xy, float(l)).rgb - 0.12, 0.0) * (l < 5 ? 0.06 : 0.2);
  }
  o = vec4(texture(iChannel0, uv).rgb + g, 1); }",
        'b' => "void mainImage(out vec4 o, in vec2 p) {
  vec3 s = vec3(0); float all = 0.0;
  for (int y = -3; y <= 3; y++) for (int x = -3; x <= 3; x++) {
    float k = exp(-float(x * x + y * y) / 6.0); all += k;
    s += k * textureLod(iChannel0, (p + vec2(x, y) * 5.0) / iResolution.xy, 2.0).rgb;
  }
  o = vec4(s / all, 1); }",
        'p' => "void mainImage(out vec4 o, in vec2 p) {
  float t = iTime, v = sin(p.x * 0.006 + t) + sin(p.y * 0.008 - t * 0.7) + sin((p.x + p.y) * 0.005 + t * 0.5) + sin(length(p) * 0.007 - t);
  o = vec4(texture(iChannel0, p / iResolution.xy).rgb + neon(v * 0.2) * max(0.0, 0.12 + 0.05 * v), 1); }",
        'w' => "void mainImage(out vec4 o, in vec2 p) {
  vec2 d = p - iMouse.xy; float r = max(length(d), 1.0), k = 1.0 - min(r / 320.0, 1.0);
  float a = sin(r * 0.06 - iTime * 6.0) * 14.0 * k * k;
  o = vec4(texture(iChannel0, (p + d / r * a) / iResolution.xy).rgb + max(a, 0.0) * 3.0 / 255.0, 1); }",
        'l' => "void mainImage(out vec4 o, in vec2 p) {
  vec3 s = vec3(0);
  for (int i = 0; i < 64; i++) s += max(textureLod(iChannel0, mix(p, iMouse.xy, float(i) / 128.0) / iResolution.xy, 2.0).rgb - 0.235, 0.0);
  o = vec4(texture(iChannel0, p / iResolution.xy).rgb + s / 64.0 * 2.2, 1); }",
        'c' => "float grain(uvec2 p, uint s) { return float((((p.x * 73856093u) ^ (p.y * 19349663u) ^ (s * 83492791u)) * 0x9e3779b1u) >> 28u) / 255.0; }
void mainImage(out vec4 o, in vec2 p) {
  vec2 uv = p / iResolution.xy, d = vec2((uv.x - 0.5) * 0.006, 0);
  o = vec4(texture(iChannel0, uv - d).r, texture(iChannel0, uv).g, texture(iChannel0, uv + d).b, 1) + grain(uvec2(p), uint(iTime * 24.0)); }",
        'm' => "vec4 b[8];
float map(vec3 p) { float d = 1e9;
  for (int i = 0; i < 8; i++) { float e = distance(p, b[i].xyz) - b[i].w, k = clamp(0.5 + 0.5 * (e - d) / 60.0, 0.0, 1.0); d = mix(e, d, k) - 60.0 * k * (1.0 - k); }
  return d; }
void mainImage(out vec4 o, in vec2 p) {
  o = texture(iChannel0, p / iResolution.xy); bool near = false;
  for (int j = 0; j < 8; j++) { float i = float(j);
    b[j] = vec4(iResolution.xy * (0.5 + vec2(0.4, 0.38) * sin(vec2(iTime * 0.3 + i * 2.1, iTime * 0.37 + i * 1.3))), 60.0 * sin(iTime * 0.5 + i), iResolution.y * (0.08 + 0.05 * abs(sin(i * 1.7))));
    near = near || distance(p, b[j].xy) < b[j].w + 60.0; }
  if (!near) return;
  vec3 q = vec3(p, 300);
  for (int i = 0; i < 40 && q.z > -300.0; i++) {
    float d = map(q);
    if (d < 0.5) {
      vec3 n = normalize(vec3(map(q + vec3(1, 0, 0)), map(q + vec3(0, 1, 0)), map(q + vec3(0, 0, 1))) - d);
      vec3 c = texture(iChannel0, (p - n.xy * 50.0) / iResolution.xy).rgb * 0.9 + neon((p.x + iResolution.y - p.y) / 900.0) * pow(max(1.0 - n.z, 0.0), 3.0);
      o = vec4(c + pow(max(dot(n, vec3(-0.4, 0.6, 0.69)), 0.0), 60.0) * 0.78, 1); return;
    }
    q.z -= d;
  } }",
        _ => return None,
    };
    Some(NEON.to_string() + own)
}
