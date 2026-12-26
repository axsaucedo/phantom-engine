// The components of ui.js and map.js to look at: each in all its states, standing still, one of each that lives, and the code that makes it.
load("ui.js");
load("../../lib/map.js");
const PAGES = {}, BLUE = "#00b0ff", PINK = "#ff5e87";
let page = "At a glance", rounds = 0;

// What a page is made of. The sizes of letters are three: the title, what one uses, and what is said about it.
const s = () => ui.theme.size, small = () => ({ size: Math.max(18, Math.round(s() * 0.8)) });
// Shown larger than one would use it, to be looked at.
const big = more => ({ size: Math.round(s() * 1.4), ...more });
const quiet = (words, more) => ui.label(words, { dim: true, style: small(), ...more });
const cell = (part, words, width) => ui.column([part, quiet(words)], { width, gap: 10 });
// The code steps back: no ground and no edge.
const code = (lines, width) => ui.column([ui.label("The code", { bold: true }), ui.label(lines, { mono: true, style: small() })], { width, pad: s() * 1.2, gap: s() });
// Parts in columns of one width, each with its word under it.
function grid(wide, n, cells, { align = 0, room = 1.5 } = {}) {
  const gap = Math.round(s() * 1.5), w = Math.floor((wide - gap * (n - 1)) / n), rows = [];
  for (let i = 0; i < cells.length; i += n) rows.push(ui.row(cells.slice(i, i + n).map(([part, words]) => cell(part, words, w)), { gap, align }));
  return ui.column(rows, { gap: Math.round(s() * room) });
}
const sheet = (says, parts) => [ui.column([ui.label(page, { bold: true, style: { size: Math.round(s() * 1.7) } }), quiet(says)], { gap: 6 }), ...parts];

const FRUIT = ["Apple", "Cherry", "Fig", "Lemon", "Mango", "Peach", "Pear", "Plum", "Quince"];
const CITIES = [{ city: "Berlin", people: "3.7 m" }, { city: "Lisbon", people: "0.5 m" }, { city: "Nairobi", people: "4.4 m" }, { city: "Kyoto", people: "1.5 m" }, { city: "Lima", people: "10 m" }];
const COLS = ["city", { name: "people", width: 90, align: "right" }];
const rows = n => Math.round(s() * 1.7) * n + 12, ask = (more = {}) => ({ title: "Leave this page?", text: "What you wrote is kept.", buttons: { Leave: null, Stay: null }, ...more });
const FILE = [{ text: "New", key: "n", does() {} }, { text: "Open", key: "o", does() {} }, "-", { text: "Close", key: "w", does() {} }];
const block = (words, more) => ui.panel([ui.label(words)], { pad: 12, ...more });

PAGES.Button = w => sheet("Does one thing. One on a page is the main one.", [
  grid(w, 5, [[ui.button("Save", { style: big(), show: "rest" }), "at rest"], [ui.button("Save", { style: big(), show: "hover" }), "pointer over it"], [ui.button("Save", { style: big(), show: "pressed" }), "pressed"], [ui.button("Save", { style: big(), show: "focus" }), "with the focus"], [ui.button("Save", { style: big(), show: "rest", off: true }), "not usable"],
    [ui.button("Save", { style: big(), show: "rest", main: true }), "the main one"], [ui.button("Save", { style: big(), show: "rest", chosen: true }), "chosen"], [ui.button("Save", { style: big(), show: "rest", key: "s" }), "with its key"], [ui.button("Remove", { show: "rest", style: big({ main: PINK }) }), "in its own colour"], [ui.button("Save it for all of us", { style: big(), show: "rest", width: 200 }), "a long text"]], { room: 2.6 }),
  pair(w, () => {
    const said = quiet("Not pressed yet"), one = ["Left", "Middle", "Right"].map(t => ui.button(t, { grow: 1, style: big(), chosen: t === "Left", does: b => one.forEach(o => { o.chosen = o === b; }) }));
    return [ui.row([ui.button("Press me", { id: "press", style: big(), main: true, does: () => { said.value = "Pressed " + ++rounds + (rounds > 1 ? " times" : " time"); } }), said], { align: 0.5 }), ui.row(one)];
  }, 'ui.button("Save", {\n  main: true,\n  key: "s",\n  does: () => save(),\n});')]);
