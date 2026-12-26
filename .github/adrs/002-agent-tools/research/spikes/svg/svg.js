// svg("<svg viewBox=...>...</svg>") gives a group whose parts are nodes of ours: find("arm").to({ rotation: 20 }, 300). A trial for the research.
function svg(source) {
  const paints = {}, bad = s => { throw new Error("svg: " + s); };
  const list = s => (s ?? "").trim().split(/[\s,]+/).filter(Boolean).map(Number), part = s => s === undefined ? undefined : /%$/.test(s) ? parseFloat(s) / 100 : Number(s);
  const root = { tag: "root", at: {}, kids: [] }, open = [root];
  for (const m of source.replace(/<!--[^]*?-->|<\?[^]*?\?>|<!DOCTYPE[^>]*>/g, "").matchAll(/<(\/?)([\w:-]+)((?:\s+[\w:-]+\s*=\s*(?:"[^"]*"|'[^']*'))*)\s*(\/?)>|([^<]+)|</g)) {
    if (m[5] !== undefined) { open.at(-1).kids.push(m[5]); continue; }
    if (!m[2]) bad("this is no tag: " + source.slice(m.index, m.index + 60));
    if (m[1]) { if (open.at(-1).tag !== m[2]) bad("</" + m[2] + "> ends <" + open.at(-1).tag + ">"); open.pop(); continue; }
    const at = {}; for (const a of m[3].matchAll(/([\w:-]+)\s*=\s*(?:"([^"]*)"|'([^']*)')/g)) at[a[1]] = a[2] ?? a[3];
    for (const s of (at.style ?? "").split(";")) { const [k, v] = s.split(":"); if (v) at[k.trim()] = v.trim(); } delete at.style;
    const n = { tag: m[2], at, kids: [] }; open.at(-1).kids.push(n); if (!m[4]) open.push(n);
  }
  if (open.length > 1) bad("<" + open.at(-1).tag + "> has no end");
  const top = root.kids.find(k => k.tag === "svg") ?? bad("there is no <svg>");
  const walk = (n, f) => { if (n.tag) { f(n); n.kids.forEach(k => walk(k, f)); } };
  walk(top, n => {
    if (!/^(linear|radial)Gradient$/.test(n.tag)) return;
    if (n.at.gradientUnits === "userSpaceOnUse" || n.at.gradientTransform || n.at.href) bad(n.tag + " " + n.at.id + ": only parts of the box of the shape (0 to 1) are known");
    const stops = n.kids.filter(k => k.tag === "stop").map(s => [part(s.at.offset ?? "0"), clear(s.at["stop-color"] ?? "#000", s.at["stop-opacity"])]);
    paints[n.at.id] = n.tag[0] === "l" ? { type: "linear", x1: part(n.at.x1) ?? 0, y1: part(n.at.y1) ?? 0, x2: part(n.at.x2) ?? 1, y2: part(n.at.y2) ?? 0, stops } : { type: "radial", cx: part(n.at.cx) ?? 0.5, cy: part(n.at.cy) ?? 0.5, r: part(n.at.r) ?? 0.5, stops };
  });
  function clear(c, a) { if (a === undefined || Number(a) === 1) return c; const h = c.replace(/^#(.)(.)(.)$/, "#$1$1$2$2$3$3"); if (!/^#[\da-f]{6}$/i.test(h)) bad("a colour with an opacity is written as #rrggbb, and not " + c); return h + Math.round(a * 255).toString(16).padStart(2, "0"); }
  const paint = (c, a) => { const u = /^url\(['"]?#(.+?)['"]?\)/.exec(c); return u ? paints[u[1]] ?? bad("there is no gradient " + u[1]) : clear(c, a); };
  const PASS = ["fill", "stroke", "stroke-width", "stroke-dasharray", "font-size", "font-weight", "font-family", "text-anchor", "fill-opacity", "stroke-opacity"];
  const KNOWN = new Set([...PASS, "id", "x", "y", "width", "height", "rx", "ry", "r", "cx", "cy", "x1", "y1", "x2", "y2", "points", "d", "transform", "transform-origin", "opacity", "glow", "xmlns", "viewBox", "stroke-linecap", "stroke-linejoin", "xml:space", "dominant-baseline"]);
  function make(n, had) {
    if (!n.tag) return [];
    if (["defs", "title", "desc", "linearGradient", "radialGradient"].includes(n.tag)) return [];
    const { at } = n, s = { ...had }; for (const k of PASS) if (at[k] !== undefined) s[k] = at[k];
    for (const k in at) if (!KNOWN.has(k)) bad("<" + n.tag + "> has " + k + ", which is not known. Known are: " + [...KNOWN].join(" "));
    const num = k => at[k] === undefined ? 0 : Number(at[k]), o = {}; if (at.id) o.id = at.id; if (at.opacity !== undefined) o.alpha = Number(at.opacity); if (at.glow) o.glow = Number(at.glow);
    const look = () => { const w = {}, f = s.fill ?? "#000"; if (f !== "none") w.fill = paint(f, s["fill-opacity"]); if (s.stroke && s.stroke !== "none") { w.stroke = paint(s.stroke, s["stroke-opacity"]); w.strokeWidth = Number(s["stroke-width"] ?? 1); if (s["stroke-dasharray"] && s["stroke-dasharray"] !== "none") { const d = list(s["stroke-dasharray"]); w.dash = [d[0], d[1] ?? d[0]]; } } return w; };
    let node;
    // A box turns and grows about its middle, as a circle does.
    if (n.tag === "g" || n.tag === "svg") node = group(o, n.kids.flatMap(k => make(k, s)));
    else if (n.tag === "rect") { const w = num("width"), h = num("height"); node = rect({ ...o, ...look(), x: num("x") + w / 2, y: num("y") + h / 2, pivot: [w / 2, h / 2], width: w, height: h, radius: Number(at.rx ?? at.ry ?? 0) }); }
    else if (n.tag === "circle") node = circle({ ...o, ...look(), x: num("cx"), y: num("cy"), r: num("r") });
    else if (n.tag === "ellipse") node = ellipse({ ...o, ...look(), x: num("cx"), y: num("cy"), rx: num("rx"), ry: num("ry") });
    else if (n.tag === "line") node = line({ ...o, ...look(), x1: num("x1"), y1: num("y1"), x2: num("x2"), y2: num("y2") });
    else if (n.tag === "polyline" || n.tag === "polygon") { const p = list(at.points); node = (n.tag === "polygon" ? polygon : polyline)({ ...o, ...look(), points: p.flatMap((v, i) => i % 2 ? [] : [[v, p[i + 1]]]) }); }
    else if (n.tag === "path") node = path({ ...o, ...look(), d: at.d ?? "" });
    else if (n.tag === "text") {
      const size = parseFloat(s["font-size"] ?? 16), say = n.kids.map(k => k.tag ? bad("<text> holds only words, and not <" + k.tag + ">") : k).join("").replace(/\s+/g, " ").trim().replace(/&lt;/g, "<").replace(/&gt;/g, ">").replace(/&amp;/g, "&");
      const weight = { bold: 700, normal: 400 }[s["font-weight"]] ?? Number(s["font-weight"] ?? 400), middle = /middle|central/.test(at["dominant-baseline"] ?? "");
      node = text({ ...o, ...look(), text: say, x: num("x"), y: num("y") - (middle ? 0.65 : 0.98) * size, fontSize: size, fontWeight: weight, align: { middle: "center", end: "right" }[s["text-anchor"]] ?? "left", ...(/mono/.test(s["font-family"] ?? "") ? { fontFamily: "mono" } : {}) });
    } else bad("<" + n.tag + "> is not known");
    if (at["transform-origin"]) { const [x, y] = list(at["transform-origin"].replace(/px/g, "")); if (n.tag === "rect") node.pivot = [x - num("x"), y - num("y")]; else node.pivot = [x - (node.x ?? 0), y - (node.y ?? 0)]; node.x = x; node.y = y; }
    // Each turn or move that is written stays in a group round the node, so that the node itself starts at its own zero.
    for (const t of [...(at.transform ?? "").matchAll(/(\w+)\s*\(([^)]*)\)/g)].reverse()) {
      const v = list(t[2]);
      if (t[1] === "translate") node = group({ x: v[0], y: v[1] ?? 0 }, [node]);
      else if (t[1] === "scale") node = group({ scale: [v[0], v[1] ?? v[0]] }, [node]);
      else if (t[1] === "rotate") node = group({ rotation: v[0], ...(v.length > 1 ? { x: v[1], y: v[2], pivot: [v[1], v[2]] } : {}) }, [node]);
      else bad(t[1] + "() in a transform is not known: translate, rotate and scale are");
    }
    return [node];
  }
  return make(top, {})[0];
}
