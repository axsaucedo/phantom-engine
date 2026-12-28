# Towers

A tower defence game for e2d. Enemies walk along the road to the core. You place towers beside it. At 0 lives the game is lost, after wave 12 it is won. A game takes 8 to 16 minutes, or half of that at double speed.

There are three levels, and each opens when the one before is won. The Long Road has one road. Two Gates has two short ones at once. In The Spiral the enemies heal, unless they are cold.

    make towers

This is run from the root of the repository, and starts `tmp/target/release/e2d --rest 900 examples/towers/towers.js`. `--rest 900` is there because e2d rests after a minute without a hand, and a wave that somebody only watches can take longer.

`make towers A="--seed 7"` plays the same game again.

The game is saved at each wave in `Library/Caches/e2d-towers.json` in your home folder, or in the file after `--save`. The next start offers to go on from the beginning of the wave. A file that cannot be read is put aside with `.broken` at its end.

All of it works with the mouse: click a tower at the right, then a place on the map. Click a tower on the map to improve, aim or sell it.

| key | what it does |
|---|---|
| 1 2 3 4 | choose Spark, Nova, Frost or Lance |
| arrows, with shift 4 at a time | move on the map |
| Enter or Space | place a tower, or choose the one that stands there; the next three keys are for the chosen one |
| u, i | the two improvements |
| t | aim at the first, the strongest or the nearest |
| x | sell for 70 percent |
| n | send the next wave now, which gives coins for the time that is left |
| p, f | pause, double speed |
| Backspace | choose nothing, and go back from the table of results. In a name it deletes, and Escape ends it without one |
| m | the levels; the game waits |
| q | quit |

Worth knowing: weak hits bounce off shells and bosses, so a Spark needs Sharper for them. Frost makes every other tower better. A boss that arrives takes 5 lives.

At the end you write your name, and it stands in the table of the best 100 results, `b` on the first screen. The table scrolls by wheel, arrows, Page Up, Page Down, Home and End.

The rules are in `sim.js`, the picture of the map in `view.js`, the panel in `panel.js`, the hand and the clock in `towers.js`. What is saved is in `store.js`, the field for the name in `field.js`, the levels, the table and the question in `screens.js`. `bots.js` has two simulated players for the balance, which only the test loads. The checks, in about 30 seconds:

    tmp/target/release/e2d test examples/towers/towers.js --save tmp/save.json < examples/towers/towers.test
