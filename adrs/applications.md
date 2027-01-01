# Applications and components

Scope: `docs/PAGE.md`, `lib/`, `apps/`, `examples/`, `skills/`

## One page is the whole interface

[docs/PAGE.md](../docs/PAGE.md) says all that a scene can do, and is all that an author reads. The program carries it and prints it with `e2d page`. A change to what a script can say changes that page in the same change. `skills/e2d/SKILL.md` tells an agent when to take e2d, how to work and what has to be true before it says that it is done.

## Components are JavaScript on top, and the engine knows nothing of them

| File | What it has | How to use it |
|---|---|---|
| `lib/ui.js` | button, field, list, menu, bar, panel, row, column, dialog, and a layout that follows the pane | [lib/ui.md](../lib/ui.md) |
| `lib/map.js` | the parts of a map of sessions: session, link, mark, counts | [lib/map.md](../lib/map.md) |

Buttons, fields, lists, menus and dialogs stay as they are, and nothing is added to them until an application uses it.

`load("ui.js")` finds them when no such file lies beside the script. `make gallery` shows every component in all its states.

## The look

Neon on very dark purple: purple `#a870ff`, blue `#00b0ff`, hot pink `#ff5e87`, ink `#f1eaff`, on `#0d0718`. Amber, green and red mean waiting, done and failed, and nothing else. Things move in 200 ms, fast and then settling. What moves all the time costs the terminal, so only what works may turn, and everything else moves once and rests.

## Six applications, each built to strain the engine from another side

| Application | Written as | Where its facts come from | Start |
|---|---|---|---|
| dashboard | a script, all of it components | asks `ph ls --json` every two seconds, or `--data FILE` | `make dashboard` |
| timeline | a script | `sessions.py` reads the session files of Claude Code under `~/.claude/projects`, and never writes there | `make timeline` |
| disk | a script | `scan.py` runs the scanner `phootprint`, or reads a saved export in the format of ncdu | `make disk A=FOLDER` |
| monitor | a Python program behind `e2d run` | runs make itself and listens to it | `make monitor` |
| towers | several scripts | its own rules in `sim.js`, and a saved game in `~/Library/Caches` | `make towers` |
| snake | a script and a shader | its own rules, a kept game in `~/Library/Caches`, and `ph ls --json` for who waits | `make snake` |

- dashboard needs ph, the terminal multiplexer for agent sessions, for live facts, and snake says who waits if it runs there. Every application but monitor also takes a made list or export, which is what the tests and the films use.
- dashboard and snake are in `apps/`, since people have them open beside their work. The other four are in `examples/`. They are kept, since each strains the engine from another side, and their checks run when the engine or the libraries change.
- dashboard is also a plugin of ph, so that it is the map beside the phantom after one yes and names no path of a clone. `make plugin` puts it, its `plugin.conf` and the built `e2d` into a small repository in `tmp/`, which `ph plugins add` takes, so the yes covers the program too. Rejected: `e2d` on the `PATH`, which the yes would not cover; and the built program in this repository.
- Each application has a README with all of its keys, and a `.test` file that `e2d test` runs.
- An application only reads what it shows. dashboard and snake change nothing in ph but the pane in front, when asked.
- The data in `apps/dashboard/data`, `sample.json` and `made.json` is invented. Real data of a person never goes into the repository.

## Known and left

- In timeline a question for permission does not show as waiting.
- monitor does not heed a `SHELL` that is set for a pattern of targets, or in a makefile that a step calls.
