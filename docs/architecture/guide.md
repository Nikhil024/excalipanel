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

### Examples

**Architecture examples** on the home page, or **Start with an example** where a new project is begun, has twelve of them. The first one, **Online store, to explore**,
is the one to begin with: it has a past to compare with, a proposal to look at and merge, decisions, contracts, channels, documents, and a note on what to try. The others are a
small shop, a news reader, an architecture tool, an online store, a marketplace, bank transfers, a low-code builder,
microservices, events, deployment and networks. Each has diagrams of several levels, tags, teams, technologies and flows to play.

![The examples](screenshots/460-an-example-to-explore.png)

![The one to begin with](screenshots/461-start-here.png)

One that you open is a project of your own. Opening it again gives another one, which has nothing to do with the first.

## Objects

| Kind | What it is | Is in | Has inside |
|---|---|---|---|
| Actor | Somebody, or something, that uses it | A domain | Nothing |
| System | A piece of software as a whole | A domain | Apps and stores |
| App | Something of it that runs by itself | A system | Components |
| Store | Where it keeps data | A system | Components |
| Component | A part of an app or a store | An app or a store | Code |
| Code | A class, a function, a table and the like | A component | Nothing |

There are also groups, which only hold together what's in the same place. An app or a store can say what kind it is, such as a web app or a database, and is
drawn like that. Where all of it runs is told with nodes and instances. That, code, and diagrams of the whole landscape are in [the diagrams of C4](c4.md).

To add one:

- Double-click where there's nothing, or press `Shift+A`. Type a name: what's in the model already comes first, and the
  last line makes a new one
- Click a kind at the bottom, or drag it to its place
- Drag one from the model at the side

The list can be narrowed to what's on this diagram, right in what it's about, or in other domains. `Tab` leads to these. On the diagram,
something of another domain says above it which one that is.

![Only from other domains](screenshots/670-only-from-other-domains.png)
![Of another domain](screenshots/671-of-another-domain.png)

An object is on a diagram once. If you add it again, it shows you where it is. Two objects in the same place can't have the
same name, but `DB` can be in Orders and in Billing. Case and extra spaces make no difference.

## Connections

Press `A` and draw an arrow from one object to another. If the model has connections between these two, you can show one of
them, or type what a new one does. There can be several between the same two. If the arrow ends where there's nothing, you
choose or make what's there first.

Or select an object, and drag from one of the round buttons beside it. A click on one asks what it's to be connected with.

![Buttons beside an object](screenshots/672-buttons-beside-an-object.png)

Its name, direction and status are of the connection. The route, the bends and the place of the name are of the diagram.

## The side

![The side for an object](screenshots/29-deprecated.png)

Select one object or connection to change what's known of it. What you type is kept when you press `Enter` or leave the
field. A name that can't be is refused, with the reason below it. **Look on this diagram** has the colours and lines.
A click on the name of what's selected, on the diagram, is for a new one too.

The **caption** is for the diagrams. It's counted while you type, and says when it's longer than 120 characters or doesn't fit in the box. It's kept all
the same.

![Too long for a diagram](screenshots/676-too-long-for-a-diagram.png)

**Connections**, next to **Details**, lists all of an object: direct ones, those of what's inside, and those that go through it. They can be
narrowed by what comes in and what goes out. A click goes to one, and the eye draws it here or takes it off.

![Connections at the side](screenshots/677-connections-at-the-side.png)
![The same in the dark](screenshots/678-connections-in-the-dark.png)

A connection has **From** and **To** at its side, to have it begin or end somewhere else on all diagrams. If it can't be drawn on some of them then, you see that first.

![From and to](screenshots/679-from-and-to.png)

## Going into things

Double-click a system, an app or a store, or a component that has something inside, or click the mark in its corner, which has the number of objects inside. If
there's no diagram in it yet, you're asked whether to make one. The way at the top leads back, to the same place and
selection. In the model at the side, a click opens a diagram, and a middle click opens it in a tab of its own.

If you rest on the mark, all diagrams inside are listed. Click one to go there, or its star to have the mark on this diagram lead to that one from now on. With the
keyboard it's `Down` on the mark.

![The diagrams inside](screenshots/673-what-is-inside.png)

