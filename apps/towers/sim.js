// The rules alone, without a picture: the view and the simulated players both drive this.
const COLS = 20, ROWS = 14, WAVES = 12, STEP = 1 / 60;

// Distances in tiles, times in seconds. Blue and purple is yours, pink is theirs.
const TOWERS = {
  spark: { name: "Spark", price: 50, color: "#00b0ff", range: 2.6, hurt: 7, every: 0.28, speed: 13, says: "quick, weak hits",
    better: [{ name: "Faster", price: 45, says: "fires half again as fast", every: 0.19 }, { name: "Sharper", price: 60, says: "hits twice as hard", hurt: 14 }] },
  nova: { name: "Nova", price: 90, color: "#6f7dff", range: 2.4, hurt: 20, every: 1.1, speed: 7, area: 1.1, says: "hits all in a circle",
    better: [{ name: "Wider", price: 60, says: "a much larger circle", area: 1.7 }, { name: "Heavier", price: 85, says: "hits twice as hard", hurt: 40 }] },
  frost: { name: "Frost", price: 70, color: "#8fe3ff", range: 2.5, hurt: 3, every: 0.9, speed: 9, area: 0.9, slow: 0.45, says: "slows what it hits",
    better: [{ name: "Colder", price: 50, says: "slows far more", slow: 0.65 }, { name: "Brittle", price: 70, says: "the slowed take 40% more", brittle: true }] },
  lance: { name: "Lance", price: 130, color: "#c08aff", range: 5.5, hurt: 65, every: 2.2, says: "far and hard, but slow",
    better: [{ name: "Piercing", price: 90, says: "hits all in its line", pierce: true }, { name: "Stronger", price: 120, says: "hits twice as hard", hurt: 130 }] },
};
const FOES = {
  plain: { name: "drifter", many: "drifters", hp: 42, speed: 1.5, coins: 5, r: 0.24, color: "#ff5e87" },
  quick: { name: "dart", many: "darts", says: "fast", hp: 30, speed: 2.7, coins: 5, r: 0.22, color: "#ff8fd0" },
  mite: { name: "mite", many: "mites", hp: 13, speed: 1.9, coins: 2, r: 0.14, color: "#ffb3c7" },
  shell: { name: "shell", many: "shells", says: "weak hits bounce off", hp: 90, speed: 1.15, coins: 11, r: 0.3, armour: 6, color: "#d76bff" },
  boss: { name: "BOSS", many: "BOSSES", says: "takes 5 lives", hp: 850, speed: 0.85, coins: 90, r: 0.5, armour: 3, takes: 5, color: "#ff3fd0" },
};
// Each level has roads of its own, and one thing that makes it another game.
const LEVELS = [
  { name: "The Long Road", says: "One road that winds. Learn the towers here.", coins: 200, grow: [1.3, 1.11],
    roads: [[[-1, 2], [5, 2], [5, 6], [1, 6], [1, 11], [9, 11], [9, 2], [14, 2], [14, 7], [12, 7], [12, 11], [17, 11], [17, 4]]],
    plan: [[["plain", 8]], [["plain", 13]], [["plain", 6], ["quick", 9]], [["mite", 26]], [["plain", 9], ["shell", 7]], [["quick", 16], ["boss", 1]],
      [["mite", 38], ["quick", 16]], [["shell", 15]], [["plain", 18], ["quick", 24]], [["mite", 34], ["quick", 8], ["boss", 1]], [["shell", 16], ["quick", 24]], [["mite", 44], ["shell", 12], ["boss", 1]]] },
  { name: "Two Gates", says: "Two short roads at once. Guard both, or the middle.", coins: 300, grow: [1.185, 1.145],
    roads: [[[-1, 2], [3, 2], [3, 5], [8, 5], [8, 2], [13, 2], [13, 7], [17, 7]], [[-1, 11], [4, 11], [4, 8], [9, 8], [9, 11], [17, 11], [17, 7]]],
    plan: [[["plain", 8]], [["plain", 14]], [["quick", 12]], [["mite", 30]], [["plain", 12], ["shell", 4]], [["quick", 16], ["shell", 3]],
      [["mite", 44]], [["shell", 12], ["plain", 8]], [["quick", 30]], [["mite", 40], ["boss", 1]], [["shell", 16], ["quick", 16]], [["mite", 40], ["shell", 10], ["boss", 1]]] },
  { name: "The Spiral", says: "They heal, unless they are cold.", coins: 220, grow: [1.25, 1.16], heal: 0.05,
    roads: [[[-1, 1], [18, 1], [18, 12], [2, 12], [2, 4], [15, 4], [15, 8], [8, 8]]],
    plan: [[["plain", 9]], [["quick", 10]], [["plain", 16]], [["shell", 5]], [["mite", 36]], [["plain", 10], ["boss", 1]],
      [["quick", 26]], [["shell", 14]], [["mite", 46], ["quick", 12]], [["shell", 10], ["boss", 1]], [["plain", 24], ["quick", 24]], [["shell", 14], ["mite", 40], ["boss", 1]]] },
];
const GAP = { plain: 0.9, quick: 0.65, mite: 0.28, shell: 1.4, boss: 6 };
const AIMS = ["first", "strongest", "nearest"];

