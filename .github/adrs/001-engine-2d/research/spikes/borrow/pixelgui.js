// PixelGUI in plain node: the panel of waves and gauges ("waves"), the same standing still ("rest"), one of its shaders over the whole pane
// ("stripes") and over a small box ("small"). node pixelgui.js MODULES WHAT, where MODULES is its node_modules without native-scroll-helper,
// which listens to every scroll of the Mac. Its own starter wants a patched Electron, so this takes the root under it.
const path = require("node:path")
const [, , modules, what] = process.argv
const from = require("node:module").createRequire(path.join(modules, "here.js"))
const { useState, useEffect, createElement: h } = from("react")
const { createRoot, Box, Text, Path, shader } = from(path.join(modules, "@zenbu-labs/pixel/dist/react/index.js"))

const W = 2352, H = 1518, colours = ["#a870ff", "#00b0ff", "#ff5e87"], view = [0, 0, W, H]
const all = { position: "absolute", inset: { top: 0, left: 0 }, width: "100%", height: "100%" }
const wave = (i, t) => {
  const k = [.0031, .0042, .0055][i], phase = i * 2 + [.8, -1.1, 1.5][i] * t * 2
  return "M" + Array.from({ length: 200 }, (_, j) => {
    const x = -20 + j * 2392 / 199, high = 90 + 70 * Math.sin(x * .002 + t * .7)
    return x.toFixed(1) + " " + (1080 + i * 88 + high * (.7 * Math.sin(x * k + phase) + .3 * Math.sin(x * k * 2.3 - phase * 1.7))).toFixed(1)
  }).join("L")
}
const arc = (i, part) => {
  const at = p => { const a = (.375 + .75 * p) * 2 * Math.PI; return (450 + i * 726 + 230 * Math.cos(a)).toFixed(1) + " " + (440 + 230 * Math.sin(a)).toFixed(1) }
  return `M${at(0)}A230 230 0 ${part > 2 / 3 ? 1 : 0} 1 ${at(part)}`
}
const line = (d, color, width, key) => h(Path, { key, d, viewBox: view, stroke: { width, color, cap: "round", join: "round" }, style: all })

function Panel() {
  const [t, set] = useState(1 / 3)
  useEffect(() => {
    if (what == "rest") return
    const begun = performance.now(), i = setInterval(() => set((performance.now() - begun) / 1000), 1000 / 55)
    return () => clearInterval(i)
  }, [])
  const parts = [0, 1, 2].map(i => .5 + .45 * Math.sin(t * 1.3 + i * 1.7)), tops = [0, 1, 2].map(i => wave(i, t))
  return h(Box, { style: { width: "100%", height: "100%", background: "#0d0718" } },
    // There is no glow. But a box can blur what lies under it, so the light is drawn first and a clear box is laid over it.
    ...tops.map((d, i) => line(d, colours[i], 14, "l" + i)), ...parts.map((p, i) => line(arc(i, p), colours[i], 40, "g" + i)),
    h(Box, { style: { ...all, backdropFilter: [{ blur: 16 }] } }),
    ...tops.map((d, i) => h(Path, { key: "f" + i, d: d + `L${W + 20} ${H + 20}L-20 ${H + 20}Z`, viewBox: view, fill: colours[i] + "38", style: { ...all, mask: { from: [0, .65], to: [0, 1], stops: [{ at: 0, alpha: 1 }, { at: 1, alpha: 0 }] } } })),
    ...tops.map((d, i) => line(d, colours[i], 5, "w" + i)),
    ...parts.flatMap((p, i) => [line(arc(i, 1), "#2a1650", 32, "t" + i), line(arc(i, p), colours[i], 32, "b" + i),
      h(Text, { key: "n" + i, style: { position: "absolute", inset: { left: `${(400 + i * 726) / W * 100}%`, top: "27%" }, color: "#f1eaff", fontSize: 48, fontWeight: 700 } }, Math.round(p * 100) + "%")]))
}
const stripes = shader(`pxs 1
blocks {
  let w = home + origin
  tint = if mod(w.x + w.y + t / 8, 48) < 24 { #a870ff } else { #00b0ff }
  solid = 1
}`)
function Shaded() {
  const size = what == "small" ? { width: 480, height: 300, cornerRadius: 24 } : { width: "100%", height: "100%" }
  return h(Box, { style: { width: "100%", height: "100%", padding: what == "small" ? 60 : 0, background: "#0d0718" } }, h(Box, { shader: { program: stripes, id: "s", fps: 55 }, style: { ...size, background: "#1d0f38" } }))
}
const root = createRoot({
  tty: require("node:child_process").execFileSync("tty", { stdio: ["inherit", "pipe", "ignore"], encoding: "utf8" }).trim(), sessionEnv: process.env, devtools: false,
  onKey(e) { if (e.kind != "release" && (e.key == "q" || e.key == "c" && e.mods.ctrl)) { root.stop(); process.exit(0) } },
  onEngineExit(e) { if (e) console.error(e); process.exit(1) },
})
if (process.env.SAY) require("node:fs").writeFileSync(process.env.SAY, JSON.stringify(root.info))
root.setRender?.({ maxFps: 60 })
root.render(h(what == "stripes" || what == "small" ? Shaded : Panel))
for (const s of ["SIGTERM", "SIGHUP"]) process.on(s, () => { root.stop(); process.exit(0) })
setTimeout(() => { root.stop(); process.exit(0) }, 120000)
