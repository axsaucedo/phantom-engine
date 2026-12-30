// Components for user interfaces: button, field, list, menu, bar, panel, row, column, dialog. load("ui.js") gives one name, ui, and the engine knows nothing of it. How to use it: ui.md beside this file.
const ui = (() => {
  // By way of globalThis, since an application may have a path or a text of its own.
  const { stage, screen, pointer, performance, on, group, rect, path, polyline, text, textWidth, textHeight, textLetters } = globalThis;
  // All that a look is made of. style: { ... } of a component takes the same names, for it alone.
  const theme = { ink: "#f1eaff", dim: "#a995d0", main: "#a870ff", hot: "#ff5e87", fill: "#1b1030", line: "#46307a", ground: "#0d0718", glass: ["#24143f", "#130a22"], tone: null, rim: null, size: 24, radius: 10, gap: 16, zoom: 1 };
  const MS = 200, layers = [], shortcuts = {}, goals = new WeakMap(), over = group({ id: "ui-over" });
  let root = null, focused = null, hovered = null, pressed = null, taken = false, closing = false;
  const sum = a => a.reduce((s, v) => s + v, 0), clamp = (v, a, b) => Math.max(a, Math.min(b, v));
  const clean = s => String(s ?? "").replace(/[\x00-\x1f\x7f]+/g, " ");
  // Fields that the scene must not have.
  const own = (n, o) => { for (const [k, d] of Object.entries(Object.getOwnPropertyDescriptors(o))) Object.defineProperty(n, k, { ...d, enumerable: false, configurable: true }); return n; };
  // Goes there in 200 ms, or at once, and does nothing if it is on its way there already.
  const glide = (n, to, now) => { const g = goals.get(n) ?? {}; if (!now && Object.keys(to).every(k => g[k] === to[k])) return; goals.set(n, { ...g, ...to }); if (now) Object.assign(n, to); n.to(to, now ? 0 : MS); };
  // The rim of what matters runs through three neon colours, of which main is the last. A main near one of ours takes its place, and one far from all three
  // gets a light and a deep form of itself beside it, so that nothing clashes. rim: [three colours] says it by hand.
  const rgb = c => [1, 3, 5].map(i => parseInt(c.slice(i, i + 2), 16)), mix = (a, b, k) => "#" + rgb(a).map((v, i) => Math.round(v + (rgb(b)[i] - v) * k).toString(16).padStart(2, "0")).join("");
  const rim = t => {
    const NEON = ["#00b0ff", "#ff5e87", "#a870ff"], far = c => Math.hypot(...rgb(c).map((v, i) => v - rgb(t.main)[i])), near = NEON.reduce((a, b) => far(b) < far(a) ? b : a);
    const [a, b, c] = t.rim ?? (far(near) < 110 ? [...NEON.filter(c => c !== near), t.main] : [mix(t.main, "#ffffff", 0.5), mix(t.main, t.ground, 0.4), t.main]);
    return { type: "linear", x2: 1, y2: 1, stops: [[0, a], [0.35, b], [0.7, c], [1, a]] };
  };
  const words = (n, more) => n.add(text({ text: "", ...more }));
  // A line of text in the middle of a height.
  const mid = (h, size) => (h - size * 1.3) / 2;

  // Where a node stands on the stage, and a place of the stage as seen from it.
  const where = n => { let x = 0, y = 0, scale = 1; for (let a = n; a; a = a.parent) { const k = [a.scale].flat()[0]; x = a.x + x * k; y = a.y + y * k; scale *= k; } return { x, y, scale }; };
  const inside = (n, e) => { const w = where(n); return { x: (e.x - w.x) / w.scale, y: (e.y - w.y) / w.scale }; };
  const within = (n, p) => p.x >= 0 && p.y >= 0 && p.x < n.w && p.y < n.h;
  // What can have the hand or the keys now, in the order of the tree: all, or only what is in the dialog or menu on top.
  const comps = (n = layers.at(-1)?.node ?? stage, out = []) => { if (n.visible !== false) { if (n.uses && !n.off) out.push(n); for (const c of n.children) if (c !== over) comps(c, out); } return out; };

  // In what state a component is, or is shown with show: "hover", "pressed", "focus" or "rest", which stands still and hears nothing.
  const shows = (n, state) => n.still === state || n === { hover: hovered, pressed, focus: focused }[state];

  // A component is a group that knows how large it wants to be, how to fill the place that it gets, and what the hand and the keys do to it.
  function make(how, opts = {}) {
    let off = !!opts.off;
    const n = own(group(opts.id ? { id: opts.id } : {}), { w: 0, h: 0, still: opts.show, gives: false, inRow: false, fills: [0, 0], look: () => ({ ...theme, ...opts.style }), place(w, h) { n.w = w; n.h = h; n.draw(true); },
      get off() { return off; }, set off(v) { if (off === !!v) return; off = !!v; if (off && focused === n) focus(null); n.draw(); } });
    own(n, how);
    if (n.still) own(n, { uses: false, wheel: null });
    const can = n.fills;
    // What can be larger is, unless it was given a size.
    own(n, { get fills() { const f = how.fits?.() ?? can; return [opts.width ? 0 : opts.grow ?? f[0], opts.height ? 0 : f[1] && (opts.grow ?? f[1])]; } });
    if (opts.width) own(n, { wide: () => opts.width });
    if (opts.height) own(n, { tall: () => opts.height });
    if (n.uses) {
      n.on("pointerdown", e => { e.stop(); taken = true; if (n.off) return; pressed = n; focus(n.grabs ? n : null); n.press?.(inside(n, e)); n.draw(); });
      n.on("click", e => e.stop());
    }
    if (n.wheel) n.on("wheel", e => { e.stop(); n.wheel(e.deltaY); });
    return n;
  }
  const done = n => { n.place(n.wide(), n.tall(n.wide())); return n; };

  // The ground of what can be used, with its light: under the pointer, pressed, focused.
  function skin(n) {
    const face = n.add(rect({ strokeWidth: 2 })), light = n.add(rect({ alpha: 0 })), ring = n.add(rect({ alpha: 0, strokeWidth: 2.5 }));
    return (t, { y = 0, h = n.h, fill = t.fill, line = t.line, lit = t.main, hover = 0.16 } = {}) => {
      const box = { y, width: n.w, height: h, radius: t.radius };
      Object.assign(face, box, { fill, stroke: line }); Object.assign(light, box, { fill: lit }); Object.assign(ring, box, { stroke: rim(t), glow: { size: 18, color: t.main, strength: 0.55 } });
      glide(light, { alpha: n.off ? 0 : shows(n, "pressed") ? hover * 2.2 : shows(n, "hover") ? hover : 0 }); glide(ring, { alpha: shows(n, "focus") ? 1 : 0 }); glide(n, { alpha: n.off ? 0.42 : 1 });
    };
  }

  // Keys. One has them: the component with the focus. What it does not want goes to the dialog or menu on top, and only without one to the shortcuts.
  function focus(n) { if (n === focused) return; const was = focused; focused = n; if (was) { was.draw(); was.left?.(); } if (focused === n) n?.draw(); }
  const named = e => e.key.length === 1 && e.key < " " ? "Ctrl+" + String.fromCharCode(e.key.charCodeAt(0) + 64) : e.key;
  function short(k, e) {
    const f = (e.shift && k.length > 1 && shortcuts["Shift+" + k]) || shortcuts[k];
    if (f) f(e); else comps(stage).some(c => c.short?.(k));
  }
  // The one list in the rows and columns round a field, up to its panel.
  const listBy = f => { for (let a = f.parent; a?.kids; a = a.parent) { const l = comps(a).filter(c => c.wheel); if (l.length || a.panel) return l.length === 1 ? l[0] : null; } };
  on("key", e => {
    const k = named(e), top = layers.at(-1), all = comps();
    if (focused && !all.includes(focused)) focus(null);
    if (focused?.key(k, e)) return;
    const beside = focused?.paste && /^(Arrow|Page)(Up|Down)$/.test(k) && listBy(focused);
    if (beside) return void beside.key(k);
    if (k === "Escape" && (top || focused)) return top ? top.close() : focus(null);
    if (k === "Tab") {
      const can = all.filter(c => c.key), i = can.indexOf(focused);
      if (can.length) { focus(can[i < 0 ? e.shift ? can.length - 1 : 0 : (i + (e.shift ? can.length - 1 : 1)) % can.length]); focused.all?.(); }
    } else if (top) top.key?.(k); else short(k, e);
  });
  on("paste", e => { if (focused?.paste) focused.paste(e.text); else if (!layers.length) shortcuts.paste?.(e); });

  // The hand.
  const hover = e => { const n = comps().findLast(c => within(c, inside(c, e))) ?? null; if (n !== hovered) { const was = hovered; hovered = n; if (was) { was.move?.(null); was.draw(); } n?.draw(); } n?.move?.(inside(n, e)); };
  // A press beside all components takes the focus from them, so that the keys are free for what was pressed.
  const beside = () => { if (!taken && !layers.length) focus(null); };
  on("pointerdown", beside);
  on("pointermove", e => { if (pointer.down) beside(); else pressed = null; if (pressed) pressed.drag?.(inside(pressed, e)); if (!pressed || pressed.drag === undefined) { layers.at(-1)?.roam?.(e); hover(e); } });
  on("pointerup", e => {
    beside(); taken = false;
    const p = pressed, m = layers.at(-1)?.drop; pressed = null;
    // A menu that has just opened under the pointer does not take the end of that press for a choice.
    if (m && m !== p) { const { from } = layers.at(-1); if (Math.hypot(e.x - from.x, e.y - from.y) > 6) m.drop(inside(m, e)); } else if (p && within(p, inside(p, e))) p.drop?.(inside(p, e));
    p?.draw();
  });

  // What fades lends its ids to what opens meanwhile, since an id may be there only once. A part that is used again has its own back at once.
  const lent = new WeakMap(), each = (n, f) => { f(n); n.children.forEach(c => each(c, f)); }, back = (n, l = lent.get(n)) => { if (n.id === l?.now) n.id = l.was; };
  let lends = 0;

  // What lies over the rest: it has the hand and the keys until it is closed, and then gives them back.
  function open(layer, dark) {
    const veil = rect({ width: stage.width, height: stage.height, fill: dark ? theme.ground + "b8" : "#ffffff00" }), body = layer.body; Object.assign(layer, { was: focused, from: { x: pointer.x, y: pointer.y } });
    veil.on("pointerdown", e => { e.stop(); taken = true; if (!dark) layer.close(); }); veil.on("click", e => e.stop()); veil.on("wheel", e => e.stop());
    layer.node = group({ alpha: 0 }, [veil, body]);
    layer.resize = () => { Object.assign(veil, { width: stage.width, height: stage.height }); layer.sit(); };
    layer.close = now => {
      if (!layers.includes(layer)) return;
      const i = layers.indexOf(layer), above = layers[i + 1]; layers.splice(i, 1);
      // An application that hears the same key or press must not take it for its own.
      closing = true; Promise.resolve().then(() => { closing = false; });
      // It hears nothing any more while it fades.
      const heard = [], mine = [], deaf = n => { if (n.interactive) heard.push(n); n.interactive = false; n.children.forEach(deaf); }; deaf(layer.node);
      const gone = () => { layer.node.remove(); for (const n of heard) n.interactive = true; for (const [n, l] of mine) back(n, l); };
      if (now) gone(); else layer.node.to({ alpha: 0 }, MS).then(gone);
      if (above) above.was = layer.was; else focus(layer.was);
      hover(pointer); layer.closed?.();
      if (!now) each(layer.node, n => { const l = { was: n.id, now: "ui-gone-" + ++lends }; lent.set(n, l); mine.push([n, l]); n.id = l.now; });
    };
    each(body, n => back(n)); focus(null); layers.push(layer); stage.add(over); over.add(layer.node); layer.sit();
    const y = body.y; body.y = y - 10; body.to({ y }, MS); layer.node.to({ alpha: 1 }, MS);
    hover(pointer);
    return layer;
  }

  // Rows and columns. Each part gets the room that it wants, and those that can be larger share what is left.
  // What gives way does so first.
  function share(want, grows, room, gives = []) {
    const soft = sum(want.filter((_, i) => gives[i])), less = clamp((sum(want) - room) / (soft || 1), 0, 1);
    want = want.map((v, i) => gives[i] ? v * (1 - less) : v);
    const free = room - sum(want), parts = sum(free < 0 ? grows.map((g, i) => g && want[i]) : grows);
    return want.map((v, i) => Math.max(0, v + (parts ? free * (free < 0 ? grows[i] && v : grows[i]) / parts : 0)));
  }
  function box(across, kids, opts = {}) {
    const face = opts.panel && rect({ strokeWidth: 1.5 }), edge = opts.panel && rect({ strokeWidth: opts.over ? 2 : 1.5 }), t = () => n.look(), head = opts.title && text({ text: opts.title, fontWeight: 700 });
    const pad = () => opts.pad ?? (opts.panel ? t().gap * 1.25 : 0), gap = () => opts.gap ?? t().gap, top = () => pad() + (head ? t().size * 1.3 + gap() * 0.75 : 0);
    const seen = () => n.kids.filter(k => k.visible !== false), gaps = k => gap() * Math.max(0, k.length - 1), wants = k => k.map(c => c.fills[0]);
    const widths = (k, w) => across ? share(k.map(c => c.wide()), wants(k), w - gaps(k), k.map(c => c.gives)) : k.map(c => c.fills[0] ? w : Math.min(w, c.wide()));
    const take = kids => { n.kids = kids.flat(); for (const k of n.kids) { k.inRow = across; n.add(k); } };
    const n = make({
      kids: [], panel: !!opts.panel, tallInRow: opts.panel && !opts.height, fits: () => [0, 1].map(i => +seen().some(c => c.fills[i])),
      wide() { const k = seen(), w = k.map(c => c.wide()); return Math.max((across ? sum(w) + gaps(k) : Math.max(0, ...w)), head ? textWidth(opts.title, t().size, 700) : 0) + 2 * pad(); },
      tall(w) { const k = seen(), ws = widths(k, w - 2 * pad()), h = k.map((c, i) => c.tall(ws[i])); return (across ? Math.max(0, ...h) : sum(h) + gaps(k)) + top() + pad(); },
      draw(placed) {
        if (face) {
          // What lies over the rest is bright, a panel is quiet, and one within another has only a line.
          let inner = false; for (let a = n.parent; a; a = a.parent) inner ||= !!a.panel;
          const size = { width: n.w, height: n.h, radius: t().radius * 1.6 };
          Object.assign(face, size, { fill: { type: "linear", x2: 0, y2: 1, stops: inner && !opts.over ? [t().fill, t().ground] : t().glass }, stroke: t().line, glow: inner ? 0 : { size: opts.over ? 40 : 26, color: t().main, strength: opts.over ? 0.6 : 0.22 } });
          Object.assign(edge, size, { visible: !inner || !!opts.over, stroke: rim(t()), alpha: opts.over ? 1 : 0.6 });
        }
        if (head) Object.assign(head, { x: pad(), y: pad() - 2, fontSize: t().size, fill: t().ink, width: Math.max(1, n.w - 2 * pad()), maxLines: 1 });
        if (!placed) return;
        const k = seen(), room = n.h - top() - pad(), ws = widths(k, n.w - 2 * pad()), hs = across ? k.map((c, i) => c.fills[1] || c.tallInRow ? room : Math.min(room, c.tall(ws[i]))) : share(k.map((c, i) => c.tall(ws[i])), k.map(c => c.fills[1]), room - gaps(k));
        let at = across ? pad() : top();
        // Beside each other they stand on one line, so that a button is level with the box of a field and not with its label.
        k.forEach((c, i) => { c.x = across ? at : pad(); c.y = across ? top() + (room - hs[i]) * (opts.align ?? 1) : at; at += (across ? ws : hs)[i] + gap(); c.place(ws[i], hs[i]); });
      },
      // Puts other parts in the place of those that are there.
      show(...kids) { for (const k of n.kids) k.remove(); take(kids); layout(); },
    }, opts);
    // A press on its ground is not one on what lies behind it.
    if (face) { n.add(face, edge); n.on("pointerdown", e => { e.stop(); beside(); taken = true; }); n.on("click", e => e.stop()); }
    if (head) n.add(head);
    take(kids);
    return done(n);
  }

  const label = (says, opts = {}) => {
    const mono = opts.mono ? "mono" : "", line = text({ text: "", ...(mono && { fontFamily: mono }) }), n = make({ gives: !opts.width, wide: () => Math.ceil(textWidth(says, n.look().size, opts.bold ? 700 : 450, mono)) + 1, tall: w => n.inRow ? n.look().size * 1.3 : textHeight(says, n.look().size, Math.max(1, w), opts.bold ? 700 : 450, mono),
      get value() { return says; }, set value(v) { const was = [n.wide(), n.tall(n.w)]; says = String(v); n.draw(); if (n.wide() !== was[0] || n.tall(n.w) !== was[1]) layout(); },
      draw() { const t = n.look(); Object.assign(line, { text: says, visible: n.w >= Math.min(n.wide(), t.size), width: Math.max(1, n.w), maxLines: n.inRow ? 1 : 0, fontSize: t.size, fontWeight: opts.bold ? 700 : 450, fill: opts.dim ? t.dim : t.ink }); } }, opts);
    n.add(line); return done(n);
  };
  // A place for what you draw yourself. It gets what is left over, and says how large it is. Its empty ground hears the hand too.
  const space = (opts = {}) => {
    let told = "";
    const n = make({ fills: [1, 1], wide: () => 0, tall: () => 0, draw() { for (const p of [n, ground]) Object.assign(p, { width: n.w, height: n.h }); const is = n.w + " " + n.h; if (n.w && n.h && is !== told) { told = is; opts.onSize?.(n.w, n.h); } } }, opts);
    const ground = n.add(rect({ fill: opts.fill ?? "#ffffff00" })); n.clip = true; return done(n);
  };

  // A key as it is shown on a button and in a menu.
  const SHOWN = { ArrowUp: "↑", ArrowDown: "↓", ArrowLeft: "←", ArrowRight: "→", Escape: "esc", Delete: "del", Backspace: "⌫", Enter: "⏎" }, keyText = k => k.replace(/[A-Z][a-z]\w+$/, w => SHOWN[w] ?? w);

  function button(says, opts = {}) {
    if (typeof opts === "function") opts = { does: opts };
    let chosen = !!opts.chosen;
    const go = () => { if (!n.off) opts.does?.(n); return true; }, small = () => Math.max(18, n.look().size * 0.75), cap = () => opts.key ? textWidth(keyText(opts.key), small(), 700) + 14 : 0;
    const n = make({
      uses: true, wide: () => { const t = n.look(); return Math.ceil(textWidth(says, t.size, 650) + 2 * t.gap + (cap() && cap() + t.gap * 0.7)); }, tall: () => Math.round(n.look().size * 1.9),
      get value() { return says; }, set value(v) { says = String(v); n.draw(); layout(); },
      get chosen() { return chosen; }, set chosen(v) { chosen = !!v; n.draw(); },
      drop: go, key: k => (k === "Enter" || k === "Space") && go(), short: k => k === opts.key && go(),
      draw() {
        const t = n.look(), full = opts.main, c = cap(), w = textWidth(says, t.size, 650) + (c && c + t.gap * 0.7), x = Math.max(t.gap, (n.w - w) / 2);
        paint(t, { fill: full ? { type: "linear", x2: 0, y2: 1, stops: [mix(t.ground, t.main, 0.62), mix(t.ground, t.main, 0.32)] } : chosen ? t.main + "44" : t.fill, line: full ? rim(t) : chosen || opts.style?.main ? t.main : t.line, lit: full ? "#ffffff" : t.main, hover: full ? 0.12 : 0.16 });
        face.glow = full && !n.off ? { size: 20, color: t.main, strength: 0.45 } : 0;
        Object.assign(line, { text: says, x, y: mid(n.h, t.size), fontSize: t.size, fontWeight: 650, fill: t.ink, width: Math.max(1, n.w - x - (c ? c + t.gap * 1.7 : t.gap) + 1), maxLines: 1 });
        if (c) { Object.assign(keyBox, { x: x + w - c, y: (n.h - small() * 1.5) / 2, width: c, height: small() * 1.5, radius: 6, fill: full ? "#0d071866" : "#33205c" }); Object.assign(keyWord, { text: keyText(opts.key), x: x + w - c + 7, y: mid(n.h, small()), fontSize: small(), fontWeight: 700, fill: "#cbb5ff" }); }
      },
    }, opts), paint = skin(n), face = n.children[0], keyBox = n.add(rect({ visible: !!opts.key })), keyWord = words(n, { visible: !!opts.key }), line = words(n);
    return done(n);
  }

  // One line of text. Places in it are counted as JavaScript does, and always stand between two letters as a person sees them.
  function field(opts = {}) {
    let value = clean(opts.value), at = value.length, from = at, slide = 0, kind = "", past = [], next = [], held = false;
    const size = () => n.look().size, letters = () => textLetters(value, size()), low = () => Math.min(at, from), high = () => Math.max(at, from);
    const stops = () => [0, ...letters().map(l => l.to)], top = () => opts.label ? size() * 1.25 : 0;
    const xOf = (i, all = letters()) => { const l = all.find(l => l.from === i), z = all.at(-1); return l ? l.x + (l.back ? l.width : 0) : z ? z.x + (z.back ? 0 : z.width) : 0; };
    const near = p => { const x = p.x - n.look().gap * 0.8 + slide, all = letters(); return stops().reduce((a, b) => Math.abs(xOf(b, all) - x) < Math.abs(xOf(a, all) - x) ? b : a); };
    const go = (to, mark) => { at = to; if (!mark) from = to; kind = ""; n.draw(); };
    // Puts something in the place of what is marked. Letters that follow each other are undone together.
    const change = (put, how) => {
      if (!how || how !== kind) past.push([value, at, from]);
      next = []; kind = how; const a = low(); value = value.slice(0, a) + put + value.slice(high());
      at = from = stops().find(s => s >= a + put.length) ?? value.length; n.draw(); opts.onChange?.(value); return true;
    };
    const back = (a, b) => { if (!a.length) return true; b.push([value, at, from]); [value, at, from] = a.pop(); kind = ""; n.draw(); opts.onChange?.(value); return true; };
    const n = make({
      uses: true, grabs: true, fills: [1, 0], wide: () => size() * 9, tall: () => top() + Math.round(size() * 1.9),
      get value() { return value; }, set value(v) { v = clean(v); if (v === value) return; value = v; past = []; next = []; go(v.length); },
      press(p) { held = p.y >= top(); if (held) go(near(p)); }, drag(p) { if (held) go(near(p), true); }, all() { from = 0; at = value.length; n.draw(); },
      left() { kind = ""; from = at; n.draw(); opts.onLeave?.(value); }, paste(s) { s = clean(s); if (s) change(s, ""); },
      key(k, e) {
        const all = stops(), i = all.indexOf(at), turn = letters()[0]?.back ? -1 : 1, step = { ArrowLeft: -turn, ArrowRight: turn }[k];
        if (step) return go(at !== from && !e.shift ? step < 0 ? low() : high() : all[clamp(i + step, 0, all.length - 1)], e.shift), true;
        if (k === "Home" || k === "End") return go(k === "Home" ? 0 : value.length, e.shift), true;
        if (k === "Backspace" || k === "Delete") { const one = at === from; if (one) from = all[clamp(i + (k === "Delete" ? 1 : -1), 0, all.length - 1)]; return at === from || change("", one ? k : ""); }
        if (k === "Ctrl+A") return n.all(), true;
        if (k === "Ctrl+Z") return back(past, next);
        if (k === "Ctrl+Y") return back(next, past);
        if (k === "Enter" && opts.onEnter) return opts.onEnter(value), true;
        if (k === "Space") return change(" ", "");
        return !/^(Ctrl\+.|[A-Z][A-Za-z]+)$/.test(k) && change(k, at === from ? "type" : "");
      },
      draw() {
        const t = n.look(), y = top(), h = n.h - y, pad = t.gap * 0.8, room = n.w - 2 * pad, all = letters(), x = xOf(at, all), mine = shows(n, "focus"), ty = mid(h, t.size);
        paint(t, { y, h, fill: t.ground, line: shows(n, "hover") ? t.main : t.line, hover: 0.05 });
        slide = clamp(slide, Math.max(0, x + 3 - room), Math.max(0, Math.min(x, textWidth(value, t.size) + 3 - room)));
        if (opts.label) Object.assign(name, { text: opts.label, fontSize: Math.max(18, t.size * 0.8), fill: mine ? t.ink : t.dim, y: -2 });
        Object.assign(inner, { x: pad - 3, y, width: Math.max(1, room + 6), height: h });
        Object.assign(line, { text: value || (opts.hint ?? ""), x: 3 - slide, y: ty, fontSize: t.size, fill: value ? t.ink : t.dim });
        const part = all.filter(l => l.from >= low() && l.to <= high());
        Object.assign(mark, { visible: part.length > 0, d: part.map(l => "M" + [l.x + 3 - slide, ty - 1] + "h" + l.width + "v" + (t.size * 1.3 + 2) + "h" + -l.width + "Z").join("") || "M0 0", fill: t.main, alpha: mine ? 0.45 : 0.2 });
        Object.assign(caret, { visible: mine, x: 1.5 + x - slide, y: ty, width: 3, height: t.size * 1.3, radius: 1.5, fill: t.hot });
      },
    }, opts), paint = skin(n), name = words(n, { visible: !!opts.label }), inner = n.add(group({ width: 1, height: 1, clip: true })), mark = inner.add(path({ d: "M0 0" })), line = words(inner), caret = inner.add(rect());
    return done(n);
  }

  // Rows that scroll, with columns or without. Only those that are in sight are there as nodes.
  function list(opts = {}) {
    let items = opts.items ?? [], at = opts.at ?? -1, hot = -1, goal = 0, grip = null, base = 0, news = 0, built = "", last = -1e9, twice = false;
    const cols = opts.columns?.map(c => typeof c === "string" ? { name: c } : c), EDGE = 6;
    const cell = (r, c) => clean(c ? c.of ? c.of(r) : r[c.name] : opts.of ? opts.of(r) : r?.text ?? r);
    const high = () => Math.round(n.look().size * 1.7), head = () => EDGE + (cols ? high() : 0), view = () => Math.max(1, n.h - head() - EDGE), most = () => Math.max(0, items.length * high() - view());
    const rowAt = p => { const i = Math.floor((p.y - head() + goal) / high()); return p.y >= head() && p.y < n.h - EDGE && p.x < n.w - (most() ? 18 : 0) && i < items.length ? i : -1; };
    // Where each column begins and how wide it is: what has no width shares what is left.
    const places = () => { const gap = n.look().gap, all = cols ?? [{}], room = n.w - 2 * gap - 8 - gap * (all.length - 1), free = room - sum(all.map(c => c.width ?? 0)), parts = all.filter(c => !c.width).length; let x = gap; return all.map(c => { const w = Math.max(1, c.width ?? free / parts), p = { c, x, w }; x += w + gap; return p; }); };
    const put = (to, p, says, y, more) => words(to, { text: says, x: p.x, y, width: p.w, maxLines: 1, align: p.c.align ?? "left", ...more });
    function scroll(y, now) {
      const t = n.look(), h = high(), far = 2 * view(); hot = -1; goal = clamp(y, 0, most());
      // From far away it comes only the last bit of the way.
      let was = now ? goal : clamp(base - rows.y, goal - far, goal + far); const jump = Math.abs(goal - base) > 5e4;
      // The scene takes no place beyond 100,000, so in a very long list the rows are counted from near where one is.
      if (jump) { base = Math.floor(goal / h) * h; built = ""; mark.visible = false; }
      if (rows.y !== base - was) { rows.y = base - was; goals.delete(rows); }
      const from = Math.min(was, goal), to = Math.max(was, goal) + view(), a = Math.max(0, Math.floor(from / h)), b = Math.min(items.length, Math.ceil(to / h)), is = [a, b, n.w, news, t.size, t.ink].join();
      if (is !== built) { built = is; texts.children = []; const all = places(); for (let i = a; i < b; i++) for (const p of all) put(texts, p, cell(items[i], cols && p.c), i * h - base + mid(h, t.size), { fontSize: t.size, fill: t.ink }); }
      const long = Math.max(30, view() * view() / (view() + most()));
      Object.assign(thumb, { visible: most() > 0, x: n.w - 12, width: 5, height: long, radius: 2.5, fill: t.main });
      glide(rows, { y: base - goal }, now); glide(thumb, { y: head() + (most() ? goal / most() : 0) * (view() - long) }, now);
      if (jump) n.draw();
    }
    const choose = i => { if (i < 0 || !items.length) return; at = clamp(i, 0, items.length - 1); const y = at * high(); scroll(clamp(goal, y + high() - view(), y)); n.draw(); opts.onSelect?.(items[at], at); };
    const n = make({
      uses: true, grabs: true, fills: [1, 1], wide: () => n.look().size * 10, tall: () => head() + EDGE + 4 * high(),
      get items() { return items; }, set items(v) { const was = items[at]; items = v; news++; const i = v.indexOf(was); at = i >= 0 ? i : Math.min(at, v.length - 1); n.draw(true); },
      get at() { return at; }, set at(v) { if (v < 0) { at = -1; n.draw(); } else if (v !== at) { at = Math.min(v, items.length - 1); const y = at * high(); scroll(clamp(goal, y + high() - view(), y)); n.draw(); } },
      get value() { return items[at]; },
      wheel(d) { scroll(goal + d * high() * 2); n.move(inside(n, pointer)); },
      move(p) { const i = p ? rowAt(p) : -1; if (i !== hot) { hot = i; n.draw(); } },
      press(p) { grip = most() && p.x >= n.w - 18 ? p.y - thumb.y : null; if (grip !== null) { if (grip < 0 || grip > thumb.height) { grip = thumb.height / 2; n.drag(p); } return; } const i = rowAt(p), now = performance.now(); twice = i >= 0 && i === at && now - last < 400; last = now; choose(i); },
      drag(p) { if (grip !== null) scroll((p.y - grip - head()) / Math.max(1, view() - thumb.height) * most(), true); },
      drop(p) { if (twice && rowAt(p) === at) opts.onChoose?.(items[at], at); twice = false; },
      key(k) {
        const page = Math.max(1, Math.floor(view() / high()) - 1), to = { ArrowUp: at - 1, ArrowDown: at + 1, PageUp: at - page, PageDown: at + page, Home: 0, End: items.length }[k];
        if (to !== undefined) return choose(Math.max(0, to)), true;
        if (k === "Enter" && at >= 0 && opts.onChoose) return opts.onChoose(items[at], at), true;
      },
      draw(placed) {
        const t = n.look(), h = high();
        paint(t, { fill: t.ground, hover: 0 });
        Object.assign(inner, { x: 3, y: head(), width: Math.max(1, n.w - 6), height: view() }); rows.x = -3;
        if (cols && placed) { top.children = []; for (const p of places()) put(top, p, p.c.name, EDGE / 2 + mid(h, 18), { fontSize: Math.max(18, t.size * 0.8), fill: t.dim }); top.add(rect({ x: 2, y: head() - 2, width: Math.max(1, n.w - 4), height: 1.5, fill: t.line })); }
        Object.assign(none, { visible: !items.length, text: opts.empty ?? "Nothing here", x: n.w / 2, y: head() + mid(view(), t.size), align: "center", fontSize: t.size, fill: t.dim });
        if (placed) scroll(goal, true);
        if (n.still === "hover") hot = 1;
        const was = mark.visible; Object.assign(mark, { visible: at >= 0 && at < items.length, x: EDGE, width: Math.max(1, n.w - 2 * EDGE - (most() ? 10 : 0)), height: h, radius: t.radius * 0.6, fill: t.main, alpha: shows(n, "focus") ? 0.42 : 0.24 }); glide(mark, { y: clamp(Math.max(0, at) * h - base, -9e4, 9e4) }, placed || !was);
        Object.assign(light, { visible: hot >= 0 && hot < items.length && hot !== at, x: EDGE, y: hot < 0 ? 0 : hot * h - base, width: mark.width, height: h, radius: mark.radius, fill: t.main, alpha: 0.13 });
      },
    }, opts), paint = skin(n), top = n.add(group()), inner = n.add(group({ width: 1, height: 1, clip: true })), rows = inner.add(group()), light = rows.add(rect()), mark = rows.add(rect({ visible: false })), texts = rows.add(group()), none = words(n), thumb = n.add(rect());
    return done(n);
  }

  const slug = s => s.toLowerCase().replace(/[^\p{L}\p{N}]+/gu, "-").replace(/^-|-$/g, "");
  // A menu that opens at a place { x, y } of the stage, or under a component. An item is "-" or { text, key, does, off, chosen }.
  function menu(items, spot, { side, roam, closed } = {}) {
    let at = spot.show === "hover" ? 0 : -1;
    const t = { ...theme }, RH = Math.round(t.size * 1.7), can = i => items[i]?.does && !items[i].off, marks = items.some(i => i.chosen !== undefined), left = t.gap + (marks ? 26 : 0);
    const ys = [6]; for (const i of items) ys.push(ys.at(-1) + (i === "-" ? 13 : RH));
    const rowAt = p => within(n, p) ? items.findIndex((_, i) => can(i) && p.y >= ys[i] && p.y < ys[i + 1]) : -1;
    const pick = i => { if (!can(i)) return; layer.close(); items[i].does(); };
    const n = make({
      uses: true, wide: () => Math.ceil(Math.max(180, ...items.map(i => i === "-" ? 0 : left + textWidth(i.text, t.size) + (i.key ? 40 + textWidth(keyText(i.key), 18, 700) : 0) + t.gap))), tall: () => ys.at(-1) + 6,
      move(p) { const i = p ? rowAt(p) : -1; if (i !== at) { at = i; n.draw(); } }, drop(p) { pick(rowAt(p)); },
      key(k) {
        const d = { ArrowDown: 1, ArrowUp: -1 }[k], s = { ArrowRight: 1, ArrowLeft: -1 }[k];
        if (d) { let i = at < 0 && d < 0 ? 0 : at; for (let c = 0; c < items.length; c++) { i = (i + d + items.length) % items.length; if (can(i)) { at = i; break; } } n.draw(); }
        else if (s) side?.(s); else if (k === "Enter" || k === "Space") pick(at);
        return k !== "Escape";
      },
      draw() { Object.assign(light, { visible: at >= 0, x: 6, width: n.w - 12, height: RH, y: ys[Math.max(0, at)] }); },
    });
    const w = n.wide(), h = n.tall(), rows = [];
    n.add(rect({ width: w, height: h, radius: t.radius, fill: { type: "linear", x2: 0, y2: 1, stops: t.glass }, stroke: rim(t), strokeWidth: 2, glow: { size: 30, color: t.main, strength: 0.5 } }));
    const light = n.add(rect({ radius: t.radius * 0.6, fill: t.main, alpha: 0.36 }));
    items.forEach((i, k) => {
      if (i === "-") return n.add(rect({ x: 12, y: ys[k] + 6, width: w - 24, height: 1.5, fill: t.line }));
      const row = n.add(group({ y: ys[k], alpha: can(k) ? 1 : 0.42 })); rows.push([row, "item-" + slug(i.text)]);
      words(row, { text: i.text, x: left, y: mid(RH, t.size), fontSize: t.size, fill: t.ink });
      if (i.chosen) row.add(polyline({ points: [[t.gap, RH / 2], [t.gap + 6, RH / 2 + 6], [t.gap + 16, RH / 2 - 7]], stroke: t.hot, strokeWidth: 3 }));
      if (i.key) words(row, { text: keyText(i.key), x: w - t.gap - textWidth(keyText(i.key), 18, 700), y: mid(RH, 18), fontSize: 18, fontWeight: 700, fill: t.dim });
    });
    // One to look at, as a part among others.
    if (spot.show) return done(own(n, { uses: false }));
    const layer = open({ body: n, drop: n, roam, closed, sit() { let { x, y } = spot; if (spot.place) { ({ x, y } = where(spot)); y += y + spot.h + h + 16 > stage.height ? -h - 6 : spot.h + 6; } n.x = clamp(x, 8, Math.max(8, stage.width - w - 8)); n.y = clamp(y, 8, Math.max(8, stage.height - h - 8)); n.place(w, h); } });
    // For tests. An id that is there already stays with who has it.
    for (const [row, id] of rows) if (!globalThis.find(id)) row.id = id;
    focus(n);
    return layer;
  }

  // The bar of menus: { File: [items], Edit: () => [items] }. A function is asked each time, for items that change.
  function bar(menus, opts = {}) {
    let at = 0, hot = -1, is = -1, layer = null;
    const names = Object.keys(menus), size = () => n.look().size, items = i => { const m = menus[names[i]]; return typeof m === "function" ? m() : m; };
    const xs = () => { const x = [6]; for (const s of names) x.push(x.at(-1) + textWidth(s, size(), 600) + 2 * n.look().gap); return x; }, hit = p => within(n, p) ? names.findIndex((_, i) => p.x >= xs()[i] && p.x < xs()[i + 1]) : -1;
    function show(i) {
      layer?.close(true); at = is = i; const w = where(n);
      layer = menu(items(i), { x: w.x + xs()[i], y: w.y + n.h + 4 }, { side: d => show((i + d + names.length) % names.length), roam: e => { const j = hit(inside(n, e)); if (j >= 0 && j !== is) show(j); }, closed: () => { layer = null; is = -1; n.draw(); } });
      n.draw();
    }
    const n = make({
      uses: true, fills: [1, 0], wide: () => xs().at(-1) + 6, tall: () => Math.round(size() * 1.9),
      press(p) { const i = hit(p); if (i >= 0) show(i); }, move(p) { const i = p ? hit(p) : -1; if (i !== hot) { hot = i; n.draw(); } },
      key(k) { const d = { ArrowRight: 1, ArrowLeft: -1 }[k]; if (d) { at = (at + d + names.length) % names.length; n.draw(); return true; } if (["Enter", "Space", "ArrowDown"].includes(k)) { show(at); layer.body.key("ArrowDown"); return true; } },
      short(k) { for (let i = 0; i < names.length; i++) { const m = items(i).find(m => m.key === k && m.does && !m.off); if (m) { m.does(); return true; } } },
      draw() {
        const t = n.look(), x = xs(), i = is >= 0 ? is : shows(n, "focus") ? at : n.still === "hover" ? 0 : hot;
        Object.assign(face, { width: n.w, height: n.h, radius: t.radius, fill: t.fill, stroke: t.line });
        Object.assign(light, { visible: i >= 0, y: 5, height: n.h - 10, radius: t.radius * 0.6, fill: t.main, alpha: is >= 0 || shows(n, "focus") ? 0.42 : 0.18 }); if (i >= 0) Object.assign(light, { x: x[i], width: x[i + 1] - x[i] });
        titles.forEach((w, i) => Object.assign(w, { text: names[i], x: x[i] + t.gap, y: mid(n.h, t.size), fontSize: t.size, fontWeight: 600, fill: t.ink }));
      },
    }, opts), face = n.add(rect({ strokeWidth: 1.5 })), light = n.add(rect()), titles = names.map(s => words(n, opts.show ? {} : { id: "menu-" + slug(s) }));
    return done(n);
  }

  // A question or a form over the rest. The first button is what Enter does, and one whose function gives back false leaves it open.
  function dialog({ title, text: says, body = [], buttons = { Close: null }, width = 560, onClose, show }) {
    const all = Object.entries(buttons).map(([w, f], i) => button(w, { main: !i, show, does: () => { if (f?.() !== false) layer.close(); } }));
    const n = box(false, [...(says ? [label(says, { dim: true })] : []), ...[body].flat(), row([space({ height: 1 }), ...all])], { title, panel: true, over: true, ...(show && { width }) });
    if (show) return n;
    const layer = open({ body: n, closed: onClose, key: k => { if (k === "Enter") all[0]?.key(k); }, sit() { const w = Math.min(width, stage.width - 2 * theme.gap), h = n.tall(w); n.x = (stage.width - w) / 2; n.y = Math.max(theme.gap, (stage.height - h) * 0.42); n.place(w, h); } }, true);
    const first = comps().find(c => c.key); focus(first ?? null); first?.all?.();
    return layer;
  }

  const row = (kids, opts) => box(true, kids, opts), column = (kids, opts) => box(false, kids, opts), panel = (kids, opts) => box(false, kids, { panel: true, ...opts });
  // Fills the pane with it, now and whenever the pane changes.
  function app(n) { root = n; stage.add(n); stage.background = { type: "linear", x2: 0, y2: 1, stops: ["#150b28", theme.ground] }; layout(); return n; }
  function layout() { if (!root) return; Object.assign(stage, { width: screen.width / theme.zoom, height: screen.height / theme.zoom }); root.place(stage.width, stage.height); for (const l of layers) l.resize(); }
  on("resize", layout);
  return { theme, app, layout, row, column, panel, space, label, button, field, list, menu, bar, dialog, focus, inside, get open() { return closing || layers.length > 0; }, keys: more => { Object.assign(shortcuts, more); },
    // For more components beside this file, such as those of map.js.
    kit: { MS, own, clean, clamp, glide, rim, where, within, shows, make, done } };
})();
