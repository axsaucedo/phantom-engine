# The components: look at them

**Open the gallery.** It shows every component in all its states, and one of each that you can click and type into:

    make -C engine-2d gallery

Arrows or a click go from page to page. `q` ends it.

![All components at a glance](pictures/ui-at-a-glance.png)

They have the look of the first pictures of this project: dark glass, and a thin rim from blue over pink to purple. The rim is only where it matters: on panels, menus, dialogs, the main button, and on what has the keys. All else stays quiet.

## How a project uses them

    load("ui.js");
    const name = ui.field({ label: "Name", value: "Hanna" });
    const save = ui.button("Save", { main: true, does: () => ui.dialog({ title: "Saved", text: name.value }) });
    ui.app(ui.column([name, save], { pad: 20 }));

Nobody writes a colour, a size or a place. They come with the components.

## How a project gives them another look

    ui.theme.main = "#00b0ff";                                // all of them
    ui.button("Remove", { style: { main: "#ff5e87" } });      // only this one

The last page of the gallery does this by a click: colour, corners and size of the letters.

![The page on which the look is changed](pictures/ui-look.png)

## Each of them

**Button.** One on a page is the main one.

![Button](pictures/ui-button.png)

**Text field.** With a cursor, marking, undo and paste. Copying out of it does not work yet.

![Text field](pictures/ui-text-field.png)

**List.** It scrolls, by hand and by keys.

![List](pictures/ui-list.png)

**Table.** A list with columns.

![Table](pictures/ui-table.png)

**Menu.** In a bar at the top, or opened at a place.

![Menu](pictures/ui-menu.png)

**Dialog.** It asks before all else.

![Dialog](pictures/ui-dialog.png)

**Panel and layout.** Rows and columns that follow the size of your pane. There is a plain **label** too.

![Panel and layout](pictures/ui-panel.png)

# The parts of a map

You asked for these too. The map beside the phantom is built from them, and from nothing else.

    load("ui.js"); load("map.js");
    const shop = ui.session({ name: "shop", state: "working", x: 20, y: 90 });
    const basket = ui.session({ name: "basket", state: "blocked", age: 47, x: 500, y: 40 });
    stage.add(ui.link(shop, basket, { state: "blocked" }), shop, basket);

![A small map from the parts](pictures/map-all.png)

**Session.** The card, in each state, as a line, a card or large.

![Session](pictures/map-session.png)

**Link.** It follows both ends, also in your hand. Small lights run along it when something happens.

![Link](pictures/map-link.png)

**Orb.** It stands still, and turns for a moment when something happens.

![Orb](pictures/map-orb.png)

**Board.** A project with its sessions as lines.

![Board](pictures/map-board.png)

**Waiting mark, with its age.**

![Mark and age](pictures/map-mark.png)

**Counts.** How many stand how, in one row.

![Counts](pictures/map-counts.png)

## What it is

JavaScript on top of the engine: 389 lines for the components of applications, and a second file for those of maps. **All of it is in main since 26 December 2026,** as you said. How to use each is in [lib/ui.md](../../../../lib/ui.md) and [lib/map.md](../../../../lib/map.md).

**What do you not like?** One word for each is enough, such as "menu: too dark".
