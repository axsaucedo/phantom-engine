// The parts of a map of sessions: session, link, mark, counts. Loaded behind ui.js, it adds them to ui. How to use it: map.md beside this file.
Object.assign(ui, (() => {
  const { stage, onFrame, group, rect, circle, line, path, polyline, text, textWidth, textHeight } = globalThis;
  const { MS, own, clean, glide, rim, where, shows, make, done } = ui.kit;
  const AMBER = "#ffb020", HUE = { blocked: AMBER, asking: AMBER, done: "#2ee6a0", error: "#ff3b4e" }, FAINT = "#6b5a8e", DARK = "#160c28", ORDER = ["blocked", "asking", "error", "done", "working", "idle"];
  // asking is one that works on while it waits for you.
  const works = s => s === "working" || s === "asking", waiting = s => s === "blocked" || s === "asking";
  const says = v => clean(typeof v !== "number" ? v : v < 1 ? "just now" : v < 60 ? Math.floor(v) + " min" : v < 1440 ? Math.floor(v / 60) + " h " + Math.floor(v % 60) + " min" : Math.floor(v / 1440) + " d");
  const words = (x, y, s, fontSize, fill, more) => text({ x, y, text: s, fontSize, fill, ...more });
  // The numbers here are those of letters of 24, and all follows the size of the theme. Below 18 nobody reads.
  const by = n => n.look().size / 24, small = v => Math.max(18, v);

  // A component whose fields can be changed at any time, and can be given a place at once.
  function part(names, how, opts) {
    const o = { ...opts }, n = make(how, o);
    own(n, { skin: n.add(group()), seen: undefined, links: new Set() });
    for (const k of names) own(n, { get [k]() { return o[k]; }, set [k](v) { if (o[k] === v) return; o[k] = v; n.place(n.wide(), n.tall(n.wide())); if (n.parent?.kids) ui.layout(); } });
    // Links hear of each step of a move, also on a glide or under the hand.
    for (const k of ["x", "y"]) { let v = o[k] ?? 0; Object.defineProperty(n, k, { enumerable: true, configurable: true, get: () => v, set(to) { v = to; tell(n); } }); }
    return n;
  }
  const tell = n => { for (const l of n.links) l.follow(); };
  // The picture as it is now comes over the one before in 200 ms, and the same one is left alone.
  function dress(n, key, kids) {
    key = JSON.stringify([key, n.look()]); if (key === n.seen) return;
    const was = n.skin.children.at(-1), now = n.skin.add(group({ alpha: was ? 0 : 1 }, kids())); n.seen = key;
    // The old one leaves late, or both are half there in the middle and it blinks.
    if (was) { was.to({ alpha: 0 }, MS, "ease-in").then(() => was.remove()); now.to({ alpha: 1 }, MS); }
  }
  // What moves costs, so it does so for a moment, or for ever only where alive says so. It speeds up and slows down softly, and what is taken off the stage stops.
  function motor(n, turn, opts) {
    let v = 0, left = 0, end = null, alive = false;
    const step = (t, dt) => {
      dt = Math.min(dt, 0.1); left -= dt; let top = n; while (top.parent) top = top.parent;
      const to = left > 0 ? 3 : alive ? 1 : 0; v += (to - v) * (1 - Math.exp(-7 * dt));
      if (top !== stage || !to && v < 0.01) { v = 0; end(); end = null; }
      turn(v * dt, Math.min(1, v));
    }, go = () => { end ??= onFrame(step); };
    own(n, { pulse() { left = 0.8; go(); }, get alive() { return alive; }, set alive(on) { alive = !!on; if (on) go(); } });
    n.alive = opts.alive;
  }

  // Who works has a ring that spins, which costs next to nothing. All other signs turn in once when they are fresh, and then stay in their colour.
  function sign(state, r, x = 0, y = 0, fresh = false) {
    const dark = { stroke: DARK, strokeWidth: r * 0.26 }, c = HUE[state] ?? FAINT, thin = { strokeWidth: r * 0.26 };
    const ring = big => [circle({ r: big, stroke: "#3a2a5c", ...thin }), circle({ r: big, stroke: "#ff5e87", ...thin, dash: [big * 1.75, big * 2 * Math.PI - big * 1.75], rotation: 150, spin: true })];
    const stop = r => [circle({ r, fill: c }), line({ x1: 0, y1: -0.5 * r, x2: 0, y2: 0.08 * r, stroke: DARK, strokeWidth: r * 0.26 }), circle({ y: 0.5 * r, r: r * 0.16, fill: DARK })];
    const kids = { working: () => ring(r * 0.8), blocked: () => stop(r), asking: () => [...stop(r * 0.78), ...ring(r * 1.12)],
      done: () => [circle({ r, fill: c }), polyline({ points: [[-0.42 * r, 0.04 * r], [-0.1 * r, 0.36 * r], [0.45 * r, -0.32 * r]], ...dark })],
      error: () => [circle({ r, fill: c }), path({ d: "M" + [-0.35 * r, -0.35 * r] + "L" + [0.35 * r, 0.35 * r] + "M" + [0.35 * r, -0.35 * r] + "L" + [-0.35 * r, 0.35 * r], ...dark })] }[state] ?? (() => [circle({ r: r * 0.7, stroke: c, strokeWidth: r * 0.2 })]);
    return group({ x: x + r, y: y + r, ...(fresh && { animate: { rotation: { from: -200, to: 0, duration: 500, ease: "ease-out" }, scale: { from: 0.3, to: 1, duration: 500, ease: "ease-out" } } }) }, kids());
  }

  function mark(state, opts = {}) {
    let was;
    const r = () => (opts.size ?? 26 * by(n)) / 2, n = part(["state"], { wide: () => 2 * r(), tall: () => 2 * r(), draw() { const fresh = n.seen !== undefined && was !== n.state; was = n.state; dress(n, n.state, () => [sign(n.state, r(), 0, 0, fresh)]); } }, { ...opts, state });
    return done(n);
  }
  function counts(value, opts = {}) {
    const all = () => { let x = 0; const k = by(n); return ORDER.filter(s => n.value[s]).map(s => { const at = x, w = 38 * k + textWidth(String(n.value[s]), 25 * k); x += w + 24 * k; return { s, x: at, end: at + w }; }); };
    const n = part(["value"], { wide: () => Math.ceil(all().at(-1)?.end ?? 0) + 1, tall: () => 33 * by(n),
      draw() { const k = by(n); dress(n, n.value, () => all().flatMap(({ s, x }) => [sign(s, 14 * k, x, 3 * k), words(x + 38 * k, 0, String(n.value[s]), 25 * k, n.look().ink)])); } }, { ...opts, value });
    return done(n);
  }

  // A session is a card of dark glass. Who rests steps back, and who works has a ring that spins.
  const SIZES = { line: [24, 20, 374], card: [25, 20, 374], large: [29, 22, 500] };
  function session(opts = {}) {
    let w = 0, h = 0, fast = 0, was, chosen = !!opts.chosen;
    const hand = opts.onChoose || opts.does;
    const size = () => SIZES[n.size] ?? SIZES.card, letters = () => [size()[0] * by(n), small(size()[1] * by(n))];
    const choose = () => { for (const s of n.parent?.children ?? []) if (s !== n && s.chosen) s.chosen = false; n.chosen = true; opts.onChoose?.(n); };
    const n = part(["name", "state", "says", "age", "helpers", "size", "lines"], {
      uses: !!hand, wide: () => size()[2] * by(n),
      tall(wide) { const k = by(n), [big, less] = letters(); return n.size === "line" ? 48 * k : n.size !== "large" ? 29.5 * k + (big + less) * 1.3 : 39 * k + big * 1.3 + (n.says ? Math.min(textHeight(clean(n.says), less, wide - 38 * k), (n.lines || Infinity) * less * 1.3) : 0); },
      // Its size as it is seen, on the way to w and h.
      get wideNow() { return w; }, set wideNow(v) { w = v; shape(); }, get highNow() { return h; }, set highNow(v) { h = v; shape(); },
      get chosen() { return chosen; }, set chosen(v) { chosen = !!v; n.draw(); },
      drop() { if (opts.does && (chosen || !opts.onChoose)) opts.does(n); else choose(); },
      key(k) { if (k === "Enter" && opts.does) return opts.does(n), true; if (k === "Enter" || k === "Space") return choose(), true; },
      draw() {
        const t = n.look(), k = by(n), [big, less] = letters(), s = n.state ?? "idle", c = HUE[s], quiet = s === "idle", first = n.seen === undefined, flat = n.size === "line", fresh = !first && was !== s;
        was = s;
        const age = says(n.age), said = clean(n.says), kids = n.helpers ?? [];
        dress(n, [clean(n.name), s, said, age, kids, n.size, n.w, n.h], () => {
          const aw = age ? textWidth(age, less, 600) + 22 * k : 0, y = flat ? n.h / 2 - big * 0.66 : 13 * k, dots = kids.slice(0, 5), more = kids.length > 5 ? "+" + (kids.length - 5) : "", dw = kids.length ? dots.length * 14 * k + 8 * k + (more && textWidth(more, less) + 6 * k) : 0, room = Math.max(1, n.w - 70 * k - aw - dw);
          const side = n.w - 18 * k - aw - dw + 8 * k, is = sign(s, 13 * k, 20 * k, flat ? n.h / 2 - 13 * k : 17 * k, fresh);
          const edge = { width: w || n.w, height: h || n.h, radius: t.radius * 1.8, stroke: c ?? rim(t), strokeWidth: quiet ? 1.4 : 2.2 }, glow = { size: waiting(s) ? 34 : 24, color: c ?? t.main, strength: quiet ? 0.2 : waiting(s) ? 1 : 0.75 };
          // A card that is only a tone would show its own light, links and neighbours from behind. So its light comes first, and then its place is wiped clean.
          return [...(t.tone ? [rect({ ...edge, glow, alpha: quiet ? 0.55 : 1 }), rect({ ...edge, fill: "#000000", stroke: "#000000", blend: "erase" })] : []), group({ alpha: quiet ? 0.55 : 1 }, [
            rect({ ...edge, fill: t.tone ?? { type: "linear", x2: 0, y2: 1, stops: t.glass }, ...(!t.tone && { glow }) }),
            is,
            words(58 * k, y, clean(n.name), big, t.ink, { fontWeight: 650, width: room, maxLines: 1 }),
            ...(age ? [words(n.w - 18 * k, flat ? n.h / 2 - less * 0.66 : y + 0.98 * (big - less), age, less, waiting(s) ? AMBER : t.dim, { fontWeight: 600, align: "right" })] : []),
            ...dots.map((d, i) => { const s = d.state ?? d, c = HUE[s] ?? (s === "working" ? t.hot : FAINT); return circle({ x: side + (i * 14 + 5) * k, y: y + big * 0.66, r: 4.5 * k, ...(s === "idle" ? { stroke: c, strokeWidth: 1.5 } : { fill: c }) }); }),
            ...(more ? [words(side + dots.length * 14 * k, y + 0.98 * (big - less), more, less, t.dim)] : []),
            ...(!flat && said ? [words(20 * k, 20 * k + big * 1.3, said, less, waiting(s) || s === "error" ? t.ink : t.dim, { width: Math.max(1, n.w - 38 * k), maxLines: Math.max(1, Math.round((n.h - 32 * k - big * 1.3) / (less * 1.3))) })] : []),
          ])];
        });
        glide(n, { wideNow: n.w, highNow: n.h }, first);
        glide(light, { alpha: shows(n, "pressed") ? 0.2 : chosen ? 0.18 : shows(n, "hover") ? 0.08 : 0 }, first); glide(ring, { alpha: shows(n, "focus") || chosen ? 1 : 0 }, first);
      },
    }, { ...opts, helpers: opts.helpers ?? opts.children });
    const light = n.add(rect({ alpha: 0 })), ring = n.add(rect({ x: -6, y: -6, alpha: 0, strokeWidth: 3 }));
    function shape() {
      const t = n.look(), radius = t.radius * 1.8, s = n.state ?? "idle", box = { width: w, height: h, radius };
      // The light round it swells when something has happened, and settles in its colour.
      const glow = { size: (waiting(s) ? 34 : 24) + 22 * fast, color: HUE[s] ?? t.main, strength: (s === "idle" ? 0.2 : waiting(s) ? 1 : 0.75) + 0.9 * fast };
      for (const b of n.skin.children) {
        const [lamp, hole] = b.children, card = b.children.at(-1).children[0];
        Object.assign(card, box); if (hole) Object.assign(hole, box); Object.assign(hole ? lamp : card, box, { glow });
      }
      Object.assign(light, box, { fill: t.main }); Object.assign(ring, { width: w + 12, height: h + 12, radius: radius + 6, stroke: rim(t), glow: { size: 22, color: t.main, strength: 0.8 } });
      tell(n);
    }
    motor(n, (d, v) => { fast = v; shape(); }, opts);
    return done(n);
  }

  // The curve between two of them. Small lights run along it when something has happened, and are gone when it rests. It lies where its ends lie: put it into the same group, below them.
  function link(from, to, opts = {}) {
    let fast = 0, us = [0.34, 0.72], ends = null;
    const ups = a => { const all = []; for (; a; a = a.parent) all.push(a); return all; };
    const n = part(["state"], {
      wide: () => 0, tall: () => 0,
      draw() {
        const t = n.look(), s = n.state ?? "idle", c = HUE[s], quiet = s === "idle";
        dress(n, s, () => [path({ d: "M0 0", stroke: c ?? { ...rim(t), y2: 0.4 }, strokeWidth: 2.4, alpha: quiet ? 0.35 : 0.85, glow: { size: 14, color: c ?? t.main, strength: quiet ? 0.2 : 0.55 } })]);
        n.follow();
      },
      follow() {
        const both = ups(to), over = ups(from).slice(1).find(a => both.includes(a)), o = over ? where(over) : { x: 0, y: 0, scale: 1 };
        const [a, b] = [from, to].map(e => { const w = where(e); return { x: (w.x - o.x) / o.scale, y: (w.y - o.y) / o.scale }; });
        const bx = b.x, by = b.y + to.highNow / 2, ax = a.x + from.wideNow, ay = a.y + from.highNow / 2, m = (bx - ax) / 2, sx = (a.x + bx) / 2;
        // To one that stands below and not beside, it leaves at the foot and turns in, as in a list.
        ends = bx > ax ? [[ax, ax + m, bx - m, bx], [ay, ay, by, by]] : [[sx, sx, sx, bx], [a.y + from.h, by, by, by]];
        const [[x0, x1, x2, x3], [y0, y1, y2, y3]] = ends;
        for (const l of n.skin.children) l.children[0].d = "M" + [x0, y0] + "C" + [x1, y1, x2, y2, x3, y3];
        lights();
      },
      remove(...kids) { if (!kids.length) for (const e of [from, to]) e.links.delete(n); return Object.getPrototypeOf(n).remove.apply(n, kids); },
    }, opts);
    const dots = us.map(() => n.add(circle({ r: 4, fill: "#ffffff", visible: false })));
    function lights() {
      if (ends) dots.forEach((dot, i) => {
        const t = us[i], u = 1 - t, at = ([a, b, c, d]) => u ** 3 * a + 3 * u * u * t * b + 3 * u * t * t * c + t ** 3 * d, alpha = fast * Math.min(1, 9 * t, 9 * u);
        Object.assign(dot, { x: at(ends[0]), y: at(ends[1]), alpha, visible: alpha > 0, glow: { size: 10, color: n.look().hot } });
      });
    }
    motor(n, (d, v) => { const long = Math.max(40, Math.hypot(ends[0][3] - ends[0][0], ends[1][3] - ends[1][0])); us = us.map(u => (u + d * 60 / long) % 1); fast = v; lights(); }, opts);
    from.links.add(n); to.links.add(n);
    return done(n);
  }

  return { session, link, mark, counts };
})());
