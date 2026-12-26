# Towers

A tower defence game for e2d. Enemies walk along the road to the core. You place towers beside it. At 0 lives the game is lost, after wave 12 it is won. A game takes about a quarter of an hour, or half of that at double speed.

    tmp/target/release/e2d apps/towers/towers.js

Add `--seed 7` at the end to play the same game again.

All of it works with the mouse: click a tower at the right, then a place on the map. Click a tower on the map to improve, aim or sell it.

| key | what it does |
|---|---|
| 1 2 3 4 | choose Spark, Nova, Frost or Lance |
| arrows, with shift 4 at a time | move on the map |
| Enter or Space | place a tower, or choose the one that stands there |
| u, i | the two improvements |
| t | aim at the first, the strongest or the nearest |
| x | sell for 70 percent |
| n | send the next wave now, which gives coins for the time that is left |
| p, f | pause, double speed |
| Escape | choose nothing |
| r | play again, when it is over |
| q | quit |

Worth knowing: weak hits bounce off shells and bosses, so a Spark needs Sharper for them. Frost makes every other tower better. A boss that arrives takes 5 lives.

e2d stops the picture when no hand has moved for a minute. The game then pauses, and `p` goes on.

The rules are in `sim.js`, the picture of the map in `view.js`, the panel in `panel.js`, the hand and the clock in `towers.js`. `bots.js` has two simulated players for the balance, which only the test loads. The checks, in about 20 seconds:

    tmp/target/release/e2d test apps/towers/towers.js --seed 3 < apps/towers/towers.test