PAGES["Text field"] = w => {
  const marked = ui.field({ style: big(), show: "focus", value: "Hanna Weiss" }); marked.all();
  return sheet("One line to write in, with a cursor, marking, undo and paste.", [
    grid(w, 4, [[ui.field({ style: big(), show: "rest", value: "Hanna Weiss" }), "at rest"], [ui.field({ style: big(), show: "hover", value: "Hanna Weiss" }), "pointer over it"], [ui.field({ style: big(), show: "focus", value: "Hanna Weiss" }), "with the focus"], [marked, "marked"],
      [ui.field({ style: big(), show: "rest", hint: "First name" }), "empty, with a hint"], [ui.field({ style: big(), show: "rest", off: true, value: "Hanna Weiss" }), "not usable"], [ui.field({ style: big(), show: "focus", value: "A name that is so long that it slides along in its field" }), "a long text"], [ui.field({ style: big(), show: "rest", value: "שירה לוי" }), "read to the left"]], { room: 2.6 }),
    pair(w, () => { const said = quiet("Nothing written yet"); return [ui.field({ id: "write", style: big(), label: "Your name", hint: "Write here", onChange: v => { said.value = v ? "Hello " + v : "Nothing written yet"; } }), said]; },
      'ui.field({\n  label: "Your name",\n  hint: "Write here",\n  onChange: v => greet(v),\n});')]);
};
PAGES.List = w => sheet("Rows to choose from. Only what is in sight is drawn, so it may be very long.", [
  grid(w, 4, [[{ show: "rest" }, "at rest"], [{ show: "hover" }, "pointer over a row"], [{ show: "focus" }, "with the focus"], [{ show: "rest", off: true }, "not usable"],
    [{ show: "rest", at: -1 }, "nothing chosen"], [{ show: "rest", items: FRUIT }, "more than fits"], [{ show: "rest", items: ["Pomegranate from the south side of the hill", "Apple", "Fig"] }, "a long text"], [{ show: "rest", items: [], empty: "No fruit yet" }, "empty"]]
    .map(([o, words]) => [ui.list({ items: FRUIT.slice(0, 3), at: 0, height: rows(3), ...o }), words])),
  pair(w, () => { const said = quiet("Double click or Enter takes one"); return [ui.list({ id: "fruit", items: FRUIT, at: 0, height: rows(s() > 24 ? 3 : 5), onSelect: f => { said.value = f + " is chosen"; }, onChoose: f => { said.value = f + " is taken"; } }), said]; },
    'ui.list({\n  items: ["Apple", "Cherry"],\n  onSelect: f => show(f),\n  onChoose: f => take(f),\n});')]);
PAGES.Table = w => sheet("A list with columns. What has no width shares what is left.", [
  grid(w, 3, [[{ show: "rest" }, "at rest"], [{ show: "hover" }, "pointer over a row"], [{ show: "focus" }, "with the focus"], [{ show: "rest", off: true }, "not usable"],
    [{ show: "rest", items: [{ city: "Llanfairpwllgwyngyllgogerychwyrndrobwll", people: "3,040" }, ...CITIES.slice(1, 3)] }, "a long text"], [{ show: "rest", items: [], empty: "No city yet" }, "empty"]]
    .map(([o, words]) => [ui.list({ columns: COLS, items: CITIES.slice(0, 3), at: 0, height: rows(4), ...o }), words])),
  pair(w, () => [ui.list({ id: "cities", columns: COLS, items: CITIES, at: 0, height: rows(s() > 24 ? 3 : 5) })], 'ui.list({\n  columns: ["city", {\n    name: "people", width: 90,\n    align: "right" }],\n  items: cities,\n});')]);
