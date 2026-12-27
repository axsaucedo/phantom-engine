# The gaps of the engine

27 December 2026. What scripts had to work around is in the engine now, and the two faults of the reader's report are mended.

**Try it:** `make -C engine-2d build`, then `tmp/target/release/e2d page` shows the page with all of it. The words are [in the page](../../../../docs/PAGE.md).

## What is there

| Before | Now | Check |
|---|---|---|
| Something of a script's own called `pointer` broke every click | a script may use any name | `names` |
| A glide after a rest was over almost at once | it begins at the time of the key | `glide` |
| A line with bold, code and a link was placed word by word | `text` takes a list of pieces and wraps them. A click on a link is `link`, or opens the address | `pieces` |
| Where a wrapped text breaks was not told | `textLines(text, fontSize, width)` | `lines` |
| The size of a picture was asked of `sips` | `imageSize(src)` | `world` |
| A folder was looked at every four seconds | `onFolder(folder, names => ...)` | `world` |
| No clipboard, no opening of an address | `copy(text)`, `openLink(address)` | `links` |
| `make build` worked on one Mac | `make setup` fetches once and checks the sum of Skia, `make build` is offline everywhere | by hand |
| A shader with `min` and no bracket ended the engine | it is refused, with its line | `guard` |
| Endless errors in one line filled the memory: 300 MB took 585 MB | they take none | `memory` |
| A fault of the engine left the terminal broken | the terminal is given back and what was started ends | `ends` |

## What is proven

- **Each check fails with the engine before and passes now.** `make lint` is clean, and every check of `make test` passed on this branch: the others two at a time, the timed ones alone. `ends`, `apps` and `monitor_steps` failed once beside other work and passed when run again. For `ends` the cause was the check, which is mended.
- **`make build` in a copy with parts of its own,** with the network closed: it builds, is signed and draws.
- **The board of phantom-board looks the same without its workarounds,** 30 lines shorter: 37 of 37 expectations, and at most 1% of the pixels of a picture differ clearly. It is on its branch `look/engine-no-workarounds`, not merged.

## What is not

- **`make setup` has not fetched everything into an empty copy.** That is a download. Its parts were tried: it refuses without the network, and says that all is there when it is.
- **Nobody has looked at it in a real pane.** Copying was read from what the terminal gets, and links with a stand-in for `open`.
- Not built: marking text with the mouse, italic letters, a finished field of several lines in `ui.js`, the hint for a node that lies outside a cut-off part. Text of several styles over 100 pixels large is a little softer than plain text.

What was decided without the owner is in [DECISIONS.md](../../../../DECISIONS.md), with how to undo each.