The menu at the name of the diagram has what you opened last and what was changed last, by whomever. It also names, copies and moves the
diagram, and says when it was changed.

![Opened last](screenshots/675-opened-last.png)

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

## Finding things

`Ctrl+Shift+F` searches objects, connections, diagrams, flows and their steps, decisions, contracts, channels and documents, all over the landscape or only on the diagram
in front. Words of what something is in help as well: `db billing` finds the DB in Billing. `Enter` shows it on a diagram, and
`Shift+Enter` in its table.

![Two stores by the same name](screenshots/138-two-stores.png)

The pages at the side show the whole model in several ways:

| Page | Has |
|---|---|
| Overview | What you pinned, opened and changed last, and use most. That's kept on this computer, and isn't in the file. On a server, [pins and use](working-together.md#what-everybody-does) are everybody's |
| Diagrams | All diagrams with a picture, in groups and in the order you want. The first one is where going into something leads. They also go by level, by how many people worked on them, and by [how often they were opened and changed](#by-use-and-people) in a time |
| Objects, Connections | [Tables](inventory.md) |
| Flows | All flows, what leads to them, and which have to be mended |
| Environments | [What runs where](c4.md#what-runs-where), and what's missing in one of them |
| Dashboards | [Tiles with numbers](dashboards.md), how they were over time, lists, notes, and what other programs say |
| Releases | [What was brought where and when](releases-and-reviews.md), what's live in each environment, and four numbers about how that goes |
| Dependencies | What an object is connected with, also through what's inside it, and what goes through a queue or a topic. Click one to change what's known of it |
| Model viewer | The whole model by itself, whether it's on a diagram or not. Open boxes to look inside. **Details** changes what's selected |
| Contracts, Channels, Documents | [What's written next to the model](contracts-and-documents.md): contracts of interfaces and what breaks others, channels with who puts in and who takes out, and pages with files |
| Memory | [What one has to know about a part](memory-and-sessions.md#whats-remembered) and what the model has no place for, as a list and a map, and to ask about |
| Agents | [Who works on what just now](memory-and-sessions.md#sessions-of-agents), and what came of it |
| Health check | [How complete it is, and how right it's thought to be](comments.md#health-check) |
| Tags, Technologies, Teams | [What's known of things](knowledge.md) |
| Radar | [Technologies by use and by decision](insights.md#the-radar-of-technologies), and what a project depends on |
| Ownership | [Who owns what](insights.md#who-owns-what), and what lies between teams |
| Findings | [What's worth a look](insights.md#findings) in how things are put together, and what breaks rules |
| Rules | [What you want to be so](code.md#rules), in the model and in the code |
| Code | [What of the model is in the code](code.md#the-model-against-the-code), and what isn't |

**Fewer pages** at the end of their list leaves the first ones and the one that's open, so that there's more room for the tree. **All pages** brings them back.

![Fewer pages](screenshots/830-fewer-pages.png)

![What goes through a queue](screenshots/681-through-a-queue.png)
![Changed in the model viewer](screenshots/682-changed-in-the-viewer.png)

With several domains, the list to choose one says what each is about, by its description.

![What domains are about](screenshots/683-what-domains-are-about.png)

### By use and people

![Diagrams by use](screenshots/690-diagrams-by-use.png)

Who worked on something is taken from the history. How often something was opened and changed is what you did on this computer, and on a server what everybody did.

## Focusing and hiding

**Filters**, next to the way at the top, or `Alt+Shift+F`, lists the tags, technologies, status, teams and [kinds of connections](insights.md#kinds-of-connections) on the diagram. **Colour by owner** has
everything there in the colour of its [team](insights.md#who-owns-what).

![Future objects of Payments, without a risk](screenshots/132-focused-and-hidden.png)

- Point at one to look, and click to keep it in focus. The rest is dimmed
- The eye hides what has it, with its lines and with all that's inside
- With several in focus, one of each category is enough, and all categories have to fit: Payments **or** Orders, **and** future
- The pin keeps one when you go to another diagram or to the model viewer. Others are only for this diagram
- **New tag…** makes one, in a group there is or in a new one, and gives it to what's selected

That's only a way to look at it. Nothing in the project changes, and it isn't saved.

## More on diagrams

- **Lower connections:** the button with two arrows shows connections between things that are inside. The line is dashed, and
  says which of them it's for
- **Opening an object:** right-click one and choose **Show what's inside here** to have that on this diagram, in a frame
- **Groups:** a frame goes around all of its members on each diagram. An object can be in several, and groups in groups
- **Going through something:** a queue or a broker that a connection goes through is named on its line
- **Copies:** `Ctrl+D` makes another object. Copying and pasting shows the same one again
- **Changing the type** or what something is part of tells what comes with it, and stops if something is in the way
- **Key:** `Alt+K` puts one on the diagram. It has what's on it, and follows
- **Arrange all of it**, in the menu of the diagram's name, puts everything in layers. Names of lines keep apart, and lines go around what's in their way
- **Moving the end of a line** asks whether the connection goes elsewhere, or whether that's another one

| Key | Does |
|---|---|
| `Shift+A` | Finds or adds an object |
| `Alt+1` to `Alt+6` | Adds an actor, system, app, store, component or group |
| `Alt+7` to `Alt+0` | Adds code, a node, infrastructure or an instance |
| `Alt+K` | Puts a key on the diagram, or takes it off |
| `C` | Connects the selected object |
| `Alt+D`, `Alt+F`, `Alt+Shift+F` | All diagrams, the flows, the filters |
| `Alt+P` | From the steps of a flow to playing it, and back |
| `Ctrl+Alt+Down`, `Ctrl+Alt+Up` | Goes into the selected object, and back |
| `Ctrl+Alt+D` | Documentation of what's selected, or of the diagram |

They can be changed in the preferences, and are only for architecture projects.

## What moves

![Marks on connections](screenshots/641-marks-drift.gif)

Marks drift along connections the way these go, what's added or moved goes to its place, and going into a system is a short way there. After
you selected an object for a moment, what has nothing to do with it steps back. **Show its dependencies here** in its menu colours what it needs and
what needs it by how far away that is. All of that is only drawing.

While you only look, a click on an object or a line lights up [what goes through it](motion.md#what-goes-through-something).

**Motion** in the preferences has less of it, or none. At first it's as your computer is set. [Motion](motion.md) has all about it.

## Several landscapes

The menu next to the name of the landscape switches to another one, copies it, or copies all of it into another. Domains can be
added, described and deleted there and in the tree. An object can move to another domain with all that's in it. It stays the
same one, and is still where it was on diagrams.

## More

- [The diagrams of C4](c4.md): landscape, code, deployment and dynamic diagrams, kinds of apps, the key, and the words of C4
- [Flows](flows.md): what happens on a diagram, step by step. They can [play by themselves](motion.md#flows)
- [History, versions, proposals and decisions](history.md), and the [time-lapse](motion.md#time-lapse) of the versions
- [Motion](motion.md): what moves on diagrams, and how to have less of it
- [What runs in Kubernetes](what-runs.md) against an environment of the model, and [dashboards](dashboards.md)
- [Releases](releases-and-reviews.md), and with a server reviews of proposals, tasks, following and a digest by mail
- [Import and export](exchange.md)
- [Shared landscapes](working-together.md), [comments and the health check](comments.md), [links for others](links.md), and [organizations](organizations.md): with a server of
  your own
- [AI in the app](ai.md): explanations, suggested texts and pictures of domain maps, once you turn it on
- [AI apps](agents.md) that read your models, propose parts, or change them if you allow it
- [Tables of all objects and connections](inventory.md), to find, change and tidy up many at once
- [Documentation, links, tags, technologies and teams](knowledge.md)
- [Contracts, channels and documents](contracts-and-documents.md), with files, and names in texts that follow what they name
- [What the model tells you](insights.md): kinds of connections, a radar of technologies, who owns what, and findings
- [Memory, and sessions of agents](memory-and-sessions.md): what one has to know about a part, and who works on what
- [The code and the model](code.md): where things are, rules, and a program for the command line
- [Models as files](by-hand.md) to write by hand, and of Structurizr, LikeC4 and Backstage

## Not there yet

- These texts are only in English. The rest of the app still is in 30 languages
- Fonts and rotation of objects and connections
