// What a script finds: nodes that are plain objects, the stage, time, the hand, files, and the canvas of a browser. All of it ends as one scene in JSON.
"use strict";
(function (global) {
  const native = global.__native; delete global.__native;
  const call = (name, ...args) => { const r = JSON.parse(native(name, JSON.stringify(args))); if (r.error) throw new Error(r.error); return r.ok; };
  let count = 0, now = 0, clock = 0;
  const frames = new Set(), heard = {}, tweens = new Set(), timers = new Map();
  const hidden = (o, k, value) => Object.defineProperty(o, k, { value, writable: true, enumerable: false });
  const fail = s => { throw new Error(s); };
  // Named here too, so that a wrong one is told where it is written.
  const EASES = ["linear", "ease-in", "ease-out", "ease-in-out", "bounce", "elastic"];
  const methods = {
    add(...kids) { for (const k of kids.flat()) { for (let a = this; a; a = a.parent) if (a === k) throw new Error("a node cannot be added to itself or to what is in it"); if (k === null || typeof k !== "object" || typeof k.type !== "string") fail("add() takes nodes, and this is " + (JSON.stringify(k) ?? String(k)) + ". A node comes from a function such as rect({ width: 10, height: 10 })"); if (k.parent) k.parent.remove(k); hidden(k, "parent", this); if (!Object.hasOwn(this, "children")) this.children = []; this.children.push(k); } return kids.length === 1 ? kids[0] : kids; },
    remove(...kids) { if (!kids.length) { this.parent?.remove(this); return this; } this.children = (this.children ?? []).filter(c => !kids.includes(c)); for (const k of kids) k.parent = null; return this; },
    on(event, f) { if (typeof f !== "function") fail('on("' + event + '", f) needs a function'); if (!["click", "pointerdown", "pointerup", "pointermove", "wheel", "drag", "drop", "link"].includes(event)) fail('a node has no event "' + event + '". It has: click pointerdown pointerup wheel drag drop link. Keys come to on("key", f)'); (this.handlers[event] ??= []).push(f); if (event !== "link") this.interactive = true; return this; },
    set(props) { return Object.assign(this, props); },
    // Moves numbers there in time, and says when it is done.
    to(props, ms = 200, ease = "ease-out") {
      if (!EASES.includes(ease)) fail('there is no ease "' + ease + '". There are: ' + EASES.join(" "));
      const goes = v => Number.isFinite(v) || Array.isArray(v) && v.length === 2 && v.every(Number.isFinite);
      for (const k in props) if (!goes(props[k])) fail("to() moves numbers, and " + k + " is " + (JSON.stringify(props[k]) ?? String(props[k])));
      for (const k in props) if (this[k] !== undefined && !goes(this[k])) fail("to() moves numbers, and the " + k + " of this node is " + JSON.stringify(this[k]));
      return new Promise(done => { for (const t of tweens) if (t.node === this) for (const k in props) delete t.to[k]; const from = {}; for (const k in props) from[k] = this[k] ?? (k === "scale" || k === "alpha" ? 1 : 0);
        // One number and a pair: the number stands for both.
        const to = { ...props }; for (const k in to) if (Array.isArray(to[k]) !== Array.isArray(from[k])) { from[k] = [from[k]].flat(); to[k] = [to[k]].flat(); for (const v of [from, to]) if (v[k].length === 1) v[k].push(v[k][0]); }
        tweens.add({ node: this, from, to, start: now, ms, ease, done }); });
    },
    toFront() { const p = this.parent; if (p) { p.children = p.children.filter(c => c !== this); p.children.push(this); } return this; },
  };
  // Not listed when the fields of a node are gone through.
  const base = {}; for (const [k, v] of Object.entries({ ...methods, x: 0, y: 0, rotation: 0, scale: 1, alpha: 1, visible: true, children: Object.freeze([]) })) hidden(base, k, v);
  const node = (type, props = {}, kids = []) => {
    if (props === null || typeof props !== "object" || Array.isArray(props)) throw new Error(type + "() takes an object, such as " + type + "({ x: 10, y: 20 })");
    // What is not set can be read all the same, and only what is set goes into the scene.
    const n = Object.assign(Object.create(base), { type, id: "n" + ++count });
    hidden(n, "handlers", {}); hidden(n, "parent", null); hidden(n, "made", new Error());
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
  // Held here too, since a script may have something of its own by this name.
  const pointer = global.pointer = { x: 0, y: 0, down: false }, screen = global.screen = {};
  global.onFrame = f => { if (typeof f !== "function") fail("onFrame needs a function"); frames.add(f); return () => frames.delete(f); };
  global.on = (event, f) => { if (typeof f !== "function") fail('on("' + event + '", f) needs a function'); if (!["click", "pointerdown", "pointerup", "pointermove", "wheel", "drag", "drop", "link", "key", "paste", "resize"].includes(event)) fail('there is no event "' + event + '". There are: click pointerdown pointerup pointermove wheel drag drop link key paste resize'); (heard[event] ??= []).push(f); };
  const timer = (f, ms, a, every) => { if (typeof f !== "function") fail("a timer needs a function"); timers.set(++count, { f: () => f(...a), at: clock + (+ms || 0) / 1000, every }); return count; };
  global.setTimeout = (f, ms = 0, ...a) => timer(f, ms, a);
  global.setInterval = (f, ms, ...a) => timer(f, ms, a, Math.max(+ms || 0, 1) / 1000);
  global.clearTimeout = global.clearInterval = id => { timers.delete(id); };
  global.requestAnimationFrame = f => { const once = t => { frames.delete(once); f(t * 1000); }; frames.add(once); return once; };
  global.cancelAnimationFrame = f => frames.delete(f);
  global.performance = { now: () => now * 1000 };
  global.console = { log: (...a) => call("log", a.map(x => typeof x === "string" ? x : JSON.stringify(x)).join(" ")) };
  console.error = console.warn = console.info = console.log;
  global.readText = f => call("read", f);
  global.writeText = (f, s) => call("write", f, String(s));
  const runs = new Map(), files = new Map(), folders = new Map();
  global.run = (...words) => { const how = words[0] !== null && typeof words[0] === "object" && !Array.isArray(words[0]) ? words.shift() : {}, id = ++count; call("run", id, words.flat().map(String), how.limit ?? 60000); return new Promise((done, failed) => runs.set(id, { done, failed, at: new Error() })); };
  global.onFile = (name, f) => { if (typeof f !== "function") fail("onFile needs the name of a file and a function"); if (!files.has(name)) files.set(name, []); files.get(name).push(f); const text = call("watch", name); if (text !== null) f(text); };
  global.onFolder = (name, f) => { if (typeof f !== "function") fail("onFolder needs the name of a folder and a function"); if (!folders.has(name)) folders.set(name, []); folders.get(name).push(f); const names = call("folder", name); if (names !== null) f(names); };
  // The pane has another size: pixels and cells.
  // The stage is as large as the pane, and goes on being so until the script gives it a size of its own.
  global.__screen = (width, height, cols, rows) => { const follows = stage.width === screen.width && stage.height === screen.height; Object.assign(screen, { width, height, cols, rows }); if (follows) { stage.width = width; stage.height = height; } for (const f of heard.resize ?? []) f({ type: "resize", ...screen }); };
  global.env = name => call("env", String(name));
  // What a command that was started has said, and a file that is another one now.
  global.__ran = json => { const [id, ok, said] = JSON.parse(json), r = runs.get(id); runs.delete(id); if (!r) return; if (ok) r.done(said); else { r.at.message = said; r.failed(r.at); } };
  global.__file = json => { const [name, text] = JSON.parse(json); for (const f of files.get(name) ?? []) f(text); };
  global.__folder = json => { const [name, names] = JSON.parse(json); for (const f of folders.get(name) ?? []) f([...names]); };
  global.load = f => { call("load", f); };
  // A text of several styles is a list, and all else is what it reads as.
  const words = s => Array.isArray(s) ? s : String(s);
  global.textHeight = (s, fontSize, width, fontWeight = 450, family = "") => call("tall", words(s), fontSize, width, fontWeight, family);
  global.copy = s => { call("copy", String(s)); };
  // Words from outside may be shown as a link, so nothing but an address of the web or of mail is ever opened.
  const ADDRESS = /^(https?:\/\/|mailto:)\S+$/i;
  const openLink = global.openLink = to => { if (!ADDRESS.test(to)) fail("openLink opens https://, http:// and mailto:, and this is " + JSON.stringify(to)); call("open", to); };
  global.imageSize = file => { const [width, height] = call("size", String(file)); return { width, height }; };
  global.quit = (code = 0) => { call("quit", code); };
  const textWidth = global.textWidth = (s, fontSize = 24, fontWeight = 450, family = "") => call("width", words(s), fontSize, fontWeight, family);
  // Each letter as it is seen: which part of the text it is, its place and width, and whether it is read to the left.
  global.textLetters = (s, fontSize = 24, fontWeight = 450, family = "") => call("letters", String(s), fontSize, fontWeight, family).map(([from, to, x, width, back]) => ({ from, to, x, width, back }));

  // Where a text breaks that is wrapped: each line as a part of it, without the sign that ends it, and its width.
  global.textLines = (s, fontSize, width, fontWeight = 450, family = "") => call("lines", words(s), fontSize, width, fontWeight, family).map(([from, to, width]) => ({ from, to, width }));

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
    const put = (type, props) => { const n = { type, alpha: c.globalAlpha, ...props }; if (c.globalCompositeOperation !== "source-over") n.blend = c.globalCompositeOperation; if (c.shadowBlur > 0) n.glow = { size: c.shadowBlur, color: c.shadowColor }; if (!Object.hasOwn(box, "children")) box.children = []; box.children.push(n); };
    const line = () => ({ strokeWidth: c.lineWidth * zoom(), lineCap: c.lineCap, lineJoin: c.lineJoin, ...(dash.length ? { dash: dash.map(v => v * zoom()), dashOffset: c.lineDashOffset * zoom() } : {}) });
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
      fillText(s, x, y) { text(s, x, y, { fill: typeof c.fillStyle === "string" ? c.fillStyle : { type: "linear", x1: 0, y1: 0, x2: 1, y2: 0, stops: c.fillStyle.stops } }); }, strokeText(s, x, y) { text(s, x, y, { stroke: c.strokeStyle, strokeWidth: c.lineWidth }); },
      createLinearGradient(x0, y0, x1, y1) { return { a: [x0, y0], b: [x1, y1], stops: [], addColorStop(t, col) { this.stops.push([t, col]); } }; }, createRadialGradient(x0, y0, r0, x1, y1, r) { return { a: [x0, y0], b: [x1, y1], r, stops: [], addColorStop(t, col) { this.stops.push([t, col]); } }; },
    };
    return c;
  };

  // The time of what comes next. At rest the last frame is long ago, and a glide that begins with a key begins at the key.
  global.__at = t => { now = t; };
  const tell = (n, e) => { for (let at = n; at; at = at.parent) { for (const f of at.handlers[e.type] ?? []) f(e, at); if (e.stopped) return; } };
  // What was pressed, with all that it lies in, by the ids of that moment. A click or a drag tells the id of its press, which another node may have by then.
  let press = new Map();
  // Up by the children too, since who was swept out by children = [] still names its parent.
  const inScene = n => { for (; n?.parent; n = n.parent) if (!n.parent.children?.includes(n)) return false; return n === stage; };
  global.__event = json => {
    const e = JSON.parse(json);
    // Who does not ask for paste gets it as keys, as from a terminal that knows nothing of it.
    if (e.type === "paste" && !heard.paste) { for (const c of e.text) global.__event(JSON.stringify({ type: "key", key: { "\n": "Enter", "\t": "Tab", " ": "Space" }[c] ?? c, shift: /\p{Lu}/u.test(c) })); return; }
    if ("x" in e) { pointer.x = e.x; pointer.y = e.y; }
    if (e.type === "pointerdown") pointer.down = true;
    if (e.type === "pointerup") pointer.down = false;
    e.stop = () => { e.stopped = true; };
    let n = e.id ? find(stage, e.id) : null;
    if (e.type === "pointerdown") { press = new Map(); for (let at = n; at; at = at.parent) press.set(at.id, at); }
    if (["click", "link", "drag", "drop"].includes(e.type)) {
      // A script may also make its nodes anew with the same ids, and then the new one is meant.
      const was = press.get(e.id);
      // What is gone and has no heir has it too, such as what lay round a menu, or the click would fall through to the application.
      if (inScene(was) || !n) n = was;
      // The engine has moved whoever has the id now, so all is told again to put that back.
      if (n && n.id !== e.id && (e.type === "drag" || e.type === "drop")) { told = []; return; }
    }
    if (n) { e.target = n; if (e.type === "drag") { n.x = e.nodeX; n.y = e.nodeY; if (n.animate) { const { x, y, ...rest } = n.animate; n.animate = rest; } } if (e.on) e.on = find(stage, e.on); tell(n, e); }
    if (!e.stopped) for (const f of heard[e.type] ?? []) f(e);
    // A link that nobody listens to opens by itself, if it is an address.
    if (e.type === "link" && !heard.link) { for (let at = n; at; at = at.parent) if (at.handlers.link) return; if (ADDRESS.test(e.link)) openLink(e.link); else call("log", "nobody listens to the link " + e.link + ': on("link", e => e.link)'); }
  };
  // One moment. At rest only timers go on, which have a clock of their own.
  global.__frame = (t, dt, real, rest) => {
    now = t; clock = real;
    for (const [id, x] of [...timers]) if (clock >= x.at) { if (x.every) x.at = Math.max(x.at + x.every, clock); else timers.delete(id); x.f(); }
    if (rest) return;
    for (const w of [...tweens]) { const u = Math.min(1, (t - w.start) * 1000 / Math.max(w.ms, 1)), k = eases[w.ease](u); for (const p in w.to) { const a = w.from[p], b = w.to[p]; w.node[p] = Array.isArray(b) ? b.map((v, i) => a[i] + (v - a[i]) * k) : a + (b - a) * k; } if (u >= 1) { tweens.delete(w); w.done(w.node); } }
    for (const f of [...frames]) f(t, dt);
  };
  // What each node was when it was last told, in the order of the tree. Only what changed is told, or all if nodes came, went or moved elsewhere.
  let told = [];
  // What only moved is handed over as three numbers, its place in the tree, which field and the value, since writing and reading a node costs far more.
  // The first time a field is set, a value without measure and a node that glides or moves by itself go as text, where every mistake is told.
  const MOVES = { __proto__: null, x: 0, y: 1, rotation: 2 };
  let moved = global.__moved = new Float64Array(3000), many = 0;
  const moves = (n, k, was, v) => k in MOVES && typeof was === "number" && Math.abs(v) <= 1e5 && typeof v === "number" && n.animate === undefined && n.transition === undefined;
  const move = (i, k, v) => {
    if (many + 3 > moved.length) { const more = new Float64Array(moved.length * 2); more.set(moved); moved = global.__moved = more; }
    moved[many++] = i; moved[many++] = MOVES[k]; moved[many++] = v;
  };
  global.__again = () => { told = []; };
  global.__scene = () => {
    let at = 0, all = false; many = 0;
    const changed = [];
    const look = n => {
      const i = at++;
      let s = told[i];
      if (s === undefined || s.n !== n) { all = true; s = told[i] = { n, f: [], kids: 0 }; }
      const f = s.f;
      let j = 0, same = true;
      for (const k in n) {
        if (k === "children") continue;
        let v = n[k];
        if (typeof v === "object" && v !== null) v = JSON.stringify(v);
        if (f[j] !== k || f[j + 1] !== v) { if (f[j] === k && moves(n, k, f[j + 1], v)) move(i, k, v); else same = false; f[j] = k; f[j + 1] = v; }
        j += 2;
      }
      if (f.length > j) { f.length = j; same = false; }
      if (!same) changed.push(i);
      const kids = n.children, count = kids?.length ?? 0;
      if (s.kids !== count) { all = true; s.kids = count; }
      for (let k = 0; k < count; k++) if (kids[k] !== null && typeof kids[k] === "object") look(kids[k]); else fail("the children of " + n.type + ' "' + n.id + '" have something that is no node: ' + (JSON.stringify(kids[k]) ?? String(kids[k])));
    };
    look(stage);
    told.length = at;
    if (all) return '{"all":' + JSON.stringify(stage) + "}";
    if (!changed.length) return many ? '{"moved":' + many + "}" : "";
    return JSON.stringify({ moved: many, set: changed.map(i => { const { children, ...own } = told[i].n; return [i, own]; }) });
  };
  // A question of a test, in the words of the script. What JSON has no word for is named.
  global.__ask = code => {
    // What each thing lies in, as it is told and as it was, so that one that holds itself has an end.
    const up = [], v = (0, eval)(code);
    const s = JSON.stringify(v, function (k, x) {
      if (typeof x === "function") return "(function " + x.name + ")";
      if (typeof x === "number" && !Number.isFinite(x) || typeof x === "bigint" || typeof x === "symbol") return String(x);
      if (typeof x !== "object" || x === null) return x;
      if (x instanceof Promise) return "(a promise)";
      while (up.length && up.at(-1)[0] !== this) up.pop();
      if (up.some(u => u[1] === x)) return "(again)";
      const told = x instanceof Map || x instanceof Set ? [...x] : x;
      up.push([told, x]);
      return told;
    }) ?? "undefined";
    return s.length > 5000 ? s.slice(0, 5000) + " ... and " + (s.length - 5000) + " more" : s;
  };
  // Where a node was made, for a mistake that is only seen later.
  global.__where = id => find(stage, id)?.made?.stack ?? "";
  // What moves: numbers on their way, something in each frame, and in how many seconds the next timer is due, or -1.
  global.__busy = () => (tweens.size ? "1 " : "0 ") + (frames.size ? "1 " : "0 ") + (timers.size ? Math.max(0, Math.min(...[...timers.values()].map(x => x.at)) - clock) : -1);
})(globalThis);
