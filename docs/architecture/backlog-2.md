# The second backlog

What's asked for after the [first one](status.md): accounts and PostgreSQL for the server, all of C4, motion, what IcePanel has and this hasn't, and what Archyl has.
Both products were compared with the code of this one in December 2026, by what they say in public. Nothing of theirs was opened, taken apart or copied: their terms don't allow that, and
it isn't needed. The behaviour is described here in other words, and is built and drawn anew.

**State:** done, being made, next, later, or not. Each one that's done has its tests and pictures named in the document that it links to.

## Phase 6

| | What | State |
|---|---|---|
| P01 | [Accounts with a password](accounts.md), without an identity provider | done |
| P02 | [PostgreSQL](postgres.md) in place of the file, if that's wanted. Moving there and back | done |
| P03 | [C4](c4.md): system landscape, code, deployment with environments, dynamic and sequence diagrams, kinds of apps and stores, a key | done |
| P04 | [Motion](motion.md): connections that drift, soft focus, gliding, flows that play by themselves, a time-lapse of versions | done |

### What IcePanel has and this hadn't

About 450 things that its documentation says were looked for. About 400 were here. These weren't, or only partly:

| | What | State |
|---|---|---|
| G01 | The shape of new lines that an admin sets is what new lines get. It was kept, and nothing used it | done |
| G02 | An object of another domain says on the diagram which one that is | next |
| G03 | Round buttons at the edges of an object, to draw a connection from there | next |
| G04 | Pointing at the mark for going in lists the diagrams in there | next |
| G05 | The connections of an object at its side: direct, lower, in and out | next |
| G06 | Sender and receiver can be changed at the side, also of a connection that's on no diagram | next |
| G07 | The dependencies of a queue or topic have what goes through it | next |
| G08 | What's known of a dependency can be changed where it's shown | next |
| G09 | The list for adding objects can be narrowed: on this diagram, inside of this, other domains | next |
| G10 | Diagrams that were seen or changed last, in the menu on a diagram | next |
| G11 | A diagram's own menu makes a copy of it, moves it, and says when it was changed | next |
| G12 | Another click on the name of what's selected renames it | next |
| G13 | The short text says when it gets too long for a diagram | next |
| G14 | Objects in order of their tags | next |
| G15, G16 | Diagrams and flows in order of who worked on them, and of how often they were seen and changed in a time | next |
| G17 | A flow is copied as text, PlantUML or Mermaid from the list | next |
| G18 | What's pinned is so for everybody on a shared landscape | next |
| G19 | What everybody saw and changed most is on the overview in the app | next |
| G20, G21, D05 | A number for how complete and how right a landscape is | next |
| G22 | Links to code are checked, and it's said when what they lead to is gone | later, with D01 |
| G23 | `Esc` and `Shift` in tables | next |
| G24 | What's selected in the model viewer can be changed there | next |
| G25 | What a domain is about is in the list of domains | next |
| G26 | Tags and groups are made where they're used | next |
| G28 | A technology has addresses for its documentation and its news as well | next |
| G29 | It asks when a technology is odd at that level | next |
| G30 | A technology is filled in from its web page | later |
| G31 | The titles of all steps are on the diagram, if that's wanted | next |
| G32 | A key goes from changing a flow to playing it and back | next |
| G33, G34 | An import is offered where there's little yet, and at the tables | next |
| G35 | Files made with IcePanel's own instructions have their technologies and icons | next |
| G36 | The server hands out the schema, for editors of YAML: [where](exchange.md) | done |
| G37, G38 | More columns in CSV: links, and more of both ends of a connection | next |
| G39 | How many comments are open on a diagram, in its bar | next |
| G40 | A pinned comment shows its text on the diagram | next |
| G41 | A new link opens where whoever made it was looking | next |
| G42, G43 | The people of a team at an object, and inviting somebody from a landscape | next |
| G44 | Somebody who isn't an admin can look after bills | done |
| G45 | People are filtered by more than their name | done |
| G46 | A shared landscape is copied within its organization with one button | done |
| G47 | Suggested texts also work in the browser | later |
| G48 | Skills to install for coding agents | with D09 |
| G27 | Logos of products | not: they're others' marks. Own pictures can be used |
| G49 | SDKs in the registries of npm and Maven | needs an account there |

## Phase 7: what Archyl has and this hasn't

| | What | State |
|---|---|---|
| A01 | [Kinds of relationships](insights.md#kinds-of-connections), such as calls, reads from, publishes to | done |
| A02 | API contracts: OpenAPI, gRPC, GraphQL, AsyncAPI and MCP, with something to read them with, at the objects they're of | next |
| A03 | Event channels with who produces and who consumes | next |
| A04 | Environments and releases, what runs where, and the four numbers of DORA | next |
| A05 | [A technology radar](insights.md#the-radar-of-technologies), by use and by decision, and a check of what a project depends on | done |
| A06 | [A map of who owns what](insights.md#who-owns-what), how much is owned, and what lies between teams | done |
| A07 | [Findings](insights.md#findings): rings, single points of failure, too many connections, outsiders at a database, with limits that can be set and reasons to leave one | done |
| A08 | Documents of their own with attachments, at objects. Links between all of these | next |
| A09 | Proposals are reviewed: approved, or changes asked for, and nothing goes in without, if that's wanted | next |
| A10 | Tasks from comments, following, and a digest by mail | next |
| D01 | What the model says against what's in the code: a number, what's gone, what's new, over time | next |
| D02 | Rules for the model and for code, with collections of these, checked by a program that CI can run | next |
| D03 | The whole model as YAML to write by hand, in several files, with what's gone taken out | next |
| D04 | Import from Structurizr, LikeC4 and Backstage | next |
| D06 | A program for the command line: search, impact, why a file is there, who to ask, `CODEOWNERS` | next |
| D07 | What runs in Kubernetes against what the model says | later |
| D08 | A memory at objects: what one has to know, with a map and a review | later |
| D09 | Sessions of coding agents: who works on what, what they have to know, and what they left | later |
| D10 | Boards that several people draw on, on the server | later |
| D11 | Messages for Slack, Teams and Discord | later. Their own bots need accounts there |

**Not made here:** agents that are run by the server and pay-as-you-go for AI, which are the business of whoever hosts it for others. Datadog, New Relic, PagerDuty and the like can only be tried with accounts there.