PAGES.Menu = w => sheet("Opens from a bar, from a button or at the pointer.", [
  grid(w, 3, [["rest", "the bar at rest"], ["hover", "pointer over it"], ["focus", "with the focus"]].map(([show, words]) => [ui.bar({ File: [], Edit: [], View: [] }, { show }), words])),
  grid(w, 4, [[ui.menu(FILE, { show: "rest" }), "at rest, with keys"], [ui.menu(FILE, { show: "hover" }), "pointer over an item"], [ui.menu([{ text: "Undo", key: "u", off: true }, { text: "Redo", key: "r", off: true }, "-", { text: "Copy it", does() {} }], { show: "rest" }), "some not usable"],
    [ui.menu([{ text: "Grid", chosen: true, does() {} }, { text: "Rulers", chosen: false, does() {} }, "-", { text: "Names", chosen: true, does() {} }], { show: "rest" }), "chosen or not"]]),
  pair(w, () => {
    const said = quiet("Nothing taken yet"), take = t => ({ text: t, does: () => { said.value = t + " is taken"; } });
    return [ui.bar({ File: [take("New"), take("Open")], Edit: [take("Undo"), take("Redo")] }, { style: big() }), ui.row([ui.button("Open a menu", { id: "open-menu", style: big(), does: b => ui.menu([take("First"), take("Second"), "-", take("Third")], b) }), said], { align: 0.5 })];
  }, 'ui.bar({\n  File: [{ text: "New", key: "n",\n    does: () => begin() }],\n});\nui.menu([items], button);')]);
PAGES.Dialog = w => sheet("Asks before all else. It has the hand and the keys until it is closed.", [
  grid(w, 3, [[{}, "a question"], [{ title: "Your name", text: "", body: [ui.field({ show: "focus", value: "Hanna" })], buttons: { Save: null, Cancel: null } }, "with a field"], [{ title: "Saved", text: "It is in your folder, beside what you wrote yesterday.", buttons: { Close: null } }, "a long text"]]
    .map(([o, words]) => [ui.dialog(ask({ show: "rest", width: Math.floor((w - 3 * s()) / 3), ...o })), words])),
  pair(w, () => { const said = quiet("Not asked yet"); return [ui.row([ui.button("Ask me", { id: "ask", style: big(), main: true, does: () => ui.dialog(ask({ buttons: { Leave: () => { said.value = "You left"; }, Stay: () => { said.value = "You stayed"; } } })) }), said], { align: 0.5 })]; },
    'ui.dialog({\n  title: "Leave this page?",\n  text: "What you wrote is kept.",\n  buttons: {\n    Leave: go, Stay: null },\n});')]);
PAGES["Panel and layout"] = w => sheet("Parts beside or below each other. What can be larger shares what is left.", [
  grid(w, 3, [[ui.row([block("One"), block("Two"), block("Three")]), "a row"], [ui.row([block("grow", { grow: 1 }), block("grow", { grow: 1 })]), "sharing the room"], [ui.row([block("Left"), ui.space({ height: 1 }), block("Right")]), "pushed apart by a space"],
    [ui.column([block("One"), block("Two")]), "a column"], [ui.panel([ui.label("Some words."), ui.button("Go", { show: "rest" })], { title: "A title" }), "a panel with a title"], [ui.panel([ui.row([block("In", { grow: 1 }), block("it", { grow: 1 })])], { title: "One in another" }), "panels in a panel"]], { room: 2 }),
  pair(w, () => {
    const side = block("Side", { width: 130 }), hide = ui.button("Hide the side", { id: "side", does: b => { side.visible = side.visible === false; b.value = side.visible ? "Hide the side" : "Show the side"; } });
    return [ui.row([side, block("What is left", { grow: 1 })]), hide];
  }, 'ui.row([\n  ui.panel([a], { width: 130 }),\n  ui.panel([b], { grow: 1 }),\n]);')]);
