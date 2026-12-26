// Still 3, the orb as the source: it stands at the edge where the talk is, and light goes from it to all that it started.
load("look.js");
const S = 1560, ox = -40, oy = H * 0.5, R = S * 0.243;
const under = stage.add(group({})); orb(ox, oy, S, 5.2);
const over = stage.add(group({})), X = [560, 1140], WX = [500, 506];
const first = p => Math.min(p.is === "blocked" ? p.waiting_since : Infinity, ...p.kids.map(first));
// Who waits is a large card with its question, and the others are slim. So the eye finds them by size and by light.
const high = p => p.is === "blocked" ? 134 : p.is === "error" ? 104 : p.is === "idle" ? 48 : 84, flat = p => p.kids.flatMap(k => [k, ...flat(k)]);
const tops = [...phantom.kids].sort((a, b) => first(a) - first(b)), G = 15;
const need = tops.map(p => { const k = flat(p); return Math.max(high(p), k.reduce((s, q) => s + high(q) + G, -G)); }), sum = need.reduce((a, b) => a + b, 0), space = Math.max(18, (H - 70 - sum) / (tops.length - 1));
let y = Math.max(34, (H - sum - space * (tops.length - 1)) / 2);
tops.forEach((p, i) => {
  const kids = flat(p), mid = y + need[i] / 2; p.y = mid; let at = mid - kids.reduce((s, q) => s + high(q) + G, -G) / 2;
  for (const k of kids) { k.y = at + high(k) / 2; at += high(k) + G; thread(under, [X[0] + WX[0], mid], [X[1], k.y], k); }
  const a = Math.atan2(mid - oy, X[0] - ox) * 1.25; thread(under, [ox + Math.cos(a) * R * 1.02, oy + Math.sin(a) * R * 1.02], [X[0], mid], p, 0.42);
  y += need[i] + space;
});
for (const p of list) glass(over, p, X[p.parent === phantom.pane ? 0 : 1], p.y - high(p) / 2, WX[0], high(p), { size: p.is === "blocked" ? 29 : 24, small: p.is === "blocked" ? 22 : 20, lines: p.is === "idle" ? 0 : p.is === "blocked" ? 2 : 1 });
words(stage, 34, 40, "phantom", 40, INK, { fontWeight: 700 });
words(stage, 34, 98, phantom.says, 25, DIM, { width: 430, maxLines: 4 });
words(stage, 34, 246, waits.length + " wait for you", 34, AMBER, { fontWeight: 650 }); words(stage, 34, 294, "the longest " + age(waits[0]), 25, DIM);
