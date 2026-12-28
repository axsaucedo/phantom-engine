// Two simulated players, to see whether the balance is right. A test loads this file, the game never does.
const cells = () => { const c = []; for (let y = 0; y < ROWS; y++) for (let x = 0; x < COLS; x++) if (free(x, y)) c.push([x, y]); return c; };
const seen = (x, y, r) => { let n = 0; for (const road of ROADS) for (let d = 1; d < road.long; d += 0.25) { const p = along(d, road); if (Math.hypot(p.x - x, p.y - y) <= r) n++; } return n; };

// Puts any tower anywhere and never improves one.
function careless(roll) {
  const kinds = Object.keys(TOWERS);
  let want = kinds[Math.floor(roll() * 4)];
  return () => {
    if (g.coins < TOWERS[want].price) return;
    const open = cells(), [x, y] = open[Math.floor(roll() * open.length)];
    place(want, x, y); want = kinds[Math.floor(roll() * 4)];
  };
}
// Follows a list, and puts each tower where it sees the most of the road.
function thoughtful() {
  const list = ["spark", "frost", "lance", "nova", "frost+1", "spark+1", "nova+1", "lance+1", "frost+0", "nova+0", "lance+0", "lance", "lance+1", "nova", "nova+1", "spark", "spark+1", "frost", "frost+1", "lance+0", "nova+0", "spark+0", "lance", "lance+1", "lance+0", "nova", "nova+1", "nova+0", "frost+0", "lance", "lance+1", "lance+0", "nova", "nova+1", "nova+0"];
  return () => {
    if (!list.length || g.over) return;
    const [kind, up] = list[0].split("+");
    if (up !== undefined) { const t = g.towers.find(t => t.kind === kind && !t.has.includes(+up)); if (!t || improve(t, +up)) list.shift(); return; }
    if (g.coins < TOWERS[kind].price) return;
    let best = null, most = -1;
    for (const [x, y] of cells()) { const n = seen(x, y, TOWERS[kind].range); if (n > most) { most = n; best = [x, y]; } }
    const t = place(kind, ...best); if (kind === "lance") t.aim = "strongest"; list.shift();
  };
}
function playOut(seed, who, level = 0) {
  begin(seed, level);
  const think = who === "careless" ? careless(chance(seed + 99)) : thoughtful(), log = [];
  for (let i = 0; i < 60 * 1500 && !g.over; i++) {
    if (i % 30 === 0) { think(); if (i === 300) call(); }
    const w = g.wave; step(); g.news.length = 0;
    if (g.wave !== w) log.push(g.lives);
  }
  return { who, seed, level, over: g.over, wave: g.wave, lives: g.lives, coins: g.coins, seconds: Math.round(g.t), towers: g.towers.length, livesAtWave: log.join(" ") };
}