PAGES.Label = w => sheet("Words. In a column they wrap, in a row they end with three dots.", [
  grid(w, 4, [[ui.label("A plain label", { style: big() }), "plain"], [ui.label("A quiet label", { dim: true, style: big() }), "dim"], [ui.label("A loud label", { bold: true, style: big() }), "bold"], [ui.label("let x = 12;", { mono: true, style: big() }), "letters of one width"],
    [ui.label("A long text in a column goes on in the next line.", { style: big() }), "a long text in a column"], [ui.row([ui.label("A long text in a row ends where the room does", { style: big() })]), "a long text in a row"], [ui.label("Large", { style: { size: s() * 2.2 } }), "in its own size"], [ui.label("مرحبا שלום 👋🏽", { style: big() }), "all scripts"]], { room: 2 }),
  pair(w, () => { const l = ui.label("Say something else", { style: { size: s() * 2 } }); return [l, ui.field({ id: "say", hint: "Say something else", onChange: v => { l.value = v || "Say something else"; } })]; },
    'const l = ui.label("Hello", {\n  dim: true,\n});\nl.value = "Goodbye";')]);

const LOOKS = { main: { Purple: "#a870ff", Blue: BLUE, Pink: PINK, Lilac: "#d3a6ff" }, radius: { Square: 0, Soft: 10, Round: 23 }, size: { Small: 20, Normal: 24, Large: 28 } };
PAGES["The look"] = w => {
  const pick = (what, title, colour) => ui.column([quiet(title), ui.row(Object.entries(LOOKS[what]).map(([name, v]) => ui.button(name, { id: "look-" + name.toLowerCase(), grow: 1, chosen: ui.theme[what] === v, style: colour && { main: v }, does: () => { ui.theme[what] = v; build(true); } })), { gap: 10 })], { gap: 10 });
  return sheet("One place holds it all. A click here changes the whole gallery.", [
    grid3(w, [pick("main", "The main colour", true), pick("radius", "The corners"), pick("size", "The letters")]),
    ui.row([ui.panel([ui.field({ label: "Name", value: "Hanna Weiss" }), ui.row([ui.button("Save", { main: true }), ui.button("Cancel"), ui.button("Help", { key: "h" })])], { title: "A form", grow: 1 }), ui.list({ columns: COLS, items: CITIES, at: 1, height: rows(6), grow: 1 }), ui.menu(FILE, { show: "hover" })], { align: 0, gap: s() * 1.5 }),
    pair(w, () => [ui.label("Go on to another page and it looks the same there."), ui.button("As it was", { id: "as-it-was", does: () => { Object.assign(ui.theme, { main: "#a870ff", radius: 10, size: 24 }); build(true); } })], 'ui.theme.main = "' + ui.theme.main + '";\nui.theme.radius = ' + ui.theme.radius + ";\nui.theme.size = " + ui.theme.size + ";"),
  ]);
};
// The parts of a map. What is made up here is the work of nobody.
const STATES = { working: "it works", blocked: "waits for you", asking: "waits, and works on", error: "failed", done: "done", idle: "rests" }, KINDS = Object.keys(STATES);
const following = state => KINDS[(KINDS.indexOf(state) + 1) % KINDS.length], ages = state => state === "blocked" || state === "asking" ? 47 : undefined;
// A place to put parts by hand, whose light may shine over its edge.
const free = (width, height, parts, id) => { const n = ui.space({ width, height, ...(id && { id }) }); n.clip = false; n.add(...parts); return n; };
const SAID = { working: "Fits the wind by hour, round 7 of 20", blocked: "May I drop the old table carts_v1?", asking: "Which of the two shall I keep?", error: "The build ended with 3 errors", done: "All 38 checks pass", idle: "Old letters, found by a word" };
const both = (width, state, part = 0.34) => {
  const size = Math.floor(width * part), a = ui.session({ y: 58, width: size, name: "a", state: "working", size: "line" }), b = ui.session({ x: width - size, y: 4, width: size, name: "b", state, size: "line" });
  return free(width, 58 + a.h, [ui.link(a, b, { state }), a, b]);
};

