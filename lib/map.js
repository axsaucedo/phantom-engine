// The parts of a map of sessions: session, link, orb, board, mark, waits, counts. Loaded behind ui.js, it adds them to ui. How to use it: map.md beside this file.
Object.assign(ui, (() => {
  const { stage, onFrame, group, rect, circle, line, path, polyline, text, shader, textWidth, textHeight } = globalThis;
  const { MS, own, clean, clamp, glide, rim, where, within, shows, make, done } = ui.kit;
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
      turn(v * dt, Math.min(1, v), dt);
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
  function waits(age, opts = {}) {
    const n = part(["age"], { wide: () => 38 * by(n) + textWidth(says(n.age), n.look().size, 600) + 1, tall: () => 32 * by(n),
      draw() { const k = by(n), s = n.look().size; dress(n, says(n.age), () => [sign("blocked", 13 * k, 0, 3 * k), words(38 * k, 0, says(n.age), s, AMBER, { fontWeight: 600 })]); } }, { ...opts, age });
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
      port: side => [side > 0 ? w : 0, h / 2],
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
        const q = to.port(-1, a.x - b.x, a.y - b.y), bx = b.x + q[0], by = b.y + q[1], p = from.port(1, bx - a.x, by - a.y), ax = a.x + p[0], ay = a.y + p[1], m = (bx - ax) * (from.round ? 0.42 : 0.5), sx = (a.x + bx) / 2;
        // To one that stands below and not beside, it leaves at the foot and turns in, as in a list.
        ends = bx > ax || from.round ? [[ax, ax + m, bx - m, bx], [ay, ay, by, by]] : [[sx, sx, sx, bx], [a.y + from.h, by, by, by]];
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

  // The orb of home and its moods.
  const MOODS = {
    idle: { r: 0.66, g: 0.44, b: 1, r2: 0.86, g2: 0.36, b2: 0.84, speed: 0.22, turn: 0.5, breathe: 1, pulse: 0, shiver: 0 },
    working: { r: 0, g: 0.6, b: 1, r2: 0.8, g2: 0.36, b2: 1, speed: 0.95, turn: 2.8, breathe: 0.3, pulse: 0, shiver: 0 },
    blocked: { r: 1, g: 0.69, b: 0.13, r2: 1, g2: 0.42, b2: 0.05, speed: 0.35, turn: 0.7, breathe: 0, pulse: 1, shiver: 0 },
    done: { r: 0.18, g: 0.9, b: 0.63, r2: 0.45, g2: 1, b2: 0.55, speed: 0.18, turn: 0.4, breathe: 0.6, pulse: 0, shiver: 0 },
    error: { r: 1, g: 0.23, b: 0.31, r2: 1, g2: 0.3, b2: 0.12, speed: 0.8, turn: 0.9, breathe: 0, pulse: 0, shiver: 1 },
  };
  function orb(opts = {}) {
    const S = opts.size ?? 420, mood = () => MOODS[n.state] ?? (n.state === "asking" ? { ...MOODS.blocked, speed: 0.95, turn: 2.8 } : MOODS.idle);
    let from = null, to = null, way = 1, mine = {}, phase = 3.4, clock = 4, ripple = -1;
    const less = () => Math.max(n.look().size, S / 30), high = () => n.says ? textHeight(clean(n.says), less(), n.w || n.wide()) : 0;
    const n = part(["state", "says", "waits"], {
      round: true, wide: () => S * 0.8, tall: () => n.says ? S * 0.73 + high() : S * 0.8,
      get way() { return way; }, set way(v) { way = v; mine = Object.fromEntries(Object.keys(to).map(k => [k, from[k] + (to[k] - from[k]) * v])); show(); },
      // Where a link leaves it: on its rim, on the side of the other end.
      port(side, dx, dy) { const x = n.w / 2, y = S * 0.4, a = Math.atan2(dy - y, dx - x), R = S * 0.248; return [x + Math.cos(a) * R, y + Math.sin(a) * R]; },
      draw() {
        const next = mood(), first = !to;
        if (first) { from = to = next; n.way = 1; } else if (JSON.stringify(next) !== JSON.stringify(to)) { from = mine; to = next; way = 0; n.to({ way: 1 }, MS); }
        Object.assign(ball, { x: n.w / 2 - S / 2, y: S * -0.1 });
        dress(n, [n.says, n.waits, n.w], () => [...(n.says ? [words(0, S * 0.73, clean(n.says), less(), n.look().ink, { width: Math.max(1, n.w), align: "center" })] : []),
          ...Array.from({ length: n.waits ?? 0 }, (_, i) => { const a = -0.9 + i * Math.min(0.62, 2 * Math.PI / n.waits); return circle({ x: n.w / 2 + Math.cos(a) * S * 0.375, y: S * 0.4 + Math.sin(a) * S * 0.375, r: Math.max(4, S * 0.0112), fill: "#ffd890", glow: { size: Math.max(14, S * 0.0286), color: AMBER, strength: 1 } }); })]);
        tell(n);
      },
    }, opts);
    const ball = n.add(shader({ width: S, height: S, code: ORB, values: { clock, phase, ripple, ...MOODS.idle } })); delete ball.values.speed;
    const show = () => { const { speed, ...v } = mine; Object.assign(ball.values, v, { phase, clock, ripple }); };
    // The phase is added up, so that a change of pace never jumps.
    motor(n, (d, v, dt) => { phase += d * mine.speed; clock += dt * v; if (ripple >= 0) { ripple += dt; if (ripple > 1 || !v) ripple = -1; } show(); }, opts);
    const { pulse } = n; own(n, { pulse() { ripple = 0; pulse(); } });
    return done(n);
  }

  // The sessions of a project as lines on a board of glass, each a step to the right of who started it.
  function board(opts = {}) {
    let at = -1, hot = -1;
    const R = 60, nested = () => {
      const all = n.items ?? [], seen = new Set(), out = [];
      const put = (p, step, up) => { if (seen.has(p)) return; seen.add(p); const i = out.push({ p, step, up }) - 1; for (const k of all) if (k.parent === p.name) put(k, step + 1, i); };
      // Those who started each other in a ring have no first one, and are shown all the same.
      for (const p of all) if (!all.some(q => q !== p && q.name === p.parent)) put(p, 0); for (const p of all) put(p, 0);
      return out;
    };
    const rowAt = p => { const k = by(n), i = Math.floor((p.y - 50 * k) / (R * k)); return within(n, p) && i >= 0 && i < (n.items?.length ?? 0) ? i : -1; };
    const choose = i => { const all = nested(); if (!all.length) return; at = clamp(i, 0, all.length - 1); n.draw(); opts.onChoose?.(all[at].p); };
    const n = part(["title", "items"], {
      uses: !!opts.onChoose, wide: () => 522 * by(n), tall: () => (72 + R * (n.items?.length ?? 0)) * by(n), port: side => [side > 0 ? n.w : 0, n.h / 2],
      move(p) { const i = p ? rowAt(p) : -1; if (i !== hot) { hot = i; n.draw(); } }, drop(p) { const i = rowAt(p); if (i >= 0) choose(i); },
      key(k) { const to = { ArrowUp: at - 1, ArrowDown: at + 1, Home: 0, End: n.items.length - 1, Enter: at, Space: at }[k]; if (to !== undefined) return choose(to), true; },
      draw() {
        const t = n.look(), k = by(n), size = 23 * k, less = small(20 * k), all = nested(), first = n.seen === undefined;
        dress(n, [n.title, n.items, n.w, n.h], () => [
          rect({ width: n.w, height: n.h, radius: t.radius * 2, fill: { type: "linear", x2: 0, y2: 1, stops: ["#1b0f33", "#0f081d"] }, stroke: rim(t), strokeWidth: 1.6, alpha: 0.9, glow: { size: 16, color: t.main, strength: 0.35 } }),
          words(22 * k, 14 * k, clean(n.title), 26 * k, t.ink, { fontWeight: 650 }), words(34 * k + textWidth(clean(n.title), 26 * k, 650), 17 * k, String(all.length), 23 * k, FAINT),
          ...all.flatMap(({ p, step, up }, i) => {
            const x = (22 + step * 30) * k, y = (60 + i * R) * k, s = p.state ?? "idle", quiet = s === "idle", name = clean(p.name), room = n.w - x - 54 * k, wide = Math.min(room, textWidth(name, size, 600)), used = x + 50 * k + wide, left = n.w - used - 18 * k;
            const is = sign(s, 12 * k, x, y + 3 * k); is.alpha = quiet ? 0.6 : 1;
            return [...(step ? [path({ d: "M" + [x - 18 * k, (94 + up * R) * k] + "V" + (y + 5 * k) + "q0," + 10 * k + " " + [10 * k, 10 * k] + "h" + 2 * k, stroke: "#5a4488", strokeWidth: 2 })] : []), is,
              words(x + 36 * k, y - 2 * k, name, size, quiet ? FAINT : waiting(s) ? AMBER : t.ink, { fontWeight: 600, width: Math.max(1, room), maxLines: 1 }),
              ...(left > 40 * k ? [words(used, y + k, quiet ? "rests" : waiting(s) && p.age !== undefined ? says(p.age) : clean(p.says), less, waiting(s) ? AMBER : quiet ? "#7a68a6" : t.dim, { width: left, maxLines: 1 })] : [])];
          }),
        ]);
        const i = hot >= 0 ? hot : at, on = i >= 0 && i < all.length;
        if (on) { Object.assign(light, { x: 8 * k, width: Math.max(1, n.w - 16 * k), height: 46 * k, radius: t.radius, fill: t.main }); glide(light, { y: (50 + i * R) * k }, first || !light.alpha); }
        glide(light, { alpha: !on ? 0 : i === at ? 0.24 : 0.13 }, first);
        Object.assign(ring, { x: -6, y: -6, width: n.w + 12, height: n.h + 12, radius: t.radius * 2 + 6, stroke: rim(t), glow: { size: 22, color: t.main, strength: 0.8 } }); glide(ring, { alpha: shows(n, "focus") ? 1 : 0 }, first);
      },
    }, opts);
    const light = n.add(rect({ alpha: 0 })), ring = n.add(rect({ alpha: 0, strokeWidth: 3 }));
    return done(n);
  }

  // The same as in apps/home/orb.glsl.js, which check/map.py compares.
  const ORB = `
float hash(vec3 p) { p = fract(p * 0.3183099 + 0.1); p *= 17.0; return fract(p.x * p.y * p.z * (p.x + p.y + p.z)); }
float noise(vec3 p) {
  vec3 i = floor(p), f = fract(p);
  f = f * f * (3.0 - 2.0 * f);
  return mix(mix(mix(hash(i), hash(i + vec3(1, 0, 0)), f.x), mix(hash(i + vec3(0, 1, 0)), hash(i + vec3(1, 1, 0)), f.x), f.y),
             mix(mix(hash(i + vec3(0, 0, 1)), hash(i + vec3(1, 0, 1)), f.x), mix(hash(i + vec3(0, 1, 1)), hash(i + vec3(1, 1, 1)), f.x), f.y), f.z);
}
float fbm(vec3 p) {
  float v = 0.0, a = 0.5;
  for (int i = 0; i < 4; i++) { v += a * noise(p); p = p * 2.03 + 7.1; a *= 0.5; }
  return v;
}
void mainImage(out vec4 fragColor, in vec2 fragCoord) {
  vec2 p = (fragCoord * 2.0 - iResolution.xy) / iResolution.y;
  p += shiver * 0.010 * vec2(sin(clock * 53.0), cos(clock * 67.0));
  float d = length(p), beat = pow(0.5 + 0.5 * sin(clock * 3.6), 3.0);
  vec2 way = p / max(d, 0.001);
  float R = 0.5 + breathe * 0.022 * sin(clock * 1.3) + pulse * 0.035 * beat;
  R += (0.012 + 0.02 * shiver) * (noise(vec3(way * 1.7, phase * 0.9)) - 0.5) + shiver * 0.02 * (noise(vec3(way * 9.0, clock * 6.0)) - 0.5);
  float q = d / R;
  vec3 base = vec3(r, g, b), other = vec3(r2, g2, b2), white = vec3(1.0, 0.96, 1.0);

  // A ball that turns, and whose middle is wound up further than its rim.
  float z = sqrt(max(0.0, 1.0 - q * q)), wind = turn * (1.0 - q) + phase * 0.5, turned = phase * 0.6;
  vec2 s = mat2(cos(wind), -sin(wind), sin(wind), cos(wind)) * p / R;
  vec3 v = vec3(s.x * cos(turned) + z * sin(turned), s.y, z * cos(turned) - s.x * sin(turned));
  float bend = fbm(v * 1.7 + vec3(0.0, phase * 0.35, 0.0));
  float f = fbm(v * 2.1 + bend * 2.4 - vec3(phase * 0.2));
  float vein = pow(1.0 - abs(2.0 * f - 1.0), 9.0);
  vec3 body = mix(base * 0.10, mix(base, other, smoothstep(0.35, 0.7, bend)), smoothstep(0.3, 0.75, f)) * (0.5 + 0.7 * z);
  body += mix(other, white, 0.45) * vein * (0.35 + 0.5 * z);
  body += base * pow(1.0 - z, 2.2) * 1.15 + mix(base, white, 0.6) * pow(1.0 - z, 7.0) * 0.7;
  body += white * 0.16 * exp(-7.0 * length(p / R - vec2(-0.36, 0.42)));
  body *= 1.0 + pulse * 0.5 * beat;

  // What is brighter than bright goes to white and keeps its hue: amber must not become yellow.
  float top = max(body.r, max(body.g, body.b));
  if (top > 1.0) body = mix(body / top, white, min(0.6, (top - 1.0) * 0.35));

  float inside = smoothstep(1.012, 0.985, q), out_ = max(d - R, 0.0);
  float flame = fbm(vec3(way * 1.8, phase * 0.5 - out_ * 2.0));
  float halo = (exp(-out_ * 15.0) * 0.55 + exp(-out_ * 5.0) * (0.12 + 0.75 * flame * flame)) * (1.0 + pulse * 0.6 * (beat - 0.4));
  halo *= smoothstep(1.0, 0.62, d);
  float wave = ripple < 0.0 ? 0.0 : exp(-pow((d - R - ripple * 0.5) * 26.0, 2.0)) * (1.0 - ripple) * smoothstep(1.0, 0.85, d) * 0.7;
  vec3 col = mix(mix(base, other, 0.35 * smoothstep(0.4, 0.7, flame)), body, inside);
  col = mix(col, mix(base, white, 0.6), wave);
  // A grain of half a step, or a faint light shows rings.
  float a = max(inside, halo) + wave * (1.0 - inside) + (hash(vec3(fragCoord, 1.0)) - 0.5) / 160.0 * (1.0 - inside) * step(0.004, halo);
  fragColor = vec4(min(col, 1.0), clamp(a, 0.0, 1.0));
}`;
  return { session, link, orb, board, mark, waits, counts };
})());
