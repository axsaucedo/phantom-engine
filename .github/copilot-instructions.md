# Working in phantom-engine

`e2d` is a 2D engine for a terminal pane: one program in Rust that draws scenes with Skia, and applications that are one JavaScript file each, or a program in any language that prints its scene as JSON. The repository is called phantom-engine, and the program, the crate and the skill are called `e2d`.

## Architecture

- `adrs/` is the current architecture and the single source of truth. Read `adrs/README.md` first.
- A change that alters a decision updates its file in `adrs/` in the same change, and the commit or pull request names the file and the decision.
- If `adrs/` disagrees with the code, the code wins: fix the file in the same change.
- `.github/adrs/` is the design record of how it came to be. It is history: read it for the reasons, and do not keep it current.

## Commands

Run everything through `make`, which lists the targets. `make build` makes `tmp/target/release/e2d`. Run `make lint` and `make test` before a commit, or `make test C=NAME` for the checks of what you touched. The checks are timed, so do not run them at low priority or beside a build. To see a scene without a pane, use `e2d look app.js` and `e2d test app.js`.

## Rules

- **Keep it simple.** The simplest thing that works: no frameworks, no abstractions for a future nobody asked for. Fewer files and fewer lines win.
- **The engine stays general.** It knows shapes, text, light and motion. A card, a button or a graph is JavaScript in `lib/`, never a node of the engine.
- **`docs/PAGE.md` is the interface.** A change to what a script can say changes that page in the same change, since the program prints it and authors read nothing else.
- **Checks come before features.** A check drives the real program from outside, fails before the feature and passes after. Say at its top where each expected answer comes from: a real program run live, recorded data, a specification, or only our own rule.
- **Never weaken, skip or delete a check to make it pass.**
- **What only a person can judge.** Whether it looks right and whether dragging feels right cannot be checked by a machine. Give the exact command to see it, and do not claim it.
- **Rest is a feature.** What moves all the time costs the terminal a quarter of a core. Nothing is drawn when nothing changes, and `expect rest` holds in the test of every application.
- **The look.** Neon on very dark purple: purple `#a870ff`, blue `#00b0ff`, hot pink `#ff5e87`, ink `#f1eaff`, on `#0d0718`. Amber, green and red mean waiting, done and failed and nothing else. Things move in 200 ms, fast and then settling.
- **Data.** Test data is invented. Never put real sessions, paths or names of a person into the repository. A test works on a copy of its data, since tests change files.
- **Never change directory** in a script or a make target. Use paths from `$(CURDIR)`, `git -C`, `cargo --manifest-path`.
- **Temporary files** go in `./tmp`, which git ignores.
- **Dependencies.** A new crate needs a reason in `adrs/engine.md`. `skia-safe` stays pinned to one version.
- **Commits.** Small, one logical change each, with a conventional subject (`feat:`, `fix:`, `test:`, `refactor:`, `docs:`, `build:`, `chore:`) and a body that says why and how it was verified.
- **Writing.** Short plain sentences, present tense, straight quotes, no emojis, no em-dashes, no hard-wrapped Markdown. Code comments say why, not what.

## Agent instruction files

`.github/copilot-instructions.md` is the one real file. `CLAUDE.md` and `AGENTS.md` at the root are symlinks to it. Only ever edit the real file.
