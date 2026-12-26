// What outlives the pane: the best of each level, the table of names, and the game that is under way.
const saveAt = args.indexOf("--save");
let SAVE = saveAt >= 0 && args[saveAt + 1] ? args[saveAt + 1] : (env("HOME") || ".") + "/Library/Caches/e2d-towers.json";
let kept = { best: [], scores: [], name: "", game: null }, wrote = "", cannot = "";

const whole = (n, least, most) => Number.isInteger(n) && n >= least && n <= most;
const plainWords = s => String(s).replace(/[\p{Cc}\p{Cs}\p{Zl}\p{Zp}]/gu, "");
// The file can be old, cut short or changed by hand: whatever does not make sense is left out, and the rest is used.
function sound(d) {
  const list = a => Array.isArray(a) ? a.filter(x => x && typeof x === "object") : [], result = r => whole(r.wave, 0, WAVES) && whole(r.lives, 0, 20);
  const o = d.game, fits = o && typeof o === "object" && whole(o.level, 0, LEVELS.length - 1) && whole(o.wave, 0, WAVES - 1) && whole(o.lives, 1, 20)
    && whole(o.coins, 0, 1e9) && whole(o.dice, 0, 2 ** 32) && whole(o.seed, 0, 2 ** 53) && whole(o.killed, 0, 1e6) && Number.isFinite(o.t) && o.t >= 0;
  return {
    best: LEVELS.map((_, i) => { const b = Array.isArray(d.best) && d.best[i]; return b && result(b) ? { wave: b.wave, lives: b.lives, won: !!b.won } : null; }),
    scores: list(d.scores).filter(r => result(r) && typeof r.name === "string" && whole(r.level, 0, LEVELS.length - 1)).map(r => ({ name: plainWords(r.name).slice(0, 200), level: r.level, wave: r.wave, lives: r.lives, won: !!r.won, date: typeof r.date === "string" ? plainWords(r.date).slice(0, 10) : "" })).sort(ranks).slice(0, 100),
    name: typeof d.name === "string" ? plainWords(d.name).slice(0, 200) : "",
    game: fits ? { ...o, towers: list(o.towers) } : null,
  };
}
// The higher level, then the later wave, then more lives.
const ranks = (a, b) => b.level - a.level || b.won - a.won || b.wave - a.wave || b.lives - a.lives;

function readKept() {
  let words;
  try { words = readText(SAVE); } catch { return; }
  try { kept = sound(JSON.parse(words)); }
  catch { try { writeText(SAVE + ".broken", words); } catch {} }
}
function store() {
  const now = JSON.stringify(kept);
  if (now === wrote) return;
  try { writeText(SAVE, now); wrote = now; cannot = ""; } catch { cannot = "This game cannot be saved in " + SAVE; }
}
// A wave that is under way is played again from its beginning.
function keep() {
  if (g.over) {
    if (!g.counted) {
      g.counted = true;
      const now = { level: g.level, wave: g.wave, lives: g.lives, won: g.over === "won" }, was = kept.best[g.level];
      if (!was || ranks({ ...was, level: g.level }, now) > 0) kept.best[g.level] = { wave: now.wave, lives: now.lives, won: now.won };
    }
    kept.game = null;
  } else if (g.queue.length || g.foes.length) kept.game = g.start;
  else kept.game = begun() ? snap() : null;
  store();
}
function restore(o) {
  begin(o.seed, o.level);
  Object.assign(g, { dice: o.dice, t: o.t, lives: o.lives, wave: o.wave, killed: o.killed, wait: o.wave ? Math.max(5, Math.min(15, Number(o.wait) || 0)) : null });
  g.coins = Infinity;
  for (const t of o.towers) {
    const n = Object.hasOwn(TOWERS, t.kind) && Number.isInteger(t.x) && Number.isInteger(t.y) && place(t.kind, t.x, t.y);
    if (!n) continue;
    for (const i of [0, 1]) if (Array.isArray(t.has) && t.has.includes(i)) improve(n, i);
    if (AIMS.includes(t.aim)) n.aim = t.aim;
  }
  g.coins = o.coins; g.news.length = 0;
}
