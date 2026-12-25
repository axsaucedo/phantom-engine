// Everything on the graphics card from a script, with the WebGPU that is in Deno. Shapes are ours: a rounded box, a disc and a line as formulas,
// and a filled path through the stencil. There is no text: WebGPU has none, and Deno has no canvas that draws letters.
// deno run --no-remote --allow-read=DIR --allow-write=OUT webgpu.ts SCALE EFFECT FRAMES OUT
import process from "node:process"
const [K, FX, N, OUT] = [+Deno.args[0], +Deno.args[1], +Deno.args[2], Deno.args[3]]
const s = JSON.parse(Deno.readTextFileSync(new URL("scene.json", import.meta.url)))
const W = s.w * K | 0, H = s.h * K | 0, w4 = W >> 2, h4 = H >> 2
const dev = await (await navigator.gpu.requestAdapter())!.requestDevice()
dev.addEventListener("uncapturederror", (e: any) => { console.log(e.message ?? e.error); Deno.exit(1) })
const U = GPUBufferUsage, X = GPUTextureUsage, format = "rgba8unorm"

const shapes = `
struct Frame { size: vec2f, k: f32, t: f32 }
@group(0) @binding(0) var<uniform> f: Frame;
@group(0) @binding(1) var pic: texture_2d<f32>;
@group(0) @binding(2) var smooth_: sampler;
struct Shape { @location(0) at: vec4f, @location(1) a: vec4f, @location(2) b: vec4f, @location(3) how: vec4f } // how: kind, radius or width, turn, length so far
struct V { @builtin(position) pos: vec4f, @location(0) p: vec2f, @location(1) @interpolate(flat) reach: vec2f, /* "half" is a type in Metal: with that name Deno fails without a word */ @location(2) @interpolate(flat) a: vec4f,
  @location(3) @interpolate(flat) b: vec4f, @location(4) @interpolate(flat) how: vec4f, @location(5) world: vec2f }
fn place(p: vec2f) -> vec4f { return vec4f(p.x / f.size.x * 2 - 1, 1 - p.y / f.size.y * 2, 0, 1); }
@vertex fn vs(@builtin(vertex_index) i: u32, s: Shape) -> V {
  let c = vec2f(f32(i & 1), f32(i >> 1)) * 2 - 1;
  var v: V;
  v.reach = s.at.zw; v.a = s.a; v.b = s.b; v.how = s.how;
  v.p = c * (s.at.zw + select(1.5, 40.0, s.how.x == 0 || s.how.x == 4)); // room for the soft edge, and for the glow
  let turn = vec2f(cos(s.how.z), sin(s.how.z));
  v.world = s.at.xy + vec2f(v.p.x * turn.x - v.p.y * turn.y, v.p.x * turn.y + v.p.y * turn.x);
  v.pos = place(v.world);
  return v;
}
fn neon(p: vec2f) -> vec3f {
  let x = fract((p.x + p.y) / 900 + f.t * 0.1) * 3;
  let c = array(vec3f(0, .69, 1), vec3f(1, .369, .529), vec3f(.659, .439, 1));
  return mix(c[u32(x) % 3], c[(u32(x) + 1) % 3], fract(x));
}
fn box(p: vec2f, h: vec2f, r: f32) -> f32 { let q = abs(p) - h + r; return length(max(q, vec2f(0))) + min(max(q.x, q.y), 0) - r; }
fn edge(d: f32) -> f32 { return clamp(.5 - d * f.k, 0, 1); }
@fragment fn fs(v: V) -> @location(0) vec4f {
  switch u32(v.how.x) {
    case 0: { // the light of a card, added
      let d = abs(box(v.p, v.reach, v.how.y));
      return vec4f(neon(v.world) * .6 * exp(-d * d / 200), 0);
    }
    case 1: { // a card
      let d = box(v.p, v.reach, v.how.y);
      let c = mix(mix(v.a, v.b, v.p.y / v.reach.y * .5 + .5).rgb, neon(v.world), edge(abs(d) - 1.5));
      let a = edge(d - 1.5);
      return vec4f(c * a, a);
    }
    case 2: { return v.a * edge(length(v.p) - v.how.y); }
    case 3: { // a piece of a line, with dashes if b says so
      let d = length(vec2f(max(abs(v.p.x) - v.reach.x, 0), v.p.y)) - v.how.y;
      let l = (v.how.w + v.p.x) % max(v.b.x + v.b.y, 1);
      let on = select(1.0, edge(l - v.b.x) * edge(-l), v.b.x > 0);
      let c = select(v.a, vec4f(neon(v.world), 1), v.a.a == 0);
      return c * edge(d) * on;
    }
    case 4: { // the light of a link. Pieces touch, so each lights only what is beside it
      return vec4f(neon(v.world) * .6 * exp(-v.p.y * v.p.y / 200) * step(abs(v.p.x), v.reach.x), 0);
    }
    default: { return textureSampleLevel(pic, smooth_, v.p / v.reach * .5 + .5, 0) * edge(box(v.p, v.reach, 0)); }
  }
}
@vertex fn fan(@location(0) p: vec2f) -> @builtin(position) vec4f { return place(p); }
@fragment fn plain() -> @location(0) vec4f { return vec4f(${rgba(s.path.fill, s.path.alpha)}); }
`
const passes = `
@group(0) @binding(0) var a: texture_2d<f32>;
@group(0) @binding(1) var b: texture_2d<f32>;
@group(0) @binding(2) var smooth_: sampler;
@group(0) @binding(3) var<uniform> how: vec4f; // step x and y, scale, time
struct V { @builtin(position) pos: vec4f, @location(0) u: vec2f }
@vertex fn vs(@builtin(vertex_index) i: u32) -> V { let u = vec2f(f32(i & 1), f32(i >> 1)) * 2; return V(vec4f(u.x * 2 - 1, 1 - u.y * 2, 0, 1), u); }
@fragment fn ripple(v: V) -> @location(0) vec4f {
  let z = vec2f(textureDimensions(a)); let p = (v.u - .5) * z / how.z; let r = length(p);
  return textureSampleLevel(a, smooth_, v.u + p / max(r, 1) * 14 * sin(r / 22 - how.w * 6) * exp(-r / 500) * how.z / z, 0);
}
@fragment fn blur(v: V) -> @location(0) vec4f {
  var c = vec4f(0); var n = 0.0;
  for (var i = -8; i <= 8; i++) { let w = exp(-f32(i * i) / 24); c += max(textureSampleLevel(a, smooth_, v.u + how.xy * f32(i), 0) - .25, vec4f(0)) * w; n += w; }
  return c / n;
}
@fragment fn soften(v: V) -> @location(0) vec4f {
  var c = vec4f(0); var n = 0.0;
  for (var i = -8; i <= 8; i++) { let w = exp(-f32(i * i) / 24); c += textureSampleLevel(a, smooth_, v.u + how.xy * f32(i), 0) * w; n += w; }
  return c / n;
}
@fragment fn add(v: V) -> @location(0) vec4f { return vec4f((textureSampleLevel(a, smooth_, v.u, 0) + textureSampleLevel(b, smooth_, v.u, 0) * .8).rgb, 1); }
`
function rgba(hex: string, a = 1) { return [1, 3, 5].map(i => parseInt(hex.slice(i, i + 2), 16) / 255 * a).concat(a) }

