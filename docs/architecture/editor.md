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
| Pasted boxes from another diagram | `place`, unless the object is there already. Objects of another project become plain shapes |
| Everything else | `patch` of `drawing` and `under`, with the elements as they are |

Elements with a malformed `customData.excalipanel` count as drawn. They aren't changed, and `view::strangers` lists them.

`Session` has the one model of an open project for all of its tabs. Its undo is a list of change sets, not of scenes, so
a tab that hasn't been in front for a while can't bring back anything old.
