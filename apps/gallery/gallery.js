// The components of ui.js to look at: each in all its states, standing still, one of each that lives, and the code that makes it.
load("ui.js");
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
PAGES["At a glance"] = w => {
  const gap = s(), cw = Math.floor((w - 2 * gap) / 3), card = (name, parts) => {
    const n = ui.panel(parts, { title: name, width: cw });
    n.on("click", () => { side.at = names.indexOf(name); turn(name); }); return n;
  };
  const line = cards => ui.row(cards, { gap });
  return sheet("Everything there is. A click on a card opens its page.", [ui.column([
    line([card("Button", [ui.row([ui.button("Save", { show: "rest", main: true }), ui.button("Cancel", { show: "rest" }), ui.button("Help", { show: "rest", key: "h" })]), ui.row([ui.button("Left", { show: "rest", chosen: true, grow: 1 }), ui.button("Right", { show: "rest", grow: 1 })])]),
      card("Text field", [ui.field({ show: "focus", value: "Hanna Weiss" }), ui.field({ show: "rest", hint: "Find a name" })]), card("Label", [ui.label("A plain label"), ui.label("A quiet one, for what matters less", { dim: true }), ui.label("A loud one", { bold: true })])]),
    line([card("List", [ui.list({ show: "rest", items: FRUIT, at: 1 })]), card("Table", [ui.list({ show: "rest", columns: COLS, items: CITIES, at: 0 })]), card("Menu", [ui.menu(FILE.slice(0, 2).concat(FILE.slice(3)), { show: "hover" })])]),
    line([card("Dialog", [ui.dialog(ask({ show: "rest", width: cw - 2.5 * ui.theme.gap }))]), card("Panel and layout", [ui.row([block("Side", { width: 90 }), ui.column([block("Top", { grow: 1 }), block("What is left", { grow: 1 })], { grow: 1, gap: 10 })], { gap: 10 })]),
      card("The look", [ui.row(Object.entries(LOOKS.main).slice(0, 3).map(([name, main]) => ui.button(name, { show: "rest", main: true, grow: 1, style: { main } }))), ui.row([0, 10, 23].map(radius => ui.button("Aa", { show: "rest", grow: 1, style: { radius } })))])]),
  ], { gap })]);
};
const grid3 = (w, parts) => { const gap = s() * 1.5; return ui.row(parts.map(p => ui.column([p], { width: Math.floor((w - 2 * gap) / 3) })), { gap, align: 0 }); };
// What lives at the left, and the code of it at the right.
function pair(w, live, lines) {
  const gap = s() * 1.5, width = Math.floor((w - gap) / 2);
  return ui.row([ui.column([ui.panel(live(), { title: "Try it", grow: 1, gap: s(), pad: s() * 1.2 })], { width }), code(lines, width)], { gap, align: 0 });
}

const names = ["At a glance", "Button", "Text field", "List", "Table", "Menu", "Dialog", "Panel and layout", "Label", "The look"];
const side = ui.list({ id: "pages", items: names, at: 0, onSelect: turn }), all = ui.row([], { pad: 32, gap: 40, align: 0 });
function turn(name) { ui.focus(null); if (name !== page) { page = name; build(); } }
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
  all.show(ui.column([ui.label("Components", { bold: true }), ui.column([side], { height: rows(names.length) }), quiet("Arrows or a click go on.\nq ends.")], { width: left }), edge(), view);
  if (!still) { view.alpha = 0; view.to({ alpha: 1 }, 200); }
}
ui.keys({ q: () => quit(), ArrowDown: () => side.key("ArrowDown"), ArrowUp: () => side.key("ArrowUp") });
ui.app(all);
build(true);
on("resize", () => build(true));
