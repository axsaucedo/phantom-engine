# Early Godot 2D: what it is and what we could take

The question: how does the 2D core of early Godot work, and what is the smallest part of it that serves a map of boxes and lines with drag, pan, zoom and animation?

I read the source of tags `1.0-stable` (commit `7eb5d04`) and `2.1-stable` (commit `c5e2c83`), online. **Nothing was downloaded, built or run.** Every statement about Godot below comes from the code at the link beside it. Line counts for our own version are my estimates, and so is everything under "What we could take".

## What a node is

A node is a named object with one parent and an ordered list of children ([node.h, 1.0](https://github.com/godotengine/godot/blob/1.0-stable/scene/main/node.h#L69)). The order matters twice: it is the drawing order and, backwards, the picking order. When a branch joins the tree, a parent hears "enter tree" before its children, but "ready" after them, so a parent can count on its children being there ([node.cpp](https://github.com/godotengine/godot/blob/1.0-stable/scene/main/node.cpp#L140)). While such a walk runs, adding and moving children is refused with an error.

The rest of the class is for a game editor: groups, owners, pause modes, paths, saved scenes, scripts.

Two layers sit on top. `CanvasItem` is a node that can be drawn. `Node2D` is a `CanvasItem` with a position, an angle and a scale.

## How a transform goes from parent to child

Each `Node2D` keeps position, angle and scale, and makes one 2x3 matrix of them ([node_2d.cpp](https://github.com/godotengine/godot/blob/1.0-stable/scene/2d/node_2d.cpp#L125)). The place on screen is the parent's global matrix times its own.

That product is worked out only when somebody asks, and then kept ([canvas_item.cpp](https://github.com/godotengine/godot/blob/1.0-stable/scene/2d/canvas_item.cpp#L196)). Moving a node marks it and everything below it as out of date, and stops early where that is already so ([_notify_transform](https://github.com/godotengine/godot/blob/1.0-stable/scene/2d/canvas_item.cpp#L624)).

Pan and zoom are one more matrix, the canvas transform of the viewport, in front of all others. No node changes when the camera moves.

## How drawing is asked for and kept

A node never draws when it likes. It calls `update()`, which sets a flag and queues one call; a second `update()` before that call does nothing ([update](https://github.com/godotengine/godot/blob/1.0-stable/scene/2d/canvas_item.cpp#L380)). When the queue runs, the old commands of that node are cleared and its `_draw` runs ([_update_callback](https://github.com/godotengine/godot/blob/1.0-stable/scene/2d/canvas_item.cpp#L146)). Calling `draw_line` anywhere else is an error.

`draw_line` paints nothing. It adds a small record (from, to, colour, width) to a list that belongs to the node ([visual_server_raster.cpp](https://github.com/godotengine/godot/blob/1.0-stable/servers/visual/visual_server_raster.cpp#L3539)). Each frame, the renderer walks the tree, multiplies matrices and opacity, skips what is outside the view, and replays the lists ([_render_canvas_item](https://github.com/godotengine/godot/blob/1.0-stable/servers/visual/visual_server_raster.cpp#L6193)).

So a node that only moves is never asked to draw again. Its matrix changes and its list stays.

**What this means for us (inferred).** Godot keeps commands, not pixels, because a graphics card replays them for almost nothing. We draw on the processor, where the replay is the costly part and glow the worst of it. The idea to keep is "moved" and "changed" as two different things. What we store for an unchanged box should probably be its finished pixels, not its commands. Spike 3 can tell.

Children draw over their parent unless marked "behind parent", and later children over earlier ones. I find no z number in `Node2D` in 1.0; in 2.1 it is there ([set_z](https://github.com/godotengine/godot/blob/2.1-stable/scene/2d/node_2d.cpp#L322)).

## How input finds the node under the pointer

An event goes first to every node that asked for all input, then to the interface controls, then, if nobody took it, to "unhandled input" ([viewport.cpp, 2.1](https://github.com/godotengine/godot/blob/2.1-stable/scene/main/viewport.cpp#L2439)). In 1.0 the control part lives in [control.cpp](https://github.com/godotengine/godot/blob/1.0-stable/scene/gui/control.cpp#L755) and works the same way.

Picking is a walk through the tree, last child first, children before their parent ([_gui_find_control_at_pos](https://github.com/godotengine/godot/blob/2.1-stable/scene/main/viewport.cpp#L1692)). At each node the pointer goes through the inverse of the matrix, and the node answers `has_point` in its own coordinates. The first yes wins. It is the drawing order backwards, so what is on top is what you hit. The walk does not look at z.

Three rules in the same file are worth having:

- **The press owns the pointer.** The control that got the press gets all motion and the release, wherever the pointer goes ([line 1806](https://github.com/godotengine/godot/blob/2.1-stable/scene/main/viewport.cpp#L1806), [line 1967](https://github.com/godotengine/godot/blob/2.1-stable/scene/main/viewport.cpp#L1967)).
- **Drag and drop starts after 10 pixels,** counted from the press ([line 1948](https://github.com/godotengine/godot/blob/2.1-stable/scene/main/viewport.cpp#L1948)).
- **An unhandled event climbs to the parent,** changed to the parent's coordinates on the way, until one stops it. The wheel cannot be stopped ([_gui_call_input](https://github.com/godotengine/godot/blob/2.1-stable/scene/main/viewport.cpp#L1600)).

Plain `Node2D` objects take no part in this walk. They are picked by physics shapes, through a separate path ([line 503](https://github.com/godotengine/godot/blob/2.1-stable/scene/main/viewport.cpp#L503)). We do not want that split.

## How signals work

An object keeps a table from signal name to a list of (target object, method name) ([object.h](https://github.com/godotengine/godot/blob/1.0-stable/core/object.h#L342)). `emit_signal` copies the list, then calls each target in turn, at once ([object.cpp, 2.1](https://github.com/godotengine/godot/blob/2.1-stable/core/object.cpp#L1148)). The copy is there so that a target may disconnect, or be deleted, in the middle. A connection can carry extra arguments, wait until the queue runs (deferred), or fire once.

Names are strings and calls are looked up while running, because scripts and the editor need that. Rust can do without: an enum of events and one `match` say the same, and the compiler checks them.

## The Tween of 2.1

A tween is a node with a list of running changes: object, property, start, end, seconds, curve, delay. Each frame it adds the elapsed time, works out the value, sets the property, and signals start, step and completion ([_tween_process](https://github.com/godotengine/godot/blob/2.1-stable/scene/animation/tween.cpp#L532)). It is 1568 lines, mostly to handle every value type and every form of call.

A plain tween has a fixed start. If the target changes halfway, a new one starts from rest and the motion shows a kink. `what-exists.md` describes a spring that avoids this.

## GraphEdit: Godot's own node graph

It is in 2.1 and not in 1.0 ([graph_edit.cpp](https://github.com/godotengine/godot/blob/2.1-stable/scene/gui/graph_edit.cpp), 934 lines, and [graph_node.cpp](https://github.com/godotengine/godot/blob/2.1-stable/scene/gui/graph_node.cpp), 628).

**Drag.** On press it finds the box, remembers the pointer and the start position of every selected box. On motion each box gets `start + (pointer now - pointer at press) / zoom` ([line 548](https://github.com/godotengine/godot/blob/2.1-stable/scene/gui/graph_edit.cpp#L548)). It always counts from the press and never adds up small steps, so nothing drifts. There is no threshold. A press also raises the box.

**Connections.** They are not nodes. They are a list of (from, port, to, port), all drawn by one top layer as a curve of 20 short straight pieces ([_draw_cos_line](https://github.com/godotengine/godot/blob/2.1-stable/scene/gui/graph_edit.cpp#L436)). When any box moves, that one layer redraws all lines, so lines follow with no bookkeeping. A port is hit within half the width of its icon. While you pull a new line, it snaps to a port that fits, and brightens.

**Pan** is the middle button, or space with the left. **Zoom** has buttons only and keeps the middle of the view still ([set_zoom](https://github.com/godotengine/godot/blob/2.1-stable/scene/gui/graph_edit.cpp#L769)). The wheel is commented out, with the note "too difficult to get right" ([line 740](https://github.com/godotengine/godot/blob/2.1-stable/scene/gui/graph_edit.cpp#L740)).

I think the reason is visible in the code: there is no camera here. Pan and zoom write a new position and scale into every box ([_update_scroll_offset](https://github.com/godotengine/godot/blob/2.1-stable/scene/gui/graph_edit.cpp#L114)), and scroll bars with limits hold the offset. With one camera matrix, zoom at the pointer is three lines.

## What we could take

| Piece | What it does for the map | Lines, estimated |
|---|---|---|
| Tree of nodes, kept in one list, with parent and ordered children | A group moves its boxes; raise a box | 120 |
| Matrix from parent to child, move and scale only | Everything else stands on it | 30 |
| Draw list for a node: fill, stroke, path, text, glow | One way to describe a picture | 120 |
| "Moved" and "changed" flags | Do not redo what did not change | 20 |
| Camera: pan, zoom at a point, fit all | Pan and zoom | 60 |
| Picking, backwards through the drawing order | Hover, click | 50 |
| Pointer: press owns it, threshold, cancel with Escape | Drag that feels right | 120 |
| Lines as a list, drawn and hit by one layer | Lines that follow | 80 |
| Tween or spring, for numbers and colours | Settle in 200 ms | 80 |
| Events as an enum | What signals do | 20 |

Together about 700 lines, without the terminal side and the rasteriser.

**Not needed for this map:** scripts, scene files, the editor, groups, pause modes, node paths, physics picking, tooltips and modal windows, control layout and themes, materials and lights, z numbers, rotation, signals by name.

## Options, for the owner

**A. No tree.** A list of boxes, a list of lines, a camera, picking, tweens. About 500 lines. The least there is. A group of boxes, or a badge on a box, is then special code each time.

**B. A small tree.** The whole table above, about 700 lines. Groups, badges and labels are just children. It is Godot's idea without its machinery. New kinds of node are written in Rust.

**C. Early Godot for real.** B plus signals by name, a scene file, enter and ready, z, and rotation. I guess 2000 lines or more, and a script language comes on top of that. Worth it only if other people, or agents, should build scenes without writing Rust.

A can grow into B at some cost, since positions change from absolute to relative. B can grow into C without that.
