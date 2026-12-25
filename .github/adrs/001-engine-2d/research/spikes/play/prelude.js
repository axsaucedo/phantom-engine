// What a script finds: nodes that are plain objects, the stage, time, the hand, files, and the canvas of a browser. All of it ends as one scene in JSON.
"use strict";
(function (global) {
  const native = global.__native; delete global.__native;
  const call = (name, ...args) => { const r = JSON.parse(native(name, JSON.stringify(args))); if (r.error) throw new Error(r.error); return r.ok; };
  let count = 0, now = 0;
  const frames = new Set(), heard = {}, tweens = new Set(), timers = new Map();
  const hidden = (o, k, value) => Object.defineProperty(o, k, { value, writable: true, enumerable: false });
  const methods = {
    add(...kids) { for (const k of kids.flat()) { for (let a = this; a; a = a.parent) if (a === k) throw new Error("a node cannot be added to itself or to what is in it"); if (k.parent) k.parent.remove(k); hidden(k, "parent", this); (this.children ??= []).push(k); } return kids.length === 1 ? kids[0] : kids; },
    remove(...kids) { if (!kids.length) { this.parent?.remove(this); return this; } this.children = (this.children ?? []).filter(c => !kids.includes(c)); for (const k of kids) k.parent = null; return this; },
    on(event, f) { (this.handlers[event] ??= []).push(f); if (event !== "tick") this.interactive = true; return this; },
    set(props) { return Object.assign(this, props); },
    // Moves numbers there in time, and says when it is done.
    to(props, ms = 200, ease = "ease-out") {
      return new Promise(done => { for (const t of tweens) if (t.node === this) for (const k in props) delete t.to[k]; const from = {}; for (const k in props) from[k] = this[k] ?? (k === "scale" || k === "alpha" ? 1 : 0); tweens.add({ node: this, from, to: { ...props }, start: now, ms, ease, done }); });
    },
    toFront() { const p = this.parent; if (p) { p.children = p.children.filter(c => c !== this); p.children.push(this); } return this; },
  };
  const base = Object.assign({}, methods, { x: 0, y: 0, rotation: 0, scale: 1, alpha: 1, visible: true });
  const node = (type, props = {}, kids = []) => {
    if (props === null || typeof props !== "object" || Array.isArray(props)) throw new Error(type + "() takes an object, such as " + type + "({ x: 10, y: 20 })");
    // What is not set can be read all the same, and only what is set goes into the scene.
    const n = Object.assign(Object.create(base), { type, id: "n" + ++count });
    hidden(n, "handlers", {}); hidden(n, "parent", null);
    const { children, ...rest } = props;
    Object.assign(n, rest);
    for (const k of [...(children ?? []), ...kids].flat()) n.add(k);
    // A burst that is over is of no use to anybody.
    if (n.burst) setTimeout(() => n.remove(), Math.max(...[n.life ?? 2000].flat()));
    return n;
  };
  for (const t of ["group", "rect", "circle", "ellipse", "line", "polyline", "polygon", "path", "arc", "text", "image", "shader", "particles"]) global[t] = (p, k) => node(t, p, k);
  const stage = node("group", { id: "stage", width: 1600, height: 1000, background: "#0d0718" });
  global.stage = stage;
  global.pointer = { x: 0, y: 0, down: false };
  global.onFrame = f => { frames.add(f); return () => frames.delete(f); };
  global.on = (event, f) => { (heard[event] ??= []).push(f); };
  global.setTimeout = (f, ms = 0, ...a) => { timers.set(++count, { f: () => f(...a), at: now + ms / 1000 }); return count; };
  global.setInterval = (f, ms, ...a) => { timers.set(++count, { f: () => f(...a), at: now + ms / 1000, every: Math.max(ms, 1) / 1000 }); return count; };
  global.clearTimeout = global.clearInterval = id => { timers.delete(id); };
  global.requestAnimationFrame = f => { const once = t => { frames.delete(once); f(t * 1000); }; frames.add(once); return once; };
  global.cancelAnimationFrame = f => frames.delete(f);
  global.performance = { now: () => now * 1000 };
  global.console = { log: (...a) => call("log", a.map(x => typeof x === "string" ? x : JSON.stringify(x)).join(" ")) };
  console.error = console.warn = console.info = console.log;
  global.readText = f => call("read", f);
  global.writeText = (f, s) => call("write", f, String(s));
  global.exec = (...words) => call("exec", words.flat());
  global.load = f => { call("load", f); };
  global.textWidth = (s, fontSize = 24, fontWeight = 450) => call("width", String(s), fontSize, fontWeight);

  const eases = { linear: t => t, "ease-in": t => t ** 3, "ease-out": t => 1 - (1 - t) ** 3, "ease-in-out": t => t < .5 ? 4 * t ** 3 : 1 - (2 - 2 * t) ** 3 / 2,
    bounce: t => { const [x, low] = t < 1 / 2.75 ? [t, 0] : t < 2 / 2.75 ? [t - 1.5 / 2.75, .75] : t < 2.5 / 2.75 ? [t - 2.25 / 2.75, .9375] : [t - 2.625 / 2.75, .984375]; return 7.5625 * x * x + low; },
    elastic: t => t === 0 || t === 1 ? t : 2 ** (-10 * t) * Math.sin((t * 10 - .75) * 2.0944) + 1 };
  const find = (n, id) => { if (n.id === id) return n; for (const c of n.children ?? []) { const f = find(c, id); if (f) return f; } };
  global.find = id => find(stage, id);

  // The canvas of a browser. What is drawn becomes paths in a node, in the places of the stage.
  global.canvas = () => {
    const box = stage.add(node("group"));
    let m = [1, 0, 0, 1, 0, 0], d = "", at = null, dash = [], saved = [];
    const at2 = (x, y) => [m[0] * x + m[2] * y + m[4], m[1] * x + m[3] * y + m[5]], f = n => +n.toFixed(2), p = (x, y) => { const q = at2(x, y); return f(q[0]) + " " + f(q[1]); };
    const zoom = () => Math.sqrt(Math.abs(m[0] * m[3] - m[1] * m[2]));
    const mul = (a, b, c, e, g, h) => { m = [m[0] * a + m[2] * b, m[1] * a + m[3] * b, m[0] * c + m[2] * e, m[1] * c + m[3] * e, m[0] * g + m[2] * h + m[4], m[1] * g + m[3] * h + m[5]]; };
    const keep = ["fillStyle", "strokeStyle", "lineWidth", "globalAlpha", "globalCompositeOperation", "shadowBlur", "shadowColor", "font", "textAlign", "textBaseline", "lineCap", "lineJoin", "lineDashOffset"];
    // A gradient has places of the canvas, and a paint of the scene has parts of the box of its shape.
    const paint = (s, b) => { if (typeof s === "string") return s; const w = b[2] - b[0] || 1, h = b[3] - b[1] || 1, x = v => (v - b[0]) / w, y = v => (v - b[1]) / h, [q, r] = [at2(s.a[0], s.a[1]), at2(s.b[0], s.b[1])];
      return s.r === undefined ? { type: "linear", x1: x(q[0]), y1: y(q[1]), x2: x(r[0]), y2: y(r[1]), stops: s.stops } : { type: "radial", cx: x(r[0]), cy: y(r[1]), r: s.r * zoom() / Math.max(w, h), stops: s.stops }; };
    const extent = s => { const n = (s.match(/-?\d+(\.\d+)?/g) ?? [0, 0]).map(Number); let b = [1e9, 1e9, -1e9, -1e9]; for (let i = 0; i + 1 < n.length; i += 2) { b[0] = Math.min(b[0], n[i]); b[1] = Math.min(b[1], n[i + 1]); b[2] = Math.max(b[2], n[i]); b[3] = Math.max(b[3], n[i + 1]); } return b; };
    const put = (type, props) => { const n = { type, alpha: c.globalAlpha, ...props }; if (c.globalCompositeOperation !== "source-over") n.blend = c.globalCompositeOperation; if (c.shadowBlur > 0) n.glow = { size: c.shadowBlur, color: c.shadowColor }; (box.children ??= []).push(n); };
    const line = () => ({ strokeWidth: c.lineWidth * zoom(), lineCap: c.lineCap, ...(dash.length ? { dash: dash.map(v => v * zoom()), dashOffset: c.lineDashOffset * zoom() } : {}) });
    const text = (s, x, y, how) => { const size = +(/([\d.]+)px/.exec(c.font)?.[1] ?? 10), bold = /bold|[6-9]00/.test(c.font) ? 700 : 450, w = c.textAlign === "center" ? .5 : c.textAlign === "right" || c.textAlign === "end" ? 1 : 0;
      const up = { top: 0, hanging: 0, middle: .65, bottom: 1.25 }[c.textBaseline] ?? .98, q = at2(x, y);
      put("group", { x: q[0], y: q[1], rotation: Math.atan2(m[1], m[0]) * 180 / Math.PI, scale: zoom(), children: [{ type: "text", text: String(s), x: -w * textWidth(s, size, bold), y: -up * size, fontSize: size, fontWeight: bold, ...how }] }); };
    const c = { fillStyle: "#000", strokeStyle: "#000", lineWidth: 1, globalAlpha: 1, globalCompositeOperation: "source-over", shadowBlur: 0, shadowColor: "#000", font: "10px sans-serif", textAlign: "left", textBaseline: "alphabetic", lineCap: "butt", lineJoin: "miter", lineDashOffset: 0,
      canvas: { get width() { return stage.width; }, get height() { return stage.height; } },
      save() { saved.push([[...m], [...dash], keep.map(k => c[k])]); }, restore() { const s = saved.pop(); if (s) { [m, dash] = s; keep.forEach((k, i) => c[k] = s[2][i]); } },
      translate(x, y) { mul(1, 0, 0, 1, x, y); }, scale(x, y) { mul(x, 0, 0, y, 0, 0); }, rotate(a) { mul(Math.cos(a), Math.sin(a), -Math.sin(a), Math.cos(a), 0, 0); }, transform: mul, setTransform(...a) { m = [1, 0, 0, 1, 0, 0]; if (a.length === 6) mul(...a); }, resetTransform() { m = [1, 0, 0, 1, 0, 0]; },
      beginPath() { d = ""; at = null; }, closePath() { d += "Z"; }, moveTo(x, y) { d += "M" + p(x, y); at = [x, y]; }, lineTo(x, y) { d += (at ? "L" : "M") + p(x, y); at = [x, y]; },
      quadraticCurveTo(a, b, x, y) { d += "Q" + p(a, b) + " " + p(x, y); at = [x, y]; }, bezierCurveTo(a, b, e, g, x, y) { d += "C" + p(a, b) + " " + p(e, g) + " " + p(x, y); at = [x, y]; },
      arc(x, y, r, from, to, back = false) { c.ellipse(x, y, r, r, 0, from, to, back); },
      ellipse(x, y, rx, ry, turn, from, to, back = false) { let by = to - from; if (back) { if (by <= -2 * Math.PI) by = -2 * Math.PI; else by = -(((-by) % (2 * Math.PI) + 2 * Math.PI) % (2 * Math.PI)); } else if (by >= 2 * Math.PI) by = 2 * Math.PI; else by = (by % (2 * Math.PI) + 2 * Math.PI) % (2 * Math.PI);
        const n = Math.max(1, Math.ceil(Math.abs(by) / 1.5708)), s = by / n, t = Math.tan(s / 4) * 4 / 3, [co, si] = [Math.cos(turn), Math.sin(turn)], q = (u, v) => [x + co * rx * u - si * ry * v, y + si * rx * u + co * ry * v];
        for (let i = 0; i < n; i++) { const a = from + s * i, b = a + s, ca = Math.cos(a), sa = Math.sin(a), cb = Math.cos(b), sb = Math.sin(b); if (!i) c.lineTo(...q(ca, sa)); c.bezierCurveTo(...q(ca - t * sa, sa + t * ca), ...q(cb + t * sb, sb - t * cb), ...q(cb, sb)); } },
      rect(x, y, w, h) { c.moveTo(x, y); c.lineTo(x + w, y); c.lineTo(x + w, y + h); c.lineTo(x, y + h); c.closePath(); at = null; },
      roundRect(x, y, w, h, r = 0) { r = Math.min(Array.isArray(r) ? r[0] : r, w / 2, h / 2); c.moveTo(x + r, y); c.lineTo(x + w - r, y); c.quadraticCurveTo(x + w, y, x + w, y + r); c.lineTo(x + w, y + h - r); c.quadraticCurveTo(x + w, y + h, x + w - r, y + h); c.lineTo(x + r, y + h); c.quadraticCurveTo(x, y + h, x, y + h - r); c.lineTo(x, y + r); c.quadraticCurveTo(x, y, x + r, y); c.closePath(); },
      fill() { if (d) put("path", { d, fill: paint(c.fillStyle, extent(d)) }); }, stroke() { if (d) put("path", { d, stroke: paint(c.strokeStyle, extent(d)), ...line() }); },
      fillRect(x, y, w, h) { const old = d, a = at; d = ""; c.rect(x, y, w, h); c.fill(); d = old; at = a; }, strokeRect(x, y, w, h) { const old = d, a = at; d = ""; c.rect(x, y, w, h); c.stroke(); d = old; at = a; },
      clearRect() { box.children = []; }, setLineDash(v) { dash = [...v]; }, measureText(s) { const size = +(/([\d.]+)px/.exec(c.font)?.[1] ?? 10); return { width: textWidth(s, size, /bold|[6-9]00/.test(c.font) ? 700 : 450) }; },
      fillText(s, x, y) { const size = 20, w = textWidth(s, size); text(s, x, y, { fill: typeof c.fillStyle === "string" ? c.fillStyle : { type: "linear", x1: 0, y1: 0, x2: 1, y2: 0, stops: c.fillStyle.stops } }); }, strokeText(s, x, y) { text(s, x, y, { stroke: c.strokeStyle, strokeWidth: c.lineWidth }); },
      createLinearGradient(x0, y0, x1, y1) { return { a: [x0, y0], b: [x1, y1], stops: [], addColorStop(t, col) { this.stops.push([t, col]); } }; }, createRadialGradient(x0, y0, r0, x1, y1, r) { return { a: [x0, y0], b: [x1, y1], r, stops: [], addColorStop(t, col) { this.stops.push([t, col]); } }; },
    };
    return c;
  };

  const tell = (n, e) => { for (let at = n; at; at = at.parent) { for (const f of at.handlers[e.type] ?? []) f(e, at); if (e.stopped) return; } };
  global.__event = json => {
    const e = JSON.parse(json);
    if ("x" in e) { pointer.x = e.x; pointer.y = e.y; }
    if (e.type === "pointerdown") pointer.down = true;
    if (e.type === "pointerup") pointer.down = false;
    e.stop = () => { e.stopped = true; };
    const n = e.id ? find(stage, e.id) : null;
    if (n) { e.target = n; if (e.type === "drag") { n.x = e.nodeX; n.y = e.nodeY; } if (e.on) e.on = find(stage, e.on); tell(n, e); }
    if (!e.stopped) for (const f of heard[e.type] ?? []) f(e);
  };
  // True while something wants another frame.
  global.__frame = (t, dt) => {
    now = t;
    for (const w of [...tweens]) { const u = Math.min(1, (t - w.start) * 1000 / Math.max(w.ms, 1)), k = (eases[w.ease] ?? eases["ease-out"])(u); for (const p in w.to) w.node[p] = w.from[p] + (w.to[p] - w.from[p]) * k; if (u >= 1) { tweens.delete(w); w.done(w.node); } }
    for (const [id, x] of [...timers]) if (t >= x.at) { if (x.every) x.at = Math.max(x.at + x.every, t); else timers.delete(id); x.f(); }
    for (const f of [...frames]) f(t, dt);
  };
  global.__scene = () => JSON.stringify(stage);
  global.__busy = () => frames.size || tweens.size ? 0 : timers.size ? Math.max(0.001, Math.min(...[...timers.values()].map(x => x.at)) - now) : -1;
})(globalThis);
