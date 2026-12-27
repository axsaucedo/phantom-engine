// Says of itself where each pixel belongs. Left of the middle: one colour for the whole picture, made from its number. Right: the number of the row.
// It is larger than any window, so that no edge of the stage is seen.
// The size is that of a photo in a frame, since the places below are made for it.
stage.width = 1600; stage.height = 1000;
let n = 0;
// As often as it goes, since the terminal has to fall behind.
stage.fps = 60;
const s = stage.add(shader({ x: -1600, y: -1000, width: 4800, height: 3000, values: { n: 0 }, code: `
void mainImage(out vec4 c, in vec2 p) {
  float y = floor(iResolution.y - p.y);
  if (p.x < iResolution.x * 0.5) c = vec4(floor(n / 65536.0), mod(floor(n / 256.0), 256.0), mod(n, 256.0), 255.0) / 255.0;
  else c = vec4(floor(y / 256.0), mod(y, 256.0), 0.0, 255.0) / 255.0;
}` }));
onFrame(() => { s.values.n = ++n; });