let L, ROADS, CORE;
const taken = new Set();
function useLevel(i) {
  L = LEVELS[i];
  ROADS = L.roads.map(bends => {
    const legs = bends.slice(1).map(([x, y], i) => { const [a, b] = bends[i]; return { x: a, y: b, dx: Math.sign(x - a), dy: Math.sign(y - b), long: Math.abs(x - a) + Math.abs(y - b) }; });
    return { bends, legs, long: legs.reduce((n, l) => n + l.long, 0) };
  });
  CORE = L.roads[0][L.roads[0].length - 1];
  taken.clear();
  for (const r of ROADS) for (let d = 0; d <= r.long; d++) { const p = along(d, r); taken.add(p.x + "," + p.y); }
  for (let y = -1; y < 2; y++) for (let x = -1; x < 2; x++) taken.add((CORE[0] + x) + "," + (CORE[1] + y));
}
function along(d, r) {
  for (const l of r.legs) { if (d <= l.long || l === r.legs[r.legs.length - 1]) return { x: l.x + l.dx * d, y: l.y + l.dy * d, dx: l.dx, dy: l.dy }; d -= l.long; }
}

// One throw of the dice, and where the dice stand after it: a saved game goes on with the same chance.
function thrown(a) {
  a = (a + 0x6d2b79f5) >>> 0;
  let t = Math.imul(a ^ (a >>> 15), 1 | a); t = (t + Math.imul(t ^ (t >>> 7), 61 | t)) ^ t;
  return [a, ((t ^ (t >>> 14)) >>> 0) / 4294967296];
}
function chance(seed) { let a = seed >>> 0, n; return () => { [a, n] = thrown(a); return n; }; }
const roll = () => { const [a, n] = thrown(g.dice); g.dice = a; return n; };

let g;
function begin(seed, level = 0) {
  useLevel(level);
  g = { seed, level, dice: seed >>> 0, t: 0, coins: L.coins, lives: 20, wave: 0, wait: null, over: null, foes: [], towers: [], shots: [], queue: [], news: [], next: 1, killed: 0 };
}
const tell = (what, more) => g.news.push({ what, ...more });
const free = (x, y) => x >= 0 && y >= 0 && x < COLS && y < ROWS && !taken.has(x + "," + y) && !g.towers.some(t => t.x === x && t.y === y);

