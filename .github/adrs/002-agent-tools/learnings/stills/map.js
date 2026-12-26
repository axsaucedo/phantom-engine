// Still 1, the map: the early map of agents, from left to right by who started whom.
load("look.js");
const COL = [34, 424, 848, 1272], WIDE = [290, 374, 374, 374], CH = 88;
// Each leaf has a line of its own, and a parent stands in the middle of what it started. The families that wait longest are above.
const first = p => Math.min(p.is === "blocked" ? p.waiting_since : Infinity, ...p.kids.map(first));
let lane = 0; const top = 212, leaves = p => p.kids.length ? p.kids.reduce((s, k) => s + leaves(k), 0) : 1, pitch = (H - top - 30) / leaves(phantom);
function put(p, depth) { p.depth = depth; const kids = [...p.kids].sort((a, b) => first(a) - first(b)); if (!kids.length) p.y = top + pitch * (lane++ + 0.5); else { kids.forEach(k => put(k, depth + 1)); p.y = (kids[0].y + kids.at(-1).y) / 2; } }
put(phantom, 0);
const under = stage.add(group({})), over = stage.add(group({}));
words(stage, 34, 40, list.length + " agents", 42, INK, { fontWeight: 700 }); counts(300, 52);
let x = 34; words(stage, x, 112, "Waiting for you", 28, AMBER, { fontWeight: 600 }); x += textWidth("Waiting for you", 28, 600) + 26;
for (const p of waits) { words(stage, x, 114, p.pane, 26, INK, { fontWeight: 600 }); x += textWidth(p.pane, 26, 600) + 10; words(stage, x, 114, age(p), 26, AMBER); x += textWidth(age(p), 26) + 28; }
for (const p of all) for (const k of p.kids) thread(under, [COL[p.depth] + WIDE[p.depth], p.y], [COL[k.depth], k.y], k);
for (const p of list) glass(over, p, COL[p.depth], p.y - CH / 2, WIDE[p.depth], CH);
glass(over, { ...phantom, is: "working" }, COL[0], phantom.y - 78, WIDE[0], 156, { size: 32, small: 22, lines: 3 });
