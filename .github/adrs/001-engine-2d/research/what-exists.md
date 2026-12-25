# What exists: sembl, kitbuf, boards of agents, node graphs

The question: who has built something like this, how does it draw, how does input reach it, and what do we reuse?

**Nothing was downloaded, installed or run.** I read single files online on 2026-12-25, at the commits in the links. Each section says what I read as code, what only as documentation, and what I infer. How any of these feels in the hand is unknown.

## First: what ph lets through

I read ph's own source, read-only, at commit `8d8f27a` (`src/pictures.rs`, lines 182 to 240). The ph that is installed may differ.

- A picture is shown only through placeholder characters (`U=1`). Any other placement is refused: "ph shows only pictures placed by characters".
- Changing part of a picture is refused: "ph has no moving pictures". That covers every animation command.
- A picture comes as data in the stream, or as a file that stays. Temporary files and shared memory are refused.

Both programs below use what ph refuses. So neither works in a ph pane as it is, and their cheapest trick is not open to us there. **Inferred from both sources, not tried.**

## sembl: a diagram editor in the terminal

Code read: all of `kitty.js`, `render.js`, `raster.js`, `input.js`, `scene.js` and `grid.js`, and the drag, zoom and connector parts of `sembl.js`. The README too.

**What it draws.** Three kinds of picture. The background (dots, frames, free text) is one large picture with a margin outside the view. Each kind of node is one small picture with its label baked in. Connectors are pieces cut from shared pictures: one long horizontal strip, one vertical strip, two arrowheads and a dot ([stripSprites](https://github.com/JosephHampton/sembl/blob/0ceaf33ca6667d8994f27fc7c009598ecff41eec/src/render.js#L78)). All are PNG, sent as base64 in pieces of 4096 bytes, never as a file ([transmitData](https://github.com/JosephHampton/sembl/blob/0ceaf33ca6667d8994f27fc7c009598ecff41eec/src/kitty.js#L110)).

**Moving.** A picture is sent once. To move it, sembl sends a short "place" command with a cell, plus an offset in pixels inside that cell ([placeEscape](https://github.com/JosephHampton/sembl/blob/0ceaf33ca6667d8994f27fc7c009598ecff41eec/src/kitty.js#L139)). All changes of a frame go out in one write, and a placement that did not change is skipped ([commit](https://github.com/JosephHampton/sembl/blob/0ceaf33ca6667d8994f27fc7c009598ecff41eec/src/sembl.js#L265)).

**Connectors during a drag** follow at once. Each is an elbow of three straight pieces from centre to centre, worked out again on every mouse event ([syncObjectsAt](https://github.com/JosephHampton/sembl/blob/0ceaf33ca6667d8994f27fc7c009598ecff41eec/src/sembl.js#L377)). The nodes lie on top and hide the ends. This works because a straight line is a strip that can be cut to any length. A curve or a glowing line cannot be made that way.

The "60 bytes for a drag" of the README is one placement. By my count of the format it is nearer 90, and a connector adds three to six more placements. Still small.

**The drag moves in whole cells.** Mouse positions arrive as cells (mode 1006, not 1016) and are rounded down to whole cells of the canvas ([input.js](https://github.com/JosephHampton/sembl/blob/0ceaf33ca6667d8994f27fc7c009598ecff41eec/src/input.js#L10), [line 486](https://github.com/JosephHampton/sembl/blob/0ceaf33ca6667d8994f27fc7c009598ecff41eec/src/sembl.js#L486)). Only pan and zoom are finer.

**Zoom** has 21 steps, five to a doubling. During the gesture nothing is drawn: the old pictures are scaled by the terminal for 8 steps of 20 ms, about the point under the mouse. A new notch bends the running motion instead of queueing ([setZoom](https://github.com/JosephHampton/sembl/blob/0ceaf33ca6667d8994f27fc7c009598ecff41eec/src/sembl.js#L1040)). Half a second after the last movement it draws everything sharp ([scheduleSettle](https://github.com/JosephHampton/sembl/blob/0ceaf33ca6667d8994f27fc7c009598ecff41eec/src/sembl.js#L429)). **Pan** covers 40% of the remaining way every 16 ms, and glides on after release ([animTick](https://github.com/JosephHampton/sembl/blob/0ceaf33ca6667d8994f27fc7c009598ecff41eec/src/sembl.js#L451)).

**Cell size.** In tmux it asks tmux. Everywhere else it assumes 14 by 29 pixels, unless `ARC_CELL_W` and `ARC_CELL_H` are set ([cellSize](https://github.com/JosephHampton/sembl/blob/0ceaf33ca6667d8994f27fc7c009598ecff41eec/src/sembl.js#L34)). It never asks the terminal.

**tmux.** Every command is wrapped so that tmux hands it on unread. The user must turn on `allow-passthrough` and `focus-events`. Pictures are then outside tmux's knowledge, so sembl removes them when it loses focus and uploads the background again when it gets it back. I find no code that adds the position of the pane, so I infer that it is only right in a pane at the top left of the window. At start it deletes pictures 2 to 999, whoever owns them ([line 1159](https://github.com/JosephHampton/sembl/blob/0ceaf33ca6667d8994f27fc7c009598ecff41eec/src/sembl.js#L1159)).

**What we reuse:** soft during the gesture and sharp after it; a new target that bends the motion; one write a frame; the grip point staying under the pointer; hit tests in screen pixels against what is drawn, which its comments say was learned the hard way ([findNode](https://github.com/JosephHampton/sembl/blob/0ceaf33ca6667d8994f27fc7c009598ecff41eec/src/sembl.js#L889)). Connectors here are hit within one cell height.

**If the owner approves the download,** start it in a plain Ghostty window with the two cell variables set, not in ph.

## kitbuf: a pixel canvas for the terminal

Code read: `kitty.rs`, `window.rs` and the first part of `input.rs` and `overlay.rs`. The README too.

**What it draws.** One picture as large as the screen, below the text. The program fills a buffer of pixels and calls `present`. The first frame places the picture. After that only changed parts go out.

**Finding the change.** It compares the new frame with the last one in up to 8 horizontal bands and takes the box around the change in each ([frame](https://github.com/fornwall/kitbuf/blob/a84f33fb5310aac39f7e74d83a0a5513f3cbb896/rust/src/kitty.rs#L177)). For pan and scroll it finds content that only moved and tells the terminal to copy it ([scroll](https://github.com/fornwall/kitbuf/blob/a84f33fb5310aac39f7e74d83a0a5513f3cbb896/rust/src/kitty.rs#L265)). Both use animation commands, which ph refuses. At start it tests for them and stops with an error if they are missing ([probe](https://github.com/fornwall/kitbuf/blob/a84f33fb5310aac39f7e74d83a0a5513f3cbb896/rust/src/window.rs#L747)), so in ph I expect it not to start.

**The medium** is always the text stream, as small PNGs, so that it works over SSH. We send files on one machine, where size matters much less.

**Flow control** is the best part. After each frame it asks the terminal for its status (`CSI 5 n`). The answer proves that the frame was read. With two frames unanswered it draws no more ([MAX_IN_FLIGHT](https://github.com/fornwall/kitbuf/blob/a84f33fb5310aac39f7e74d83a0a5513f3cbb896/rust/src/window.rs#L15)). Input is always handled before the next frame is drawn, so a slow terminal gives fewer frames and not a growing delay ([next_event](https://github.com/fornwall/kitbuf/blob/a84f33fb5310aac39f7e74d83a0a5513f3cbb896/rust/src/window.rs#L249)). In a ph pane the answer probably comes from ph and not from Ghostty, so it would prove less. Worth one test in spike 4.

**Mouse.** It asks whether mode 1016 is known and turns it on. Without it, it takes the middle of the cell ([map_mouse](https://github.com/fornwall/kitbuf/blob/a84f33fb5310aac39f7e74d83a0a5513f3cbb896/rust/src/window.rs#L583)). Pixel positions may be negative or outside during a drag, and its parser allows for that. **Cell size** comes from `CSI 16 t`.

**Text** is real terminal text over the picture. The picture lies so deep that even a cell with a background colour covers it. Only changed cells are sent ([overlay.rs](https://github.com/fornwall/kitbuf/blob/a84f33fb5310aac39f7e74d83a0a5513f3cbb896/rust/src/overlay.rs#L224)). In ph a cell holds a letter or a piece of picture, so this is not possible there.

**What we reuse:** the frame loop (input first, limited frames in flight, draw only when asked), the start-up questions with a time limit, and the fallback to cells. Not its way of sending.

## Boards of agents on the desktop

I read each README, and the code for state and interaction only.

| | nodeterm | Horizon | cate |
|---|---|---|---|
| Draws with | Electron, React Flow | Rust: egui and eframe on wgpu ([Cargo.toml](https://github.com/peters/horizon/blob/dc1ef4427f8639cee7cfff9508533828ac3245c1/Cargo.toml)) | Electron, React; the board is one CSS transform, lines are SVG |
| A node is | a live terminal, note, editor, web page | a live panel, inside a workspace | a live panel, on a git worktree |
| States | running, needs you, done, unread | idle, working, background, done, needs you ([attention.rs](https://github.com/peters/horizon/blob/dc1ef4427f8639cee7cfff9508533828ac3245c1/crates/horizon-core/src/attention.rs#L106)) | running, attention, blocked, unknown, finished ([session.ts](https://github.com/0-AI-UG/cate/blob/52f4d860f14038fa38c9b416de255642c879ca3a/src/services/agents/contract/session.ts#L68)) |
| Also shows | subagents, context used, branch and pull request | sidebar with the heaviest state of a workspace | list of who waits, lines changed, colour of the worktree |
| Lines mean | who started whom, and shared context | I found none | context flows from one panel to an agent |
| Interaction | drag, group, snap, minimap, jump to the one waiting longest | drag, pan, zoom, minimap, jump to the next that needs you | drag, snap, minimap, draw a line to connect, click to jump |

All three put a working terminal inside the node. Ours cannot and need not: ph already shows the panes. Our map is for the overview.

Four things are worth taking. **"Done, and you have not looked"** is a state of its own in Horizon, apart from idle. **A group shows its heaviest state,** with needs-you above done above working ([rank](https://github.com/peters/horizon/blob/dc1ef4427f8639cee7cfff9508533828ac3245c1/crates/horizon-core/src/attention.rs#L124)). **Each state has its own shape** in Horizon, a turning ring, a dot, an open circle, a filled chip, so colour is not the only sign ([status.rs](https://github.com/peters/horizon/blob/dc1ef4427f8639cee7cfff9508533828ac3245c1/crates/horizon-ui/src/app/panel_chrome/status.rs)). **"Unknown" is said openly** in cate when an agent cannot report. One key that goes to the agent waiting longest is in nodeterm ([nextNeedingYou.ts](https://github.com/eneskirca/nodeterm/blob/4ca3fa566a1f57cd025b5e1affc2e4973840a946/src/renderer/lib/nextNeedingYou.ts)).

## Node graphs in general: what to copy

From the code of React Flow (xyflow) and the boards above. React Flow leaves the zoom arithmetic to d3-zoom, which I did not read.

- **Hit areas are wider than what is drawn.** A line gets an unseen stroke 20 wide in React Flow ([BaseEdge](https://github.com/xyflow/xyflow/blob/69efc8ec49fd8521326898377a568ece0870da7b/packages/react/src/components/Edges/BaseEdge.tsx)) and 16 screen pixels in cate, which keeps that width when zoomed out ([PanelConnectionLayer](https://github.com/0-AI-UG/cate/blob/52f4d860f14038fa38c9b416de255642c879ca3a/src/shells/desktop/ui/client/layout/canvas/PanelConnectionLayer.tsx)).
- **A drag needs a threshold,** in screen pixels at any zoom: 1 in React Flow ([XYDrag](https://github.com/xyflow/xyflow/blob/69efc8ec49fd8521326898377a568ece0870da7b/packages/system/src/xydrag/XYDrag.ts#L414)), 4 in cate ([move.ts](https://github.com/0-AI-UG/cate/blob/52f4d860f14038fa38c9b416de255642c879ca3a/src/shells/desktop/ui/client/layout/canvas/move.ts)), 10 in Godot. Below it, the press is a click. I suggest 4. If only cells arrive, one cell. Escape puts the box back.
- **Zoom about the pointer:** the point of the canvas under the pointer stays there. `offset = pointer - (pointer - offset) * new / old`. Zoom multiplies, it does not add. React Flow allows 0.5 to 2, cate 0.3 to 3.
- **One notch of the wheel can arrive as several events.** nodeterm gives all events within 40 ms one shared limit, after one click jumped from 200% to 84% ([wheel-zoom.ts](https://github.com/eneskirca/nodeterm/blob/4ca3fa566a1f57cd025b5e1affc2e4973840a946/src/renderer/canvas/wheel-zoom.ts)). Check this in Ghostty.
- **At the edge, the view moves along** while you drag a box: within 40 pixels, faster the closer ([calcAutoPan](https://github.com/xyflow/xyflow/blob/69efc8ec49fd8521326898377a568ece0870da7b/packages/system/src/utils/general.ts)). Leave it for later.
- **Snapping** is off by default in React Flow, with a grid of 15. In cate, Alt turns it off for one drag. Not needed for a map that lays itself out.
- **Minimap:** a click glides there and a drag follows directly. Fix its scale when the drag starts, or it speeds up under the hand ([Minimap.tsx](https://github.com/0-AI-UG/cate/blob/52f4d860f14038fa38c9b416de255642c879ca3a/src/shells/desktop/ui/client/layout/canvas/Minimap.tsx)). Horizon hides it when the window is narrower than three maps or lower than two ([minimap.rs](https://github.com/peters/horizon/blob/dc1ef4427f8639cee7cfff9508533828ac3245c1/crates/horizon-ui/src/app/minimap.rs#L106)). Leave it for later too.

**The camera spring of cate** is the best single piece, about 20 lines ([camera.ts](https://github.com/0-AI-UG/cate/blob/52f4d860f14038fa38c9b416de255642c879ca3a/src/shells/desktop/ui/client/layout/canvas/parts/camera.ts)). It is a spring that never overshoots, on the middle of the view and the logarithm of the zoom, so both arrive together. It goes by elapsed time, so a lost frame does not change its pace. It keeps its speed when the target changes. With cate's stiffness of 32, my arithmetic says 1.2% of the way is left after 200 ms, and 0.1% with 45. One difference from our look: from rest it starts softly, where "fast then settling" starts at full speed. The owner can compare both in spike 4.

## What this changes for us

1. In ph, one full picture a frame, sent by file, looks like the main road. Moving small pictures is possible only by whole cells there (inferred: a placeholder is a cell), and changing part of a picture is not possible at all.
2. Text over a picture is out in ph. Labels are drawn into the picture, or stand in cells that have no picture.
3. Full frames free us from sembl's straight strips: curved, glowing lines cost only drawing time.
4. The interaction rules above do not depend on how we draw. They can be settled first.
