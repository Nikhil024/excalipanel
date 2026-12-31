# All objects and connections

**Objects** and **Connections**, at the top of the model at the side, show all there is in a table, also what's on no
diagram. `Esc` lets go of the rows that are chosen, and then leads back to the diagram. **Import…** at the top reads a [file](exchange.md).

![The table of objects](screenshots/81-objects-open.png)

## Finding things

- Objects are in a tree. Click the arrow before a name to see what's in it, or use the two buttons after the search for all. With `Shift` the arrow, and the keys `Right` and
  `Left`, open or fold all that's in there too
- The search looks at names and captions, and for connections also at what they join
- What fits is shown with what it's in, which is dimmed. Open that to see the rest of it too
- The lists below the search filter by type, by [what kind of an app or store it is](c4.md#what-kind-of-an-app-or-store-it-is), status, tags, technology, team and more. All of them have to fit
- Nodes and instances are below the environment they're in. The lists for these types are there once there are any
- For connections, **From**, **To** and **At** also find what's inside an object: those from Shop are also those from its API
- Click the head of a column to sort by it, and again to turn the order around. Objects are sorted within what they're in
- By **Tags**, those with the first tag come first, in the order that tags have on their page. Those without any are last

With several domains there's a list to choose one, or all. It's the same for all pages, and at first it's the domain of the
diagram you came from.

![Objects by their tags](screenshots/689-objects-by-tags.png)

## What's missing

**Missing** counts what has no caption, no description, no technology, no team or no diagram, in the domain that's chosen.
Click one to see only those, and a second one for those that miss both. Once you fill it in, the row is gone from the list.
Groups aren't counted.

![Without a description, and on no diagram](screenshots/91-gaps.png)

## Changing things

Click a row, and the part at the right is the same as at the side of a diagram. With `Ctrl` you choose several, and with
`Shift` all from the last one to there. `Ctrl+A` chooses all that are shown, and the arrow keys go up and down.

What you do with several is one step to undo. If it can't be done for one of them, it isn't done for any, and you're told why.

| | |
|---|---|
| Status, tags, technologies, teams | For all that are chosen. `Risk 1/3` means that one of three has it. Click it to give it to all |
| Goes through | For connections |
| Duplicate | Objects, with what's in them and the connections in there. The copies are on no diagram |
| Remove from all diagrams | They stay in the model |
| Delete from the model, or `Del` | You see first what goes with them |

![What goes with two systems](screenshots/90-delete-several.png)

**New object** adds one without a diagram. It's next to the one that's chosen, unless you say otherwise.

## Where something is

Below what's known of it are the diagrams it's on. Click one to go there: it's selected, and in view. A double click on a
row goes to the first of them. The number of connections of an object leads to these, and the ends of a connection lead to
the objects.
