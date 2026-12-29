# Changes

What is another way than before, for whoever built something on e2d. The newest is on top. There are no versions yet.

## 28 December 2026: tidied up

**Gone from what a script or a program can say:**

| Gone | In its place |
|---|---|
| `exec("git", "status")` | `await run("git", "status")`. The picture goes on meanwhile |
| `stage.soft = true` | `--half` before the file: `e2d --half app.js` |
| `--neon` | nothing. It wrote a column of letters for one shader of one terminal |
| `{"measure": [...]}` of a program that prints its scene | nothing. A script has `textWidth` and `textHeight` |

**Gone from the library:**

- `load("widgets.js")`: `ui.js` has panels, rows, columns and buttons, and `map.js` has sessions and links. [lib/ui.md](lib/ui.md) and [lib/map.md](lib/map.md) say how.
- `ui.orb`, `ui.board` and `ui.waits` of `map.js`, with nothing in their place. `ui.session`, `ui.link`, `ui.counts` and `ui.mark` stay. A link joins two sessions only.

**At another place:** disk, timeline, monitor and towers are examples now, in `examples/` and not in `apps/`. `make disk`, `make timeline`, `make monitor` and `make towers` start them as before.

**Another picture:** a canvas draws its corners as a browser does, so they are sharp. For round ones set `ctx.lineJoin = "round"`.

**Gone from make:** `spike`, `spike-app`, `spike-play`, `spike-skia` and `spike-measure`. Those trials belong to the design record.