PAGES.Session = w => {
  const cw = Math.floor((w - 4.5 * s()) / 4), one = (words, o) => [ui.session({ name: "wind", state: "working", says: SAID[o.state ?? "working"], age: ages(o.state), width: cw, show: "rest", ...o }), words];
  return sheet("One who works for you. The colour says how it stands, and only what waits for you is amber.", [
    grid(w, 4, [...KINDS.map(state => one(STATES[state], { state })), one("pointer over it", { show: "hover" }), one("with the focus", { show: "focus" }),
      one("chosen", { chosen: true }), one("with its helpers", { children: ["done", "working", "working", "idle"] }), one("a line", { size: "line" }), one("large, with all it says", { size: "large", state: "blocked", says: "May I drop the old table carts_v1?" })], { room: 1.2 }),
    pair(w, () => {
      const it = ui.session({ id: "one-session", name: "basket", state: "working", says: SAID.working, does: n => { const state = following(n.state); n.set({ state, says: SAID[state], age: ages(state) }); } });
      return [ui.row([it, quiet("Click it")], { align: 0.5 }), ui.row([ui.button("Let its light run", { id: "pulse", does: () => it.pulse() }), ui.button("Larger", { id: "larger", does: b => { it.size = it.size === "large" ? "card" : "large"; b.value = it.size === "large" ? "Smaller" : "Larger"; } })])];
    }, 'const a = ui.session({\n  name: "basket", state: "working",\n  says: "Reads", does: open });\na.state = "done";\na.pulse();'),
  ]);
};
PAGES.Link = w => sheet("Who started whom. It has the colour of what it leads to.", [
  grid(w, 3, KINDS.map(state => [both(Math.floor((w - 3 * s()) / 3), state), STATES[state]]), { room: 2 }),
  pair(w, inner => {
    const a = ui.session({ y: 90, width: 200, name: "shop", state: "working", size: "line" }), b = ui.session({ id: "held", x: inner - 200, y: 30, width: 200, name: "basket", state: "working", size: "line" }), l = ui.link(a, b, { state: "working" });
    b.draggable = true;
    const next = () => { b.state = l.state = following(l.state); l.pulse(); };
    return [free(inner, 160, [l, a, b], "table"), ui.row([ui.button("Another state", { id: "next", does: next }), ui.button("Let its lights run", { id: "pulse", does: () => l.pulse() }), quiet("Drag basket")], { align: 0.5 })];
  }, 'const l = ui.link(shop, basket, {\n  state: "working" });\ngroup.add(l, shop, basket);\nbasket.to({ x: 600 });\nl.pulse();')]);