function place(kind, x, y) {
  const k = TOWERS[kind];
  if (g.over || !free(x, y) || g.coins < k.price) return null;
  g.coins -= k.price;
  const { name, price, color, says, better, ...can } = k;
  const t = { id: "t" + g.next++, kind, x, y, ...can, spent: price, has: [], aim: "first", rest: 0, turn: -90, kick: 0 };
  g.towers.push(t); tell("placed", { x, y, color });
  return t;
}
function improve(t, i) {
  const b = TOWERS[t.kind].better[i];
  if (g.over || t.has.includes(i) || g.coins < b.price) return false;
  const { name, price, says, ...can } = b;
  g.coins -= price; t.spent += price; t.has.push(i); Object.assign(t, can);
  tell("placed", { x: t.x, y: t.y, color: TOWERS[t.kind].color });
  return true;
}
const worth = t => Math.floor(t.spent * 0.7);
function sell(t) {
  if (g.over || !g.towers.includes(t)) return;
  g.coins += worth(t); g.towers.splice(g.towers.indexOf(t), 1);
  tell("sold", { x: t.x, y: t.y, coins: worth(t) });
}

const snap = () => ({ level: g.level, seed: g.seed, dice: g.dice, t: g.t, coins: g.coins, lives: g.lives, wave: g.wave, wait: g.wait, killed: g.killed, towers: g.towers.map(({ kind, x, y, has, aim }) => ({ kind, x, y, has: [...has], aim })) });
const early = () => g.wave ? Math.ceil(g.wait ?? 15) : 0;
const cleared = () => 20 + 5 * g.wave;
const callable = () => !g.over && !g.queue.length && g.wave < WAVES;
function call() {
  if (!callable()) return false;
  // Foes on the road cannot be saved, so a wave called on top of another begins where that one began.
  if (!g.foes.length) g.start = snap();
  // Who calls before the wave is cleared gets the coins for clearing it now: an early call has to be worth it.
  if (g.wave && g.wait === null) g.coins += cleared();
  g.coins += early(); g.wait = null;
  // Kinds overlap, so that a wave is not one kind after the other.
  L.plan[g.wave].forEach(([kind, n], i) => { let s = i * 4; for (let j = 0; j < n; j++) { g.queue.push({ kind, at: g.t + s }); s += GAP[kind] * (0.8 + 0.4 * roll()); } });
  g.queue.sort((a, b) => a.at - b.at);
  g.wave++; tell("wave", { n: g.wave });
  return true;
}
// Steep up to wave 8, where a player without a plan falls, and gentler from there.
const tough = w => L.grow[0] ** Math.min(w - 1, 7) * L.grow[1] ** Math.max(0, w - 8);
function spawn(kind) {
  const f = FOES[kind], hp = Math.round(f.hp * tough(g.wave));
  g.foes.push({ id: g.next++, kind, d: 0.5, side: (roll() - 0.5) * 0.36, hp, max: hp, slow: 0, cold: 0, brittle: false, flash: 0, road: ROADS[g.next % ROADS.length], x: -9, y: -9 });
}