// The scene as numbers: 16 for each shape, in the order in which they lie on each other.
const still: number[] = [], line = (x0: number, y0: number, x1: number, y1: number, kind: number, width: number, a: number[], b: number[], far: number) => {
  const l = Math.hypot(x1 - x0, y1 - y0)
  still.push((x0 + x1) / 2, (y0 + y1) / 2, l / 2, kind == 4 ? 0 : width, ...a, ...b, kind, width, Math.atan2(y1 - y0, x1 - x0), far + l / 2)
  return far + l
}
const zero = [0, 0, 0, 0], bends = s.links.map((l: number[]) => Array.from({length: 33}, (_, i) => {
  const t = i / 32, u = 1 - t, at = (o: number) => u * u * u * l[o] + 3 * u * u * t * l[2 + o] + 3 * u * t * t * l[4 + o] + t * t * t * l[6 + o]
  return [at(0), at(1)]
}))
const count = () => still.length / 16
for (const kind of [4, 3]) {
  if (kind == 4) for (const c of s.cards) still.push(c.x + c.w / 2, c.y + c.h / 2, c.w / 2, c.h / 2, ...zero, ...zero, 0, c.r, 0, 0)
  for (const b of bends) for (let i = 0; i < 32; i++) line(...(b[i] as [number, number]), ...(b[i + 1] as [number, number]), kind, 2, zero, zero, 0)
}
const dots = count()
for (const d of s.dots) still.push(d.x, d.y, d.r, d.r, ...rgba(d.fill, d.alpha), ...zero, 2, d.r, 0, 0)
const after = count(), pts = s.path.points
pts.reduce((far: number, p: number[], i: number) => line(p[0], p[1], ...(pts[(i + 1) % 500] as [number, number]), 3, s.path.width / 2, rgba(s.path.stroke), [...s.path.dash, 0, 0], far), 0)
const q = s.picture
still.push(q.x, q.y, q.size * q.scale / 2, q.size * q.scale / 2, ...zero, ...zero, 5, 0, q.turn, 0)
for (const c of s.cards) still.push(c.x + c.w / 2, c.y + c.h / 2, c.w / 2, c.h / 2, ...rgba(c.top), ...rgba(c.bottom), 1, c.r, 0, 0)
const data = new Float32Array(still)
const fan = new Float32Array(pts.flatMap((p: number[], i: number) => [s.w / 2, s.h / 2, ...p, ...pts[(i + 1) % 500]]).concat([0, 0, s.w * 2, 0, 0, s.h * 2]))