PAGES.Orb = w => {
  const cw = Math.floor((w - 1.5 * 5 * s()) / 6);
  return sheet("The one that all others belong to. It stands still, and turns for a moment when something happens.", [
    grid(w, 6, KINDS.map(state => [ui.orb({ size: Math.floor(cw / 0.8), state }), STATES[state]])),
    pair(w, inner => {
      const o = ui.orb({ id: "the-orb", size: 360, width: inner, state: "working", says: "Reads what the parser has written", waits: 3 });
      return [o, ui.row([ui.button("Another mood", { id: "next", does: () => { o.state = following(o.state); o.pulse(); } }), ui.button("Let it turn", { id: "pulse", does: () => o.pulse() })])];
    }, 'const o = ui.orb({\n  state: "working",\n  says: "Reads what is new",\n  waits: 3,\n});\no.state = "done";\no.pulse();')]);
};
const SHOP = [{ name: "basket", state: "blocked", age: 47 }, { name: "checkout", state: "working", says: "Writes the last page", parent: "basket" }, { name: "stock", state: "idle" }];
PAGES.Board = w => sheet("A project, with its sessions as lines. A step to the right is one that the line above it started.", [
  grid(w, 3, [[{ title: "shop", items: SHOP }, "at rest"], [{ title: "parser", items: [{ name: "grammar", state: "asking", age: 6 }, { name: "errors", state: "error", says: "3 errors are left", parent: "grammar" }, { name: "notes", state: "done", says: "22 examples", parent: "errors" }] }, "one below the other"], [{ title: "atlas", items: [{ name: "a-name-that-is-longer-than-the-board", state: "working" }, { name: "tiles", state: "working", says: "Cuts the map in 4096 tiles, 60 of 100 are done" }], height: 252 }, "a long text"]]
    .map(([o, words]) => [ui.board({ width: Math.floor((w - 3 * s()) / 3), ...o }), words])),
  pair(w, inner => {
    const said = quiet("A click or the arrows choose a line"), it = ui.board({ id: "shop", width: inner, title: "shop", items: SHOP, onChoose: p => { said.value = p.name + " is chosen"; } });
    return [it, ui.row([ui.button("Another state", { id: "next", does: () => { it.items = it.items.map((p, i) => i === 1 ? { ...p, state: following(p.state), says: SAID[following(p.state)], age: ages(following(p.state)) } : p); } }), said], { align: 0.5 })];
  }, 'ui.board({ title: "shop", items: [\n  { name: "basket", state: "blocked",\n    age: 47 },\n  { name: "checkout",\n    state: "working",\n    parent: "basket" },\n], onChoose: p => open(p) });')]);
PAGES["Mark and age"] = w => sheet("The sign of a state, and how long somebody has waited for you.", [
  grid(w, 6, KINDS.map(state => [ui.mark(state, { size: s() * 2 }), STATES[state]])),
  grid(w, 6, [[0, "less than a minute"], [6, "minutes"], [132, "hours"], [2900, "days"], ["since noon", "in your words"]].map(([age, words]) => [ui.waits(age), words])),
  pair(w, () => {
    const it = ui.mark("working", { id: "the-mark", size: s() * 3 }), age = ui.waits(58);
    return [ui.row([it, ui.button("Another state", { id: "next", does: () => { it.state = following(it.state); } })], { align: 0.5 }), ui.row([age, ui.button("A minute later", { id: "later", does: () => { age.age++; } })], { align: 0.5 })];
  }, 'const m = ui.mark("working");\nm.state = "done";\n\nconst w = ui.waits(58);\nw.age = 59;')]);
PAGES.Counts = w => sheet("How many stand how, in one row. What nobody is in is left out.", [
  grid(w, 2, [[{ blocked: 4, asking: 1, error: 1, done: 4, working: 12, idle: 4 }, "all there are"], [{ working: 3, idle: 1 }, "nobody waits"], [{ blocked: 1 }, "only one"], [{ blocked: 128, working: 1024 }, "very many"]].map(([n, words]) => [ui.counts(n, { style: { size: Math.round(s() * 1.15) } }), words]), { room: 2 }),
  pair(w, () => {
    const it = ui.counts({ blocked: 1, done: 2, working: 5 }, { id: "the-counts", style: big() }), more = (k, d) => { it.value = { ...it.value, [k]: (it.value[k] ?? 0) + d }; };
    return [it, ui.row([ui.button("One more waits", { id: "next", does: () => more("blocked", 1) }), ui.button("One is done", { id: "ends", does: () => { if (it.value.working) { more("working", -1); more("done", 1); } } })])];
  }, 'const c = ui.counts({\n  blocked: 1, working: 5 });\nc.value = { blocked: 2, working: 4 };')]);

// Who, where from the left and from above, how, and who started it.
const TEAM = [["phantom", 0, 1.5, "working", null, "Reads what the parser has written and prepares the next brief"], ["shop", 1, 0.5, "working", "phantom", "Counts what is left in stock"], ["parser", 1, 2.5, "done", "phantom", "All 312 cases pass"],
  ["basket", 2, 0, "blocked", "shop", "May I drop the old table?"], ["checkout", 2, 1, "working", "shop", "Writes the last page"], ["lexer", 2, 2, "error", "parser", "The build ended with 3 errors"], ["printer", 2, 3, "asking", "parser", "Which of the two shall I keep?"], ["archive", 1, 3.5, "idle", "phantom", "Old letters, found by a word"]];
