# The gaps of the engine

Branch `gaps`, worktree `.github/worktrees/gaps`. Session `e2d-gaps`. Brief: `~/.ph/phantom/briefs/night-27.md`.

**2026-12-27, 19:45 UTC: it is built, and partly checked.** The owner confirmed the night's list. All builds and tests are stopped, since the load of the Mac reached 242, and go on only when the phantom names this session.

| Check | Engine of main | Engine of this branch |
|---|---|---|
| `glide` | 3 fail | all 5 pass |
| `links` | fails | all 10 pass |
| `world` | 17 fail | 18 pass, 2 fail by a mistake in the check, mended and not run again |
| `lines` | fails | 33 pass, 1 fails: a word longer than a line. Not explained yet |
| `pieces` | fails | 27 pass, 5 fail, most likely by the scale of the picture in the check, mended and not run again |
| `names` | no proof yet | no proof yet: the check itself was wrong, mended and not run again |

`make lint` and `make test` have not run. The two faults of the skill draft are `names` and `glide`.

## What there is

| Gap | What a script has now | Check |
|---|---|---|
| A `pointer` of its own broke every click | names of its own | `check/names.py` |
| A glide after a rest was over too soon | it begins at the time of the key | `check/glide.py` |
| How large is a picture | `imageSize(src)` | `check/world.py` |
| A file in a folder has changed | `onFolder(folder, names => ...)` | `check/world.py` |
| Copy text, open an address | `copy(text)`, `openLink(address)` | `check/links.py` |
| Where a wrapped text breaks | `textLines(text, fontSize, width)` | `check/lines.py` |
| Bold, a link and code in one line that wraps | `text` takes a list of pieces, and a click on a link is `link` | `check/pieces.py` |
| Two traps, items 7 and 8 of the skill's page | lines in `docs/PAGE.md` | none |

## What is left

**The order, by the phantom:** first `reader-faults` (E6 and E9, the two faults that the owner wants mended): build, all checks, merge into the local main. Then main into `gaps`, all checks again, merge. Then tell `publishing`, which joins `build.sh`, the targets `setup` and `build`, `Cargo.toml` and the section "Build it" with its new front page. `cheaper-motion` stays with `engine-2d`. Nothing of it starts before the phantom names this session.

1. With the word of the phantom: `names`, `world`, `lines` and `pieces` again, `names` also with the engine of main, then `make lint` and the whole `make test`.
2. After E6 and E9 are in main: merge main into `gaps`, no rebase, and run all again.
3. The board without its workarounds is on branch `look/engine-no-workarounds` of phantom-board, 30 lines shorter. After that come `make build` and the README for any Mac, on top of `prebuilt-skia`. The board's 34 expectations and pictures before and after are still to be run. It is not merged.

## Not done

Marking text with the mouse, italic letters, a finished field of several lines in `ui.js`, and the hint for a node that lies outside a cut-off part. A text of several styles over 100 pixels large is drawn a little softer than a plain one.

## Instructions that hold

- One heavy command at a time, through `ph heavy`. Cargo offline. No push, no download, nothing installed.
- The owner's running ph is not restarted. Trials only in a `ph --dev` with a state folder of its own. End only what you started, by its process id.
- First a check that fails, then the fix, a commit each, and `docs/PAGE.md` kept true.
- Not mine: `src/part.rs`, `src/spin.rs`, the loop in `show()`, the places of a pane and `Pane::open` in `src/pane.rs`, E6 in `src/glsl.rs`, E9 in `src/host.rs`, the panic hook in `main()`, the features in `Cargo.toml`.
- It ends with a page of half a minute, then `ph done` with its path. By 06:00 UTC a word on where it stands.
