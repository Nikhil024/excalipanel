# Diagrams in the editor

A diagram isn't stored as elements. `view::project` makes them from the model, the ordinary `Editor` and canvas show and
change them, and `view::absorb` tells what was changed, as commands for one transaction. After that they're made anew.
So every gesture of a drawing also works on a diagram, and the model stays the only place where anything is kept.

| Element | Id | `customData.excalipanel` |
|---|---|---|
| The box of an object | That of the placement | `{ "placement", "object" }` |
| The line of a connection | That of the edge | `{ "edge", "connection" }` |
| The name of either | The same with `-name` | `{ "role": "name" }` |
| Type, caption, icon, status, tags | The box's with `-<role>` | `{ "of": <box>, "role" }`. Locked, and made again when the box moves |
| The lines of its shape, such as those of a drum | `<box>-form-<n>` | The same |
| The key | `diagram-key`, and that with `-<n>` | `{ "role": "key" }`. Only its place is stored |
| Anything else | Its own | Whatever it has. It's the user's drawing, kept in `drawing` and `under` |

| Done in the editor | Becomes |
|---|---|
| Moved, sized, reordered, restyled, grouped or locked a box | `patch` of the diagram's placement |
| Typed another name | `patch` of the object or connection. An empty name for an object is refused |
| Deleted a box or a line | `unplace` or `hide`. Never `delete` |
| Bent, rerouted or restyled a line, moved its label | `patch` of the edge |
| Changed arrowheads | `patch` of the connection's `direction` |
| Drew a line between two boxes, or moved an end to another box | A `Wish`: the user says which connection it is. Nothing is left if that's cancelled |
| Drew a line from a box to nowhere | A `Wish` to connect it to something new |
| Pasted boxes from another diagram | `place`, unless the object is there already. Objects of another project become plain shapes that stay together |
| Rotated a box, gave it a link, another font, sharp corners or another kind of arrowhead | Nothing: it's refused, with a message |
| Moved or deleted the key | `patch` of `key` |
| Dragged an app from the tree to a deployment diagram | A new instance of it on the node there, and `place` |
| Everything else | `patch` of `drawing` and `under`, with the elements as they are |

Elements with a malformed `customData.excalipanel` count as drawn. They aren't changed, and `view::strangers` lists them.

`Session` has the one model of an open project for all of its tabs. Its undo is a list of change sets, not of scenes, so
a tab that hasn't been in front for a while can't bring back anything old.

## Tabs, saving and undo

`App::projects` has the open projects, each with its `Session` and its recovery file. A tab with `App::arch` set shows a
diagram of one. Its `Editor` only has the elements that were made last. `App::sync` runs whenever nothing is being drawn or
typed, and before anything that needs the model: it absorbs what was changed, or makes the elements anew if the project
has another `Session::state`. Ordinary drawings don't come through any of this.

- Saving writes to a temporary file, syncs it, and puts it in the place of the old one. It's for all tabs of the project
- The recovery file is written like that of a drawing, at most every 3 seconds and only for unsaved changes
- Closing a tab asks only if it's the last one of a project with unsaved changes. Quitting asks once for each project
- Without a diagram in front there's nothing to draw on: tools and pasting say so, and AI apps get an error
- AI apps draw on a diagram as the user does. Whatever else they do with the tools for drawings goes through `App::cant_keep`, which only lets it
  pass if the user allows changes. Lines between objects are refused, as only the user can say what they stand for.
  Their `undo` only works while theirs is the last step of the project
- Marks never get into drawings: `loosen` takes them off what's pasted, opened or taken from the library
- Undo takes back the last step of the project, whichever diagram it was on. The history of `Editor` isn't used on a diagram
- Filters are only a way to look: `App::look_after_filters` puts how much is seen of each element in `Editor::veil`. The
  canvas, clicks and exports go by it. No element, and nothing of the model, is changed
- `carry_out_asking` is for whatever the user does that could take away what steps of flows are about. AI apps can't answer,
  so for them that's refused
- What's in view on a diagram is noted when the project is saved. Looking around isn't a change