PAGES["A map"] = w => {
  const wide = [Math.floor(w * 0.24), Math.floor(w * 0.29), Math.floor(w * 0.29)], x = [0, Math.floor(w * 0.355), w - wide[2]], all = {}, links = [], from = 44, pitch = 116, H = from + 3.5 * pitch + 100;
  const count = () => { const n = {}; for (const a of Object.values(all)) if (a.name !== "phantom") n[a.state] = (n[a.state] ?? 0) + 1; return n; };
  for (const [name, col, row, state, up, words] of TEAM) {
    const lead = !up, a = all[name] = ui.session({ id: "map-" + name, name, state, says: words, age: ages(state), size: lead ? "large" : "card", width: wide[col], onChoose: a => { a.pulse(); for (const l of links) if (l.ends.includes(a)) l.pulse(); }, does: a => news(a) });
    a.x = x[col]; a.y = from + row * pitch + 44 - a.h / 2;
    if (up) { const l = ui.link(all[up], a, { state }); Object.defineProperty(l, "ends", { value: [all[up], a] }); links.push(l); }
  }
  const counts = ui.counts(count(), { id: "map-counts" }); let turn = 3;
  // Something has happened to one of them: its card and its link tell it, and then all rests.
  function news(a) { const state = following(a.state), l = links.find(l => l.ends[1] === a); a.set({ state, says: SAID[state], age: ages(state) }); a.pulse(); if (l) { l.state = state; l.pulse(); } counts.value = count(); }
  const go = ui.button("Something happens", { id: "news", main: true, does: () => { news(all[TEAM[1 + turn++ % 7][0]]); } });
  return sheet("The parts together. A click chooses a session, and a second one changes it.", [
    ui.column([ui.row([counts, ui.space({ height: 1 }), go], { align: 0.5 }), free(w, H, [...links, ...Object.values(all)])], { gap: 0 }),
    ui.label('const shop = ui.session({ name: "shop", state: "working", x: 20, y: 90 });\nconst basket = ui.session({ name: "basket", state: "blocked", age: 47, x: 500, y: 40 });\nstage.add(ui.link(shop, basket, { state: "blocked" }), shop, basket);', { mono: true, style: small() }),
  ]);
};
PAGES["At a glance"] = w => {
  const gap = s(), cw = Math.floor((w - 3 * gap) / 4), inner = cw - 2.5 * ui.theme.gap, card = (name, parts) => {
    const n = ui.panel(parts, { title: name, width: cw });
    n.on("click", () => turn(name)); return n;
  };
  const line = cards => ui.row(cards, { gap });
  return sheet("Everything there is. A click on a card opens its page.", [ui.column([
    line([card("Button", [ui.row([ui.button("Save", { show: "rest", main: true }), ui.button("Help", { show: "rest", key: "h" })]), ui.row([ui.button("Left", { show: "rest", chosen: true, grow: 1 }), ui.button("Right", { show: "rest", grow: 1 })])]),
      card("Text field", [ui.field({ show: "focus", value: "Hanna Weiss" }), ui.field({ show: "rest", hint: "Find a name" })]), card("Label", [ui.label("A plain label"), ui.label("A quiet one", { dim: true }), ui.label("A loud one", { bold: true })]),
      card("Session", [ui.session({ show: "rest", width: inner, name: "basket", state: "blocked", age: 47, says: SAID.blocked })])]),
    line([card("List", [ui.list({ show: "rest", items: FRUIT, at: 1, height: rows(4) })]), card("Table", [ui.list({ show: "rest", columns: COLS, items: CITIES, at: 0, height: rows(4) })]), card("Menu", [ui.menu(FILE.slice(0, 2).concat(FILE.slice(3)), { show: "hover" })]),
      card("Link", [both(inner, "asking", 0.44)])]),
    line([card("Dialog", [ui.dialog(ask({ show: "rest", width: inner }))]), card("Panel and layout", [ui.row([block("Side", { width: 80 }), ui.column([block("Top", { grow: 1 }), block("The rest", { grow: 1 })], { grow: 1, gap: 10 })], { gap: 10 })]),
      card("The look", [ui.row(Object.entries(LOOKS.main).slice(1, 3).map(([name, main]) => ui.button(name, { show: "rest", main: true, grow: 1, style: { main } }))), ui.row([0, 10, 23].map(radius => ui.button("Aa", { show: "rest", grow: 1, style: { radius } })))]),
      card("Counts", [ui.counts({ blocked: 4, done: 2, working: 5 }), ui.counts({ error: 1, idle: 3 }), ui.waits(132)])]),
  ], { gap })]);
};
const grid3 = (w, parts) => { const gap = s() * 1.5; return ui.row(parts.map(p => ui.column([p], { width: Math.floor((w - 2 * gap) / 3) })), { gap, align: 0 }); };
// What lives at the left, and the code of it at the right.
function pair(w, live, lines) {
  const gap = s() * 1.5, width = Math.floor((w - gap) / 2);
  return ui.row([ui.column([ui.panel(live(Math.floor(width - 2.4 * s())), { title: "Try it", grow: 1, gap: s(), pad: s() * 1.2 })], { width }), code(lines, width)], { gap, align: 0 });
}

