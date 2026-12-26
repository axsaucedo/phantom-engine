# What the first version taught us about speed

## Ghostty is the dear part, and why

Measured on 2026-12-26 in one window of our own, 149 by 49 cells, behind the owner's and never in front (0 of 351 looks), with `research/spikes/ghostty/window.py` and the real applications. Percent of one core, the middle of two turns.

| | Ghostty | ph's daemon |
|---|---|---|
| A still picture | 6.4% | 0.1% |
| `disk` at rest | 6.5% | 0.1% |
| `home`, the orb, 20 pictures a second | 35% | 4.3% |
| The same with `--half` | 19% | 4.2% |
| The storm of the spike, 20 | 36% | 4.4% |

- What stands still costs nothing: Ghostty takes as much as for any window.
- In the orb of round 3 at 55 a second it was 49%, so the pace of 20 alone saves a third.
- Where it goes: `sample` on our own Ghostty for 5 seconds has 701 of 2,715 moments, a quarter of a core, in a function of Apple's graphics driver that has no name there, and next to it, with between 109 and 701, `AGX::Texture::processCompressedRegion2D`. So the driver compresses each picture on the processor while Ghostty hands it to the graphics card; that the first belongs to the second is likely and not proven. Reading our file has 109, copying memory 67, and all else is small.
- So the cost goes with the number of pixels a second, and what is in them hardly matters. Nothing in our format changes it. Ghostty could avoid it by a texture that is not compressed; that would be a change in Ghostty, which is not ours to make.

## A picture in bands saves almost half, and ph shows it in pieces now and then

Tried on 2026-12-26 and not kept. The pane is 4 bands of whole rows of cells, each a picture with its own number and files. The frame is drawn into memory, each band is compared with the file that was sent last, and only a changed one is copied and sent. That is about 20 lines more in `src/main.rs` and `src/pane.rs`. Percent of one core, the middle of three turns of 4 seconds, the versions taking turns in one window of 149 by 49 cells, no shader, never in front (0 of 990 looks). Three together are Ghostty, ph's daemon and e2d. The load of the Mac was 22 to 40, by the work of others.

| The three together | Whole | 3 bands | 4 bands | 6 bands |
|---|---|---|---|---|
| A still picture | 7.0% | 6.8% | 6.8% | 6.8% |
| A small sign that turns on it | 43.1% | 26.6% | 24.2% | 23.5% |
| The map of `home`, 12 agents | 45.5% | 40.4% | 34.3% | 35.3% |
| `home`, the orb | 47.0% | 38.6% | 44.8% | 41.2% |
| The storm, all changes | 43.2% | 45.2% | 45.5% | 48.1% |

- With 4 bands the sign costs 44% less and the storm 5% more. Comparing and copying costs e2d about 1% of a core. 6 bands save hardly more, and the storm is 11% dearer.
- A sign that lies across two bands saves less: 42.5% becomes 31.4%, which is 26%, measured later at a load of 10. So what is saved depends on where the sign is.
- The hand feels nothing of it: from the mouse to the frame 5 ms, and 95% within 18 to 21 ms with bands and 12 to 20 ms without, three turns each at a load of 18 to 98. Neither is always under 20 ms at such a load.
- **Why it is not kept:** `tears.py` was taught that all bands that are seen must be of one moment. In 25 zooms at each of three sizes 5 and 6 frames of about 865 had bands of two moments or a band without a picture. With whole pictures it was 0 of about 1,157. In its normal run two of three turns had one such frame.
- By ph's source, `Pane::output` in `src/core/pane.rs` takes the pictures of all that it has read before it looks at the last whole frame, also those of a frame that has only begun (mode 2026 holds the cells and not the pictures). A single picture hides that, since it is always whole.
- Two ways round it in e2d do not do: two numbers in turn for each band and its characters written anew (still one mixed frame in each run), and waiting with `tcdrain` until ph has read all before a frame (3 and 2 frames instead of 5 and 6).
- If ph held the pictures of a frame back until the frame ends, this should be worth another try. That is likely and not tried.