const buffer = (size: number, usage: number) => dev.createBuffer({size, usage: usage | U.COPY_DST})
const vb = buffer(data.byteLength, U.VERTEX), fb = buffer(fan.byteLength, U.VERTEX), ub = buffer(16, U.UNIFORM)
dev.queue.writeBuffer(fb, 0, fan)
const texture = (w: number, h: number, usage: number, f = format) => dev.createTexture({size: [w, h], format: f as GPUTextureFormat, usage})
const both = X.RENDER_ATTACHMENT | X.TEXTURE_BINDING | X.COPY_SRC
const drawn = texture(W, H, both), bent = texture(W, H, both), last = texture(W, H, both), one = texture(w4, h4, both), two = texture(w4, h4, both)
const mask = texture(W, H, X.RENDER_ATTACHMENT, "stencil8"), pic = texture(q.size, q.size, X.TEXTURE_BINDING | X.COPY_DST)
const px = new Uint8Array(q.size ** 2 * 4), m = q.size / 2
for (let i = 0; i < q.size ** 2; i++) {
  const x = i % q.size, y = i / q.size | 0, d = Math.hypot(x - m, y - m)
  px.set([128 + 127 * Math.sin(d / 6), ((x >> 4) + (y >> 4)) % 2 ? 60 : 20, 255 - d / 2, 255], i * 4)
}
dev.queue.writeTexture({texture: pic}, px, {bytesPerRow: q.size * 4}, [q.size, q.size])
const smooth = dev.createSampler({magFilter: "linear", minFilter: "linear"})

const mod = dev.createShaderModule({code: shapes}), post = dev.createShaderModule({code: passes})
const over: GPUBlendState = {color: {srcFactor: "one", dstFactor: "one-minus-src-alpha"}, alpha: {srcFactor: "one", dstFactor: "one-minus-src-alpha"}}
const layout = dev.createBindGroupLayout({entries: [
  {binding: 0, visibility: 3, buffer: {}}, {binding: 1, visibility: 2, texture: {}}, {binding: 2, visibility: 2, sampler: {}}]})
