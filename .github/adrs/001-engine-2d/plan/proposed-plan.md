# Plan: the engine, made solid, with real projects on it

**Approved by the owner on 2026-12-25:** "yes and proceed end to end; do not stop until everything finalised for first version with all the projects on top working. and tested verified by the verification loop. everything must work." He adds: "ensure that everything is validated and working correctly; you have all the tools. diff resolutions, and contexts to ensure it's resilient. not just toy test."

**Yours to choose**
1. **The projects** in part 4. Change the list as you like.
2. **A yes to the whole plan lets me work through the night.** I merge to main after each part, once its checks pass and a fresh worker has tried to break it.
3. **Your real data:** may the finished map and disk explorer read your running ph and your folders? Read only. Until you say yes they use made-up data.

**Start: what you already approved**
- Write the three ADRs as decided, with your notes: no physics for now, JavaScript stays (models write it best and macOS has it built in, while a language of our own must be learned from the page), and a section on speed.
- Pass the lines for ph to the phactory session, pane p8, as one short message.
- Copy this plan into the repository as `plan/proposed-plan.md`.

**1. Solid engine, on a branch at once**
- **The lines across the storm and the waves.** Likely cause: we write 8 picture files in turn, and a slow terminal reads one while it is written again. I reproduce it in a zoomed pane of my own ph first. The fix gets a check that finds torn pictures.
- **Skia under the whole engine,** in small steps. All that the workers built must look and act the same. If it fails, our own Metal code stays.
- **The guard for shaders.** A shader is a small program for the graphics card. One that never ends can freeze your screen, so the engine refuses any loop whose end it cannot see.
- **The budget as a check:** processor, time to the frame, bytes, and memory over thousands of frames.

**2. Agents can check their own work**
- One command gives an agent pictures of several moments, what changed between them, the tree, timings, and each mistake with its line. It can also change a data file in the middle of a test.
- Fresh agents build from the page alone and say what was missing. I mend it and repeat, at most four rounds, until two in a row pass at the first try and call it good. You get their words.

**3. Speed**
- 20 pictures a second for what moves by itself, 60 for your hand, none at rest, and half size for clouds and light.
- Measure where Ghostty's 49% of a core goes, and try to halve it. That needs a Ghostty window of my own behind yours again, as you allowed before.

**4. Projects, each used for real and not a demo**
- **The always-on tab:** the map of your agents and the orb, beside an agent. Tests live data and long hours.
- **Disk explorer:** your disk-usage tool as a map of nested blocks you zoom into. Tests thousands of shapes and smooth zoom. It reads the tool's export, and that repository stays untouched.
- **Session time line:** what your agents did over a day, to scroll and zoom. Tests long text and wide scenes. I first check that it does not repeat the viewer in friction-miner.
- **Build and test monitor:** the steps of a `make` run, live. Tests the graph and quick changes.

**5. Later, no work now:** pictures you can touch inside ordinary terminal output. ph would have to keep a picture with its lines as they scroll, and send clicks on it to a program that lives on after the command ends. It fits the plugin work.

**Done when** the tab and the three other projects each open with one command from main, the budget holds, and the lines are gone in a zoomed pane. How it looks and feels stays yours to judge.
