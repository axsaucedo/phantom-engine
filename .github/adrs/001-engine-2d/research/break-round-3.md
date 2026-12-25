# Breaking play, round 3

Fresh worker, 25 Dec 2026, about 15 minutes. Tested: a copy of the built program as it was at 20:32 (`tmp/break3/play`). `main.rs` in the worktree was changed by somebody else while I tested; that change is not covered. Nothing in the worktree was changed by me.

All inputs are in `tmp/break3/case`. Run one with `cd tmp/break3/case && tmp/break3/play test FILE` and the commands named (`plain` turns the card off). `.py` files go with `play test run python3 FILE`. The scripts that ran them are `tmp/break3/t1.py` to `t10.py`. The pane tests ran play in a pseudo-terminal of 149 by 51 cells that answered the size of a cell. They did not run inside a ph.

## Faults, worst first

### High

1. **Memory grows without end when shapes change.** `m_change.js`: 20 glowing circles whose r changes in every frame. 105 MB after 60 frames, 239 MB after 14,100, in a straight line. That is about 10 KB a frame, 35 MB a minute at 60 frames a second. `heap` on the process shows 588,006 `MTLTextureDescriptorInternal` of 256 bytes, 150 MB. `Gpu::sprite` in `shared/gpu.rs` makes one for each picture of a shape, and I found no autorelease pool round it, so none is given back (cause read from the code, not tried). New ids in each frame (`m_ids.js`, 100 to 139 MB in 10,000 frames) and `canvas()` (`m_canvas.js`, 106 to 135 MB in 6,400) grow too.
2. **exec stops everything, and play cannot be ended.** `setTimeout(()=>exec("sleep","20"),300)` in a pane: neither ctrl-c nor SIGTERM ended play within 6 s, where I killed it. The terminal was then not given back, the folder of pictures stayed, and the `sleep` ran on. In test mode `exec_sleep.js` stands for 9 s. The limit of 2 s does not count for exec.
3. **A mistake in a handler is not seen on the screen.** Three cases:
   - The scene stands still (`p6.js`, click the ball): no message and no console.log line is drawn until something else draws a frame. It appeared only after I changed the size of the window. In test mode it is told.
   - The handler changed the scene before it threw (`handler_throw_changes.js`, `click b`): test mode says nothing and ends with 0. In a pane (`p6b.js`) no message either. The next good scene clears it.
   - Something moves in onFrame (`p1.js`): no message 0.05 s and 0.4 s after the click.
4. **A promise that fails is never told.** `promise_throw.js` (`click b`, `wait 300`) and `promise_reject.js`: nothing, exit 0. The first example of SCRIPT.md has such an async handler, so agents will write them.
5. **A mistake that is undone stays on the screen.** Save a good file, save it broken, save the first text again: the red box stays (`undo.js`, picture `undo.png`; the same in a pane). `Script::next` compares with the last scene, finds no change, and so `wrong` is not cleared. Any other change clears it.

### Card and processor differ

6. **Glow under a scale of two numbers.** `glow_scaled.js` (`scale:[4,.5], glow:120`): mean 6.99 of 255, 112 pixels in 1000 differ by more than 40. The card stretches the light with the shape, the processor keeps it round. `glow_line_thick.js`: mean 6.29.
7. **Fill and stroke together under alpha or "add".** `overlap_alpha.js`: mean 3.77, `blend_add_stroke.js`: mean 6.27. The processor shows a second band where stroke lies on fill, the card does not. The card looks right.
8. **`stretch` is only known to the card.** `stretch.js`: streaks on the card, dots on the processor. By the code, one `clip` or one `multiply` anywhere in a scene sends all of it to the processor, so rain turns into dots.
9. **Large shapes are soft on the card.** `huge_circle.js` (r 20000 with a thin edge): the edge is a wide blur, max 178. A shape gets a picture of at most twice the window. Zooming a drawing of 1200 units up to 6 times was still good (mean under 0.6).
10. **Text squeezed in x is unreadable on the card.** `xsmall.js` (`scale:[.05,8]`), max 178. The sharpness is taken from x alone. `nonuniform.js` (2 by 20) is soft but readable.
11. **The ids "" and "*" belong to the engine.** `empty_id.js`: the ground turns black, mean 14.6. `star_id.js`: the sparks become squares. Only on the card. Easy to hit with `id: ""`.
12. **The processor's glow fades toward the edge of the window** for a shape that reaches past it (`fz29.js`, mean 6.3, the worst of the random scenes). The card looks right.

### Medium

