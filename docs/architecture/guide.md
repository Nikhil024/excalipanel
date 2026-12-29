# Architecture projects

A project has one model of your software and any number of diagrams of it. An object that's on three diagrams is one
object: rename it on one, and it has the new name on all. Where it is, how big, and in what colours is of each diagram.
It's kept in a single `.excalipanel` file on your computer. Drawings and their `.excalidraw` files are as they were.

## Start

**New architecture project** on the home page, or in the File menu. It asks for three names:

- The **landscape**: everything there is to model
- The first **domain**: a part of it, such as Commerce. There can be more
- The first **context diagram**

![A diagram with three objects](screenshots/05-business.png)

## Objects

| Kind | What it is | Is in | Has inside |
|---|---|---|---|
| Actor | Somebody, or something, that uses it | A domain | Nothing |
| System | A piece of software as a whole | A domain | Apps and stores |
| App | Something of it that runs by itself | A system | Components |
| Store | Where it keeps data | A system | Components |
| Component | A part of an app or a store | An app or a store | Nothing |

There are also groups, which only hold together what's in the same place.

To add one:

- Double-click where there's nothing, or press `Shift+A`. Type a name: what's in the model already comes first, and the
  last line makes a new one
- Click a kind at the bottom, or drag it to its place
- Drag one from the model at the side

An object is on a diagram once. If you add it again, it shows you where it is. Two objects in the same place can't have the
same name, but `DB` can be in Orders and in Billing. Case and extra spaces make no difference.

## Connections

Press `A` and draw an arrow from one object to another. If the model has connections between these two, you can show one of
them, or type what a new one does. There can be several between the same two. If the arrow ends where there's nothing, you
choose or make what's there first.

Its name, direction and status are of the connection. The route, the bends and the place of the name are of the diagram.

## The side

![The side for an object](screenshots/29-deprecated.png)

Select one object or connection to change what's known of it. What you type is kept when you press `Enter` or leave the
field. A name that can't be is refused, with the reason below it. **Look on this diagram** has the colours and lines.

## Going into things

Double-click a system, an app or a store, or click the mark in its corner, which has the number of objects inside. If
there's no diagram in it yet, you're asked whether to make one. The way at the top leads back, to the same place and
selection. In the model at the side, a click opens a diagram, and a middle click opens it in a tab of its own.

## Taking away

- `Del` takes an object or connection off this diagram. It stays in the model, and on the others
- **Delete from the model**, in the menu of the side or with a right click, is for all of them. First you see
  everything that goes with it

![What goes with an object](screenshots/12-delete-preview.png)

`Ctrl+Z` takes back the last step in the project, whichever tab it was in, and says so if it was another diagram.

## Files

All tabs of a project are saved together. If the app ends unexpectedly, unsaved work is there again the next time. A
project from a newer version of the app isn't opened, and isn't changed. What this version doesn't know in a file stays in it.

What you copy from a diagram to a drawing is only shapes there.

## More

- [Tables of all objects and connections](inventory.md), to find, change and tidy up many at once
- [Documentation, links, tags, technologies and teams](knowledge.md)

## Not there yet

- These texts are only in English. The rest of the app still is in 30 languages
- AI apps see a diagram as shapes, not as a model. They can draw on it and change names, but not connect objects
- Links, fonts and rotation of objects and connections
