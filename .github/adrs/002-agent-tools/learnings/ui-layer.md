# Styled components, and the question of the foundation

**What you decided on 2026-12-26, 21:40 UTC:**

- **No diagram editor.** "We absolutely do NOT need an editor, and you building it was a misunderstanding." It is never merged and nothing more is built on it. It stays on its branch only as proof that the foundation carries an application.
- **The components:** you want to see them first. So there is a **gallery** to open and click through. [Its page has the command](components.md).
- **The skill:** yes. It is written anew with your skill for writing skills, without the editor.
- **The foundation:** it stays. An engine for applications alone would be about a fifth smaller, and not much simpler.

**Your two questions back, "2. dont understand. 3. dont understand",** are answered in plain words at the end of this page.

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

The new find list also has a real cursor, marking, undo and paste, which the old one never had.

**The best sign is another one.** Two applications were built with them as a trial. In the first, a fresh agent found eight faults, and all eight were in the application and none in the components.

---

# 2. The skill

You said yes. **It is written, with your skill for writing skills, and without the editor:** [skills/e2d/SKILL.md](../../../../skills/e2d/SKILL.md).

**What it holds,** in eight steps and about 700 words:

1. Decide what is seen first.
2. Read the page of the engine.
3. Look at the look, with the neon cards ready to use.
4. Make data that hurts: empty, far too much, odd names, cut off.
5. Build in small steps: write, look, test, and ask with `js`.
6. Keep what was tried as a test.
7. Check a list before saying "done".
8. Let another agent break it.

The components are not in it yet. They come in when you have approved them.

**It was tried** with a fresh agent, a smaller model, that got nothing but the skill and a wish: a view of a log file that grows. After two and a half minutes there was one of 223 lines. I looked at it with a log of my own:

![The log view, with a made-up log](pictures/log-view.png)

It named five places where the skill was unclear, and all are mended. The most important: it did not know how to call the neon cards, so its view looks plainer than it should.

**To give it to all your agents,** run this once. It touches your agent settings, so I do not do it myself:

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

# Questions 2 and 3, in plain words

## Question 2: how large is a new scene when it begins?

**What happens today.** Somebody writes a new scene and says nothing about its size. Then the engine takes a picture of a fixed size, 1600 wide and 1000 high, and **stretches or shrinks it until it fits your pane**, like a photo in a frame. In a small pane all letters become tiny. In a large one all letters become huge.

**What I propose.** A new scene begins **exactly as large as your pane.** Letters then have the same size as those of your terminal, always. A larger pane shows more, and not the same in larger.

**What it means for you:** nothing changes in what we have. All our applications do it this way already, each with one line of its own. It is only about what happens when somebody forgets that line. A game that wants the photo in the frame says so in one line.

**I recommend yes.** It is a small change, a few lines.

## Question 3: is not needed any more

It asked whether the engine shall hear three more things from your hand: Shift held while you click, a click with the right button, and copying text. **I asked because the diagram editor wanted them. Without the editor nobody needs the first two.**

**Does a component need one of them?** Only one, and only a little: in a **text field** you can mark words, but not copy or cut them. Paste works. It can wait until you miss it.

# What does not work yet

- A table cannot be sorted by a click on its head without extra work.
- Copying out of a text field, as said above.
- An application that names something of its own `pointer` breaks. That is a small fault in the engine.

# What I need from you

1. **The components:** open the gallery, and say whether they shall go into main.
2. **Question 2** above: yes or no?
3. **The dashboard:** [which of the three stills?](dashboard-stills.md)