function hit(e, hurt, from) {
  if (e.hp <= 0) return;
  const armour = FOES[e.kind].armour || 0;
  let n = Math.max(hurt - armour, hurt * 0.1);
  if (e.brittle && e.cold > 0) n *= 1.4;
  e.hp -= n; e.flash = 1;
  tell(hurt <= armour * 1.5 ? "bounce" : "hit", { x: e.x, y: e.y, color: TOWERS[from].color });
  if (e.hp <= 0) { g.coins += FOES[e.kind].coins; g.killed++; tell("burst", { x: e.x, y: e.y, kind: e.kind }); }
}
function land(s) {
  const near = s.area ? g.foes.filter(e => Math.hypot(e.x - s.x, e.y - s.y) <= s.area) : [s.to];
  if (s.area) tell("ring", { x: s.x, y: s.y, r: s.area, color: TOWERS[s.from].color });
  for (const e of near) {
    // A boss is too heavy to be slowed as much as the others.
    if (s.slow) { e.slow = Math.max(e.cold > 0 ? e.slow : 0, e.kind === "boss" ? s.slow / 2 : s.slow); e.cold = 1.8; e.brittle = e.brittle || !!s.brittle; }
    hit(e, s.hurt, s.from);
  }
}
function aimAt(t) {
  let best = null, most = -Infinity;
  for (const e of g.foes) {
    const far = Math.hypot(e.x - t.x, e.y - t.y);
    if (far > t.range || e.hp <= 0) continue;
    const score = t.aim === "first" ? e.d - e.road.long : t.aim === "strongest" ? e.hp : -far;
    if (score > most) { most = score; best = e; }
  }
  return best;
}
function fire(t, e) {
  t.rest = t.every; t.kick = 1; t.turn = Math.atan2(e.y - t.y, e.x - t.x) * 180 / Math.PI;
  if (t.speed) { g.shots.push({ from: t.kind, x: t.x, y: t.y, to: e, tx: e.x, ty: e.y, speed: t.speed, hurt: t.hurt, area: t.area, slow: t.slow, brittle: t.brittle }); return; }
  const a = t.turn * Math.PI / 180, ux = Math.cos(a), uy = Math.sin(a), long = t.pierce ? t.range : Math.hypot(e.x - t.x, e.y - t.y);
  tell("ray", { x: t.x, y: t.y, x2: t.x + ux * long, y2: t.y + uy * long, color: TOWERS[t.kind].color });
  for (const o of t.pierce ? g.foes.slice() : [e]) {
    const px = o.x - t.x, py = o.y - t.y, on = px * ux + py * uy;
    if (o === e || (on > 0 && on < long && Math.abs(px * uy - py * ux) < 0.4)) hit(o, t.hurt, t.kind);
  }
}

function step(dt = STEP) {
  if (g.over) return;
  g.t += dt;
  while (g.queue.length && g.queue[0].at <= g.t) spawn(g.queue.shift().kind);
  for (const e of g.foes) {
    e.cold -= dt; e.flash = Math.max(0, e.flash - dt * 6);
    if (e.cold <= 0) { e.slow = 0; e.brittle = false; }
    if (L.heal && e.cold <= 0) e.hp = Math.min(e.max, e.hp + e.max * L.heal * dt);
    e.d += FOES[e.kind].speed * (1 - e.slow) * dt;
    const p = along(e.d, e.road); e.x = p.x - p.dy * e.side; e.y = p.y + p.dx * e.side; e.dx = p.dx; e.dy = p.dy;
    if (e.d >= e.road.long) { e.hp = 0; g.lives = Math.max(0, g.lives - (FOES[e.kind].takes || 1)); tell("core", { x: e.x, y: e.y }); }
  }
  for (const t of g.towers) {
    t.rest -= dt; t.kick = Math.max(0, t.kick - dt * 6);
    if (t.rest <= 0) { const e = aimAt(t); if (e) fire(t, e); }
  }
  for (const s of g.shots) {
    if (s.to.hp > 0) { s.tx = s.to.x; s.ty = s.to.y; }
    const dx = s.tx - s.x, dy = s.ty - s.y, far = Math.hypot(dx, dy), go = s.speed * dt;
    if (far <= go) { s.x = s.tx; s.y = s.ty; s.done = true; land(s); } else { s.x += dx / far * go; s.y += dy / far * go; s.dx = dx / far; s.dy = dy / far; }
  }
  g.shots = g.shots.filter(s => !s.done);
  g.foes = g.foes.filter(e => e.hp > 0);
  if (g.lives <= 0) { g.over = "lost"; tell("over"); return; }
  if (g.wave && !g.queue.length && !g.foes.length && g.wait === null) {
    g.coins += cleared(); tell("clear", { n: g.wave });
    if (g.wave === WAVES) { g.over = "won"; tell("over"); return; }
    g.wait = 15;
  }
  if (g.wait !== null && (g.wait -= dt) <= 0) { g.wait = 0; call(); }
}