const pipe = (vertex: string, fragment: string, stencil: object, writes: number, blend = over) => dev.createRenderPipeline({
  layout: dev.createPipelineLayout({bindGroupLayouts: [layout]}),
  vertex: {module: mod, entryPoint: vertex, buffers: vertex == "fan" ? [{arrayStride: 8, attributes: [{shaderLocation: 0, offset: 0, format: "float32x2"}]}]
    : [{arrayStride: 64, stepMode: "instance", attributes: [0, 1, 2, 3].map(i => ({shaderLocation: i, offset: i * 16, format: "float32x4" as const}))}]},
  fragment: {module: mod, entryPoint: fragment, targets: [{format, blend, writeMask: writes}]},
  primitive: {topology: vertex == "fan" ? "triangle-list" : "triangle-strip"},
  depthStencil: {format: "stencil8", depthWriteEnabled: false, depthCompare: "always", stencilFront: stencil, stencilBack: stencil},
})
const shape = pipe("vs", "fs", {}, 15), count2 = pipe("fan", "plain", {passOp: "invert"}, 0), cover = pipe("fan", "plain", {compare: "not-equal", passOp: "zero"}, 15)
const group = dev.createBindGroup({layout, entries: [{binding: 0, resource: {buffer: ub}}, {binding: 1, resource: pic.createView()}, {binding: 2, resource: smooth}]})
const step = (entryPoint: string, a: GPUTexture, b: GPUTexture, to: GPUTexture, x: number, y: number) => {
  const layout = dev.createBindGroupLayout({entries: [{binding: 0, visibility: 2, texture: {}}, {binding: 1, visibility: 2, texture: {}}, {binding: 2, visibility: 2, sampler: {}}, {binding: 3, visibility: 2, buffer: {}}]})
  const p = dev.createRenderPipeline({layout: dev.createPipelineLayout({bindGroupLayouts: [layout]}), vertex: {module: post, entryPoint: "vs"}, fragment: {module: post, entryPoint, targets: [{format}]}})
  const how = buffer(16, U.UNIFORM)
  const g = dev.createBindGroup({layout, entries: [{binding: 0, resource: a.createView()}, {binding: 1, resource: b.createView()}, {binding: 2, resource: smooth}, {binding: 3, resource: {buffer: how}}]})
  return (e: GPUCommandEncoder, t: number) => {
    dev.queue.writeBuffer(how, 0, new Float32Array([x, y, K, t]))
    const r = e.beginRenderPass({colorAttachments: [{view: to.createView(), loadOp: "clear", storeOp: "store"}]})
    r.setPipeline(p), r.setBindGroup(0, g), r.draw(3), r.end()
  }
}
const chain = FX ? [step("ripple", drawn, drawn, bent, 0, 0), step("blur", bent, bent, one, 1 / w4, 0), step("soften", one, one, two, 0, 1 / h4), step("add", bent, two, last, 0, 0)] : []
const row = Math.ceil(W * 4 / 256) * 256, back = dev.createBuffer({size: row * H, usage: U.COPY_DST | U.MAP_READ}), out = new Uint8Array(W * H * 4)
const file = Deno.openSync(OUT, {write: true, create: true})
const [gr, gg, gb] = rgba(s.ground)

async function frame(t: number) {
  s.dots.forEach((d: any, i: number) => data[(dots + i) * 16] = d.x + 6 * Math.sin(t * 2 + i))
  dev.queue.writeBuffer(vb, 0, data), dev.queue.writeBuffer(ub, 0, new Float32Array([s.w, s.h, K, t]))
  const e = dev.createCommandEncoder()
  const r = e.beginRenderPass({colorAttachments: [{view: drawn.createView(), loadOp: "clear", storeOp: "store", clearValue: [gr, gg, gb, 1]}],
    depthStencilAttachment: {view: mask.createView(), stencilLoadOp: "clear", stencilStoreOp: "discard", stencilClearValue: 0}})
  r.setBindGroup(0, group), r.setPipeline(shape), r.setVertexBuffer(0, vb), r.draw(4, after)
  r.setVertexBuffer(0, fb), r.setPipeline(count2), r.draw(1500), r.setPipeline(cover), r.draw(3, 1, 1500)
  r.setPipeline(shape), r.setVertexBuffer(0, vb), r.draw(4, count() - after, 0, after), r.end()
  chain.forEach(c => c(e, t))
  e.copyTextureToBuffer({texture: FX ? last : drawn}, {buffer: back, bytesPerRow: row}, [W, H])
  dev.queue.submit([e.finish()])
  await back.mapAsync(1)
  const got = new Uint8Array(back.getMappedRange())
  for (let y = 0; y < H; y++) out.set(got.subarray(y * row, y * row + W * 4), y * W * 4)
  back.unmap()
  file.seekSync(0, 0), file.writeSync(out)
}
const ms: number[] = []
let used = process.cpuUsage()
for (let i = N ? -20 : 0; i < (N || 1); i++) {
  if (i == 0) used = process.cpuUsage()
  const a = performance.now()
  await frame((i + 20) / 60)
  if (i >= 0) ms.push(performance.now() - a)
}
used = process.cpuUsage(used)
ms.sort((a, b) => a - b)
console.log(JSON.stringify({ms: +ms[ms.length >> 1].toFixed(2), p95: +ms[ms.length * .95 | 0].toFixed(2), cpu: +((used.user + used.system) / 1e3 / (N || 1)).toFixed(2)}))
Deno.exit()
