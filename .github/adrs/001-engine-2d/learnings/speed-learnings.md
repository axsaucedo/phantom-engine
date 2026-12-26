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
- Where it goes: `sample` on our own Ghostty has a quarter of the time of one core in `AGX::Texture::processCompressedRegion2D`. That is Apple's driver, which compresses each picture on the processor while Ghostty hands it to the graphics card. Reading our file is a sixth of that, and all else is small.
- So the cost goes with the number of pixels a second, and what is in them hardly matters. Nothing in our format changes it. Ghostty could avoid it by a texture that is not compressed; that would be a change in Ghostty, which is not ours to make.