const GROUPS = { "For applications": ["At a glance", "Button", "Text field", "List", "Table", "Menu", "Dialog", "Panel and layout", "Label", "The look"], "For maps": ["Session", "Link", "Orb", "Board", "Mark and age", "Counts", "A map"] }, names = Object.values(GROUPS).flat();
const sides = Object.values(GROUPS).map((items, i) => ui.list({ id: ["pages", "map-pages"][i], items, at: i ? -1 : 0, onSelect: turn, style: { size: 22 } })), all = ui.row([], { pad: 32, gap: 40, align: 0 });
function turn(name) { ui.focus(null); for (const l of sides) l.at = l.items.indexOf(name); if (name !== page) { page = name; build(); } }
const step = d => turn(names[Math.max(0, Math.min(names.length - 1, names.indexOf(page) + d))]);
// A thin line of the neon between the two, from edge to edge of the page.
function edge() {
  const line = rect({ y: 6, width: 2, fill: { type: "linear", x2: 0, y2: 1, stops: [BLUE, PINK, "#a870ff", BLUE] }, alpha: 0.5 }), room = ui.space({ width: 2, onSize: (w, h) => { line.height = h - 12; } });
  room.add(line); return room;
}
// Made anew for each page and each size of the pane, since the widths are worked out here.
function build(still) {
  // All of it is larger in a larger pane, as a page that is held nearer.
  ui.theme.zoom = Math.max(1, Math.min(2, screen.width / 1600, screen.height / 990));
  const left = Math.round(s() * 10.5), room = Math.floor(screen.width / ui.theme.zoom) - 64 - 82 - left, w = room;
  const view = ui.column(PAGES[page](w), { width: w, gap: Math.round(s() * 1.4) });
  all.show(ui.column([ui.label("Components", { bold: true }), ...sides.map((l, i) => ui.column([quiet(Object.keys(GROUPS)[i]), ui.column([l], { height: 37 * l.items.length + 12 })], { gap: 6 })), quiet("Arrows or a click go on.\nq ends.")], { width: left }), edge(), view);
  if (!still) { view.alpha = 0; view.to({ alpha: 1 }, 200); }
}
ui.keys({ q: () => quit(), ArrowDown: () => step(1), ArrowUp: () => step(-1) });
ui.app(all);
build(true);
on("resize", () => build(true));
