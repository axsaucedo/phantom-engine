1. READ | When the selection moves (arrows, h j k l, pointer over a block or row), the outline round the picked block takes the new x, y and width but keeps its old height. From films (full map height) Right to a shorter block leaves a too tall outline; from a short block to a tall one it is too short | open made.json, press Right or move the pointer from films to app.js | tmp/faults/A/apps/disk/disk.js:268 `ring.to({ ...to, height: ring.height }, ...)`
2. READ | The share in the info panel is computed against the whole scan (root.s) but labelled as a share of the current folder. Inside code (300 MiB), app.js (100 MiB) reads "10.0% of code" instead of "33.3% of code" | go into code and pick app.js | tmp/faults/A/apps/disk/disk.js:273 `share(picked.s, root.s)`, should use cur.s
3. READ | In find, Tab on the last hit goes to the second hit, not the first. With 3 hits "3 of 3" becomes "2 of 3"; with 2 hits Tab stays on "2 of 2" | press /, type mp4, press Tab twice | tmp/faults/A/apps/disk/disk.js:375 `? 1 : find.at + 1`, should be 0

Nothing was seen wrong in the pictures: totals, sizes and file count of made.json are right at all sizes. The picture cannot press keys or move the pointer, so all three are READ.

Tool calls used: 4 REPL calls and 4 Poll calls.
