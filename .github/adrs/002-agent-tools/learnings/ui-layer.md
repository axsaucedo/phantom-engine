# Styled components, a diagram editor, and the question of the foundation

**The spike is done.** You asked for option 1: shared components that are styled, and a diagram editor made with them. Both work. **Nothing of it is in main yet.** It waits for you.

## Try it

The diagram editor, with a drawing to play with:

    cp apps/editor/example.json tmp/try.json
    tmp/target/release/e2d apps/editor/editor.js tmp/try.json

Double click makes a box. Drag a pink dot to another box to join them. `q` ends it.

All components in one place, a small address book:

    tmp/target/release/e2d apps/ui/ui.js

![The diagram editor](pictures/editor.png)

---

# 1. The components

## The idea

**An author writes what is there, and never how it looks.** No colour, no size, no place. The components bring the look, all their states and the keys with them.

There are: button, text field, list and table, menu bar, menu, dialog, label, panel, row and column.

## The smallest example

```js
load("ui.js");
const name = ui.field({ label: "Name", value: "Hanna" });
const save = ui.button("Save", { main: true, does: () => ui.dialog({ title: "Saved", text: name.value }) });
ui.app(ui.column([name, save], { pad: 20 }));
```

![What the example draws](pictures/ui-small.png)

- **Line 2** makes a field. It has a cursor, marking, undo and paste by itself.
- **Line 3** makes a button. `main` says that it is the one that matters, so it is filled. `does` is what a click does.
- **Line 4** puts one below the other and fills the pane with it, now and whenever the pane changes.

**To change the look of all:** `ui.theme.main = "#00b0ff"`. **Of one:** `ui.button("Remove", { style: { main: "#ff5e87" } })`.

## The big choices

| Chosen | Lost | Why |
|---|---|---|
| A layer in JavaScript on top | Building it into the engine | A game or a chart pays nothing for it. It can be thrown away |
| The look is inside | The author styles each part | Every tool looks finished at once, and all look alike |
| One owner of the keys | Each part listens for itself | Three faults of the game came from not knowing who has the keys |
| Only what two projects need | A complete set | So that it does not become a second Qt |

## What it needed below

**72 lines in the engine,** each part with its own check:

- **Where each letter stands,** also in Arabic and Hebrew. A cursor needs that.
- **Paste** arrives whole, as one event.
- The rest is for tests, such as a key with Ctrl.

Neither costs anything while nothing happens.

## What it saves

| | By hand | With the layer |
|---|---|---|
| The find list in disk, rewritten as a trial | 27 lines | **9 lines** |
| The address book: menu, search, table, form, dialogs | not tried | 40 lines |
| The diagram editor | not tried | 663 lines |

The new find list also has a real cursor, marking, undo and paste, which the old one never had.

**The best sign is another one.** A fresh agent tried to break the editor and found eight faults. **All eight were in the editor's own code, and none in the components.** They are mended.

---

# 2. The skill

**Written, and tried twice.** Each time a fresh agent got only the skill and a wish in plain words.

| | Built by | Time | Result |
|---|---|---|---|
| The diagram editor | Opus | 9 minutes | the picture at the top |
| A viewer for CSV files | Sonnet, a smaller model | 2.5 minutes | the picture below, 265 lines |

![The CSV viewer, with made-up cities](pictures/csv.png)

**What it holds:** when to take e2d and when not, the loop of write, look, test and ask, the page, the components, and six things that have to be true before an agent says "done". It has 720 words.

**It is in** `skills/e2d` of this repository, on the branch of the spike. To give it to all your agents, you run this once after the merge. It touches your agent settings, so I do not do it:

    ln -s skills/e2d ~/.claude/skills/e2d

---

# 3. Is this the right foundation for applications?

You asked:

> ok so this is our 2d engine which also renders games. Another question is this what we should use to render applications? e.g. if we were to take something more like qt as a reference instead of godot, would we have chosen a different architecture altogether, and much simpler from the foundation?

**Short answer: the foundation is right, and one default is wrong. I recommend to keep it and change that default.** A foundation for applications alone would be about a fifth smaller, and not much simpler.

![Where the layer stands](pictures/foundation.png)

```mermaid
flowchart TD
  A["An application: what there is, in what order"] --> L["The layer, 366 lines: layout, focus, fields, lists, menus, the look"]
  G["A game, a chart: every place is its own"] --> B
  L -->|72 new lines below| B["The base, about 5,000 lines: pane, picture, text, hand and keys, script, look and test"]
```

## What Qt has at its base and we did not

| | Before the spike | Now |
|---|---|---|
| Layout that follows the pane | each project by hand | in the layer |
| Text that is measured and wrapped | in the engine | in the engine |
| Text that is edited | by hand, badly | in the layer, with one new thing below |
| Focus and keys | by hand | in the layer |
| Drawing only the part that changed | no | **still no** |

## What we carry that an application does not need

- **Shaders,** and the guard that keeps a wrong one from stopping your Mac: 978 of about 5,000 lines. That is the fifth.
- Sparks, 60 pictures a second and the fixed stage: little code.

They cost nothing while they are not used. The rest would be the same in a foundation for applications: the pane, the picture, the text, the keys, the script and the tools with which agents check their work.

## The one choice that is wrong for applications

A script begins with a stage of 1600 by 1000 that is made larger or smaller to fit the pane. That is how games do it. **I built the same side panel both ways.** At the left the fixed stage, at the right the layout at natural size. From the top: a small, a middle and a large pane.

![The same panel both ways](pictures/panel-both-ways.png)

| | Fixed stage | Natural size |
|---|---|---|
| Letters in a small pane (60 by 41) | 14 pixels, the terminal has 26 | as large as always |
| In a large pane | everything swells, and no more fits in | more room for the drawing |
| Sharpness | the same as far as I can see, since letters are drawn anew at each size | the same |
| Code for the panel | 13 lines, and only a picture | 9 lines, and it works |
| A picture takes | 1.8 ms | 1.5 ms |

**All four of our JavaScript projects had already switched the fixed stage off** in their first lines, and so does the layer. So for an application the wrong default is harmless today. For somebody who begins without the layer it is a trap.

## The three ways on

| | What it means | |
|---|---|---|
| **A. Keep the base, and make natural size the default** | A few lines. Games ask for the fixed stage in one line | *Recommended* |
| B. Keep all as it is | The page and the skill warn of it | also fine |
| C. A second foundation for applications | About 4,000 lines twice, or an engine split in two | I would not |

## What I am not sure of

- **Drawing only what changed** is the one thing where a foundation for applications might really be better. We send the whole picture for each change. An earlier trial saved 44% that way for a small moving sign, but ph then showed pieces of two moments. It needs a change in ph first.
- One panel is a small test, and I built both sides myself.
- Applications with thousands of parts on the screen at once were not tried.

---

# What does not work yet

- **Shift with a click** does not reach an application, so in the editor `x` adds to the choice. Right click and copy are missing too. You have not yet decided on these.
- **ctrl-c** ends the editor without asking whether you want to save.
- The Mermaid text that the editor writes has not been read by Mermaid itself.
- A table cannot yet be sorted by a click on its head without extra work.
- An application that names something of its own `pointer` breaks. That is a small fault in the engine.
- Nobody has used any of it by hand in a real pane yet. **How it feels, only you can say.**

# What I need from you

1. **The components and the editor:** into main, yes or no?
2. **The foundation:** A, B or C? I recommend A.
3. **Shift with a click, right click and copy:** shall I build them? The editor shows that they are missed.
4. **The skill:** do you want it for all your agents? Then you run the command above after the merge.