13. **`clip` does not cut glow, particles or shaders.** `clip.png`, from `clip_draw.js`: light, sparks and a shader all lie outside the box. The pages say it "cuts off what is outside".
14. **A shader that is turned or mirrored is wrong or gone.** `shader_rot.js`: at 45 degrees it is an upright smaller box, at 90 degrees and with `scale:[1,-1]` it is not drawn. Nothing is said, and the pages say every node can have rotation and scale.
15. **A draggable group cannot be dragged by an interactive child.** `drag_card.js`, `drag btn 900,500`: the card stays. Dragged by its ground it moves.
16. **Dragging does not move a number that `animate` holds.** `drag_animated.js`: dropped at 1200,700, it stands at 1200,307.
17. **A click on a moving thing is lost** if it moves away between press and release (`moving_click.js`, `down b`, `wait 90`, `up 300,300`): pointerdown on b, then neither click nor anything else. The reverse too: press and release 1100 units apart on empty ground, or on one large node, is a click (`ground_drag.js`, `press_drag_same.js`).
18. **Hits go by the box round a shape.** `bbox_hit.js`: far corners of a triangle, an ellipse and a diagonal line are hit. A clipped-off part (`clip_hit.js`) and a node with alpha 0 (`alpha0_hit.js`) are hit as well. The pages do not say so.
19. **console.log with a line break is written raw to the terminal.** `p4.js`: line feeds and escape codes reach the last line of the pane, which would scroll the picture away. `console.log(exec("ls"))` has them. I saw the bytes, not the scrolled picture.
20. **Endless promises** (`micro_loop.js`): 4 s of standstill and 947 MB, then it goes on without a word, exit 0.
21. **Memory for many large shapes.** `m_big.js`: 200 equal circles with r 450 take 1.86 GB, since equal shapes do not share a picture.
22. **play test ended by a signal leaves its program running** (`q5.py`, SIGTERM to play): the Python child lived on. In a pane it is ended.

### Low

23. A node added to itself or into its own child vanishes without a word (`add_self.js`, `add_cycle.js`). A node in two parents is told, but as a double id.
24. 70 groups in each other are refused with "recursion limit exceeded at line 1 column 2918", without a place (`nest64.js`).
25. An error whose text has "terminated" (`word_terminated.js`), or `throw ""`, is told as an endless loop of 2 s. `throw "text"` has the place "line undefined".
26. A value named `float` or `iTime` gives raw compiler text about the engine's own code, and `half` cannot be used at all (`shader_value_kw.js`, `shader_value_itime.js`, `shader_value_new.js`). A value that is a text counts as 0 without a word (`shader_value_text.js`).
27. Taken without a word: a gradient without stops draws nothing (`gradient_bad.js`), `dash:[5]` draws a full line (`dash_bad.js`), an unknown ease in `to()` (`to_ease.js`), a gradient as the colour of particles (`particles_bad.js`), `animate` to 1e30 (`anim_huge.js`) and `scale:[1e30,1e30]` (`scale_huge.js`).
28. "A paint is a CSS colour": only about 25 names are known, `tomato` is not (`ctx.js`). It is told well. `to({fill})` fails with "#fffNaN" (`to_text.js`).
29. 10,000 circles: 43 ms a frame (`n10000.js`). Drawn, but not smooth.
30. A script that fills memory in a loop reaches 3 GB in 1 s, before the limit of 2 s (`mem_js.js`).
31. A window of 0 rows: play ran up to 2 GB and did not end by ctrl-c (`sizes` in `t7.py`). A real terminal should hardly say 0. 1 row, 1 column and 3 rows held.
32. A new shader text in every frame costs 170 ms a frame (`m_shader.js`). The pages say to use `values`, which cost 2 ms. The run made only 180 frames, so its memory was not judged.
33. A grandchild that starts a session of its own outlives play (`q2.py`).

## What held

- **Card against processor:** 160 pictures of 40 random scenes (nested groups, turns, negative scales, pivots, gradients, dashes, animate, transition, nodes that come, go and change). Median mean difference 0.39, 142 of 160 under 2. I looked at the 8 worst: they come from glow (6, 12), and I saw no stale or missing shape. The other 10 above 2 I did not look at. Shaders, particles and images were not in the random scenes, only in single ones. Seams between touching boxes are in both.
- **Told with a place:** syntax errors (line only), throws in onFrame and in timers, endless recursion, errors in a loaded file, a missing file, a wrong field, a wrong colour, NaN, wrong shader code with its line. Endless loops at the top, in onFrame and in a handler stop after 2 s; ctrl-c works.
- **Did not crash:** a text of 200,000 letters, 100,000 letters wrapped, font size 100,000, dashes of 0.001, 500 new nodes a frame for 60 frames, an empty file while saving.
- **Memory flat:** a changing text (15,000 frames), changing shader values (14,000), a burst in every frame (11,000).
- **The hand:** dragging in two nested groups, turned, scaled, mirrored and with pivots ends exactly under the pointer (1199.8,699.8 for 1200,700). Dragging a group, a node removed while held, stop(), a drop on something, the glide back, and a drop that the program keeps, with transition too.
- **The end:** ctrl-c, SIGTERM and SIGHUP give back the terminal, the mouse and the folder of pictures, and end the program and its children, also one that ignores SIGTERM. Not so during exec (2).
- **The pages:** both examples work as written. Bursts remove themselves, frames come 30 a second, transitions glide, animate goes on under the same id, a scene that is not JSON is told and the old one stays, stderr is shown at the end, a silent program is told after 5 s, iMouse is right. A still scene sends 0 bytes and takes 0.02 s of processor in 4 s.

## Not tested

A real ph or Ghostty, a shader that is too dear, hours of running, widgets.js and board.js, and every canvas call beyond a handful.
