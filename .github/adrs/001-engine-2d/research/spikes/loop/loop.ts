// loop.c in TypeScript. Deno has no memory map of its own, so the frame is written to the file, or mapped by C's mmap when --allow-ffi is given.
import process from "node:process"
const W = 2352, H = 1518, n = +Deno.args[0], file = Deno.openSync(Deno.args[1], {read: true, write: true, create: true}), map = Deno.args[2] == "map"
file.truncateSync(W * H * 4)
let p = new Uint8Array(W * H * 4)
if (map) {
  const c = Deno.dlopen("/usr/lib/libSystem.B.dylib", {mmap: {parameters: ["pointer", "usize", "i32", "i32", "i32", "i64"], result: "pointer"}, open: {parameters: ["buffer", "i32"], result: "i32"}})
  const fd = c.symbols.open(new TextEncoder().encode(Deno.args[1] + "\0"), 2)
  p = new Uint8Array(Deno.UnsafePointerView.getArrayBuffer(c.symbols.mmap(null, BigInt(W * H * 4), 3, 1, fd, 0n)!, W * H * 4))
}
const colours = [[0, 176, 255], [255, 94, 135], [168, 112, 255]]

function frame(i: number) {
  for (let y = 0, o = 0; y < H; y++) for (let x = 0; x < W; x++, o += 4) {
    let v = (x + y + 8 * i) / 900
    v = Math.abs(2 * (v - (v | 0)) - 1)
    p[o] = 13 + 77 * v, p[o + 1] = 7 + 33 * v, p[o + 2] = 24 + 136 * v, p[o + 3] = 255
  }
  for (let j = 0; j < 1000; j++) {
    const x = j * 37 % W + 40 * Math.sin(i / 20 + j), y = j * 91 % H + 40 * Math.cos(i / 25 + j), c = colours[j % 3]
    for (let v = Math.max(0, y - 7) | 0; v < Math.min(H, y + 8); v++) for (let u = Math.max(0, x - 7) | 0; u < Math.min(W, x + 8); u++) {
      const k = Math.min(1, Math.max(0, 6.5 - Math.sqrt((u - x) ** 2 + (v - y) ** 2))) * .8, o = (v * W + u) * 4
      for (let n = 0; n < 3; n++) p[o + n] += (c[n] - p[o + n]) * k
    }
  }
  if (!map) file.seekSync(0, 0), file.writeSync(p)
}
if (!n) frame(0), Deno.exit()
const ms: number[] = [], c = process.cpuUsage()
for (let i = 0; i < n; i++) { const t = performance.now(); frame(i); ms.push(performance.now() - t) }
const d = process.cpuUsage(c)
ms.sort((a, b) => a - b)
console.log(JSON.stringify({ms: +ms[n >> 1].toFixed(2), p95: +ms[n * .95 | 0].toFixed(2), cpu: +((d.user + d.system) / 1e3 / n).toFixed(2)}))
