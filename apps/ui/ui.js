// All components of the library ui.js in one place: a small address book. How to use them: lib/ui.md
load("ui.js");
const NAMES = ["Hanna Weiss", "Omar Haddad", "שירה לוי", "Ines Duarte", "Tomás Prado", "ليلى منصور", "Jun Ito", "Freya Lund"], TEAMS = ["Design", "Engine", "Tools"];
let people = Array.from({ length: 60 }, (_, i) => ({ name: NAMES[i % 8] + (i < 8 ? "" : " " + (1 + Math.floor(i / 8))), team: TEAMS[i % 3], days: (i * 7) % 31 })), sorted = false;

const table = ui.list({ id: "people", items: people, at: 0, empty: "Nobody of that name", columns: [{ name: "name" }, { name: "team", width: 130 }, { name: "days", width: 70, align: "right" }], onSelect: show, onChoose: rename });
const find = ui.field({ id: "find", hint: "Find a name", onChange: refresh });
const name = ui.field({ id: "name", label: "Name", onChange: v => { if (table.value) { table.value.name = v; table.items = table.items; } } });
const teams = TEAMS.map(t => ui.button(t, { id: t, grow: 1, does: () => { if (table.value) { table.value.team = t; table.items = table.items; show(table.value); } } }));
const remove = ui.button("Remove", { id: "remove", key: "Delete", does: ask, style: { main: "#ff5e87" } });
const said = ui.label("Double click or Enter renames.", { id: "said", dim: true, style: { size: 20 } });

function show(p) { name.value = p?.name ?? ""; teams.forEach(b => { b.chosen = b.value === p?.team; b.off = !p; }); name.off = remove.off = !p; }
function refresh() {
  const q = find.value.toLowerCase(), all = people.filter(p => p.name.toLowerCase().includes(q));
  table.items = sorted ? all.sort((a, b) => a.name.localeCompare(b.name)) : all;
  show(table.value);
}
function add() {
  const who = ui.field({ id: "who", label: "Name", hint: "First and last name" });
  ui.dialog({ title: "Add somebody", body: [who], buttons: { Add: () => { if (!who.value.trim()) return false; people = [{ name: who.value, team: "Tools", days: 0 }, ...people]; find.value = ""; refresh(); table.at = 0; show(table.value); said.value = who.value + " is there now."; }, Cancel: null } });
}
function rename(p) { ui.focus(name); name.all(); }
function ask() {
  const p = table.value;
  ui.dialog({ title: "Remove " + p.name + "?", text: "This cannot be undone.", buttons: { Remove: () => { people = people.filter(o => o !== p); refresh(); said.value = p.name + " is gone."; }, Keep: null } });
}
const sort = () => { sorted = !sorted; refresh(); };
// One value of the theme, and all follows.
const BLUE = "#00b0ff", purple = ui.theme.main, blue = () => { ui.theme.main = ui.theme.main === BLUE ? purple : BLUE; ui.layout(); };

ui.app(ui.column([
  ui.bar({ File: [{ text: "Add somebody", key: "a", does: add }, { text: "Print", off: true, does() {} }, "-", { text: "Quit", key: "q", does: () => quit() }],
    View: () => [{ text: "Sort by name", key: "s", chosen: sorted, does: sort }, { text: "In blue", key: "b", chosen: ui.theme.main === BLUE, does: blue }, "-", { text: "Show the first", key: "Home", does: () => { table.at = 0; show(table.value); } }] }, { id: "bar" }),
  ui.row([
    ui.column([ui.row([find, ui.button("Add", { id: "add", key: "a", main: true, does: add })]), table]),
    ui.panel([name, ui.row(teams), said, ui.space(), ui.row([remove, ui.button("More", { id: "more", does: b => ui.menu([{ text: "Sort by name", chosen: sorted, does: sort }, "-", { text: "Add somebody", does: add }], b) })])], { title: "Card", width: 460 }),
  ], { grow: 1 }),
], { pad: 20 }));
show(table.value);
