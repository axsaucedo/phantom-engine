# Proposed ADRs

Three records, rewritten after round 2. Each decision has its options in one line and my recommendation in bold. **All are proposed. Nothing is decided until you say so.** The evidence is in [round-2-findings.md](../research/round-2-findings.md) and [round-1-findings.md](../research/round-1-findings.md).

Try these first, in a large ph pane. `ctrl-c` ends the first two, `q` the third.

```sh
make -C engine-2d spike-app A=both
make -C engine-2d spike-app A=map
make -C engine-2d spike S=feel
```

## ADR-001: how an application is written

**1. What does an agent write?**

- a. A scene file with its data beside it. Nothing runs, so it is safe to show. It needs a small language of its own for lists and conditions, and that is where the worker lost its time.
- **b. A program in any language that prints the whole scene as a line of JSON when something changes, and reads clicks and drops as lines of JSON (recommended).** A widget is a function. The engine finds what changed, glides it, and says what is wrong and where.
- c. Rust code against a library. The most control, many times the lines, and a build for every change.

A scene that never changes can still be a plain file under b, since `cat` prints it.

**2. How large is the vocabulary?**

- **a. Six parts: box, text, bar, sign, path, link (recommended).** The engine decides glow, colour and motion, so everything looks like one family. New parts only when two applications need them.
- b. More control for applications: own colours, own glow, own timing. More freedom, and every agent invents a look.

**3. How does an agent see what it made?** **By the test mode: it clicks, drags, prints the tree and saves a picture, without a screen (recommended).** All three workers built everything with it. The alternative is that you look at each version for them.

## ADR-002: how it draws, and what it may cost

**1. What is drawn and sent?**

- a. Everything, each time. The simplest, and a drag costs 164% of a core.
- **b. Only what changed is drawn, and the whole picture is sent (recommended).** A drag costs 45%. About 220 more lines, with a check that it is the same picture.
- c. Only what changed is drawn and sent. The same for us, a little more for ph. It would be better if Ghostty turns out to be the dear part.

**2. The budget, as a check that fails when it is broken:** **nothing sent at rest, lights under 25% of a core and a drag under 80% at full size, 95% of frames within 20 ms (recommended).** My goal for lights was 15%, and an application reaches 20%. I would start at 25, so that the check does not fail by chance, and lower it when that is earned.

**3. When does it rest?** **As ph does: a minute after your last key or click, 5 seconds on battery (recommended).** The spike rests after two minutes with nothing new. A new state is still shown at once.

Pictures only, with one row of real text at the bottom, and no version in cells. Drawn with `tiny-skia` 0.12.0, and letters with `ttf-parser` 0.25.1. Both are in the cargo cache already, and yes to this record approves them.

## ADR-003: what is built first, and where it stands

**1. How far does the first version go?**

- a. The engine only, with the page and its checks.
- **b. The engine, the map as its first application, and both beside an agent in one tab (recommended).** With links that go round cards, text that wraps, and letters of other scripts. You open the tab with one command. Nothing in ph has to change first.
- c. The same, once ph has a feed of changes and tells a program when it is hidden. Better at rest, but it waits on ph.

**2. How does it get into the always-on tab?** **As an ordinary pane beside the agent, in one file that the agent may edit (recommended).** ph's research says the session is an ordinary pane too. A place made for it in ph can come later, and is ph's to decide.

**3. What of the 3D renderer?** **Nothing shared (recommended).** We copy its way to send a picture, and tell it about the memory map.

**One thing to know about b in ADR-001:** an application is a program and runs with your rights, as an agent's shell does. It is no place for code from strangers.

## What I need from you

1. Yes, or another letter for a decision: ADR-001 (1b, 2a, 3), ADR-002 (1b, 2, 3), ADR-003 (1b, 2, 3).
2. How do `feel` and `both` feel in the hand? And should the wheel zoom, as now, or move the picture? In `feel`, `w` switches it.
3. May I open one Ghostty window behind yours, to measure its share? It can turn ADR-002 from b to c, and nothing else waits for it.
4. May I pass the four lines for ph on to the phactory session? I have only written them in `PH-FEEDBACK.md`.

No downloads are needed. After your word I write the ADRs as decided and then the proposed plan, and stop again.
