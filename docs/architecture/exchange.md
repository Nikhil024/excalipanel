# Import and export

**Export…** is in the menu of a diagram's name, in the menu of the landscape and among the commands. You choose what, and as
what. The window only offers what goes together, and never gives more than you asked for.

![Exporting a picture](screenshots/142-export-a-picture.png)

## What goes into what

| | Landscape | Domain | Object | Diagram | Flow |
|---|---|---|---|---|---|
| PDF, web page, Markdown, llms.txt | Yes | Yes | Yes | Yes | Yes |
| PNG, SVG | | | | Yes | On its diagram, or as a dynamic or sequence diagram |
| Mermaid (C4) | | | | Yes | As a dynamic or sequence diagram |
| Drawing (Excalidraw) | | | | Yes | |
| Model (JSON) | Yes | Yes | Yes | Yes | Yes |
| Tables (CSV), dependencies (JSON) | Yes | Yes | Yes | Yes | Yes |
| [Model by hand (YAML)](by-hand.md), Structurizr DSL | Yes | | | | |

- A domain or an object has all that's inside it, the diagrams of these, and each connection with an end in it
- A diagram has what's shown on it. A flow has what its steps are about
- What's outside is only named, and only where something inside leads to it: `references` in the JSON, **Not in here** in a
  document. Everything else is left out

### Tables

Each object has a row, and so has each connection. New columns only ever come at the end:

- Objects end with `link`. On a server it's where people who may see the landscape find the object: `https://…/landscapes/{id}?object={id}`. That page hands it on to the app or
  the editor in the browser, which go to where it's drawn, or to its row. A file has no address, so the column is empty
- Connections end with what's known of both ends: `sender_external`, `sender_tags`, `sender_technologies`, and the same for `receiver`

## Documents

![A report on paper](screenshots/147-printed.png)

All of them are made from the same report, so they have the same in them: diagrams, objects below what they're in, flows with
their steps, and connections. Each names what it's connected with and leads there. **With what's remembered**
adds the [memories](memory-and-sessions.md) about it.

| | Pictures | Links within | Other |
|---|---|---|---|
| PDF | Yes, with a legend | Yes, with chapters at the side | The text can be searched and copied. Upright or on its side, A3 to Tabloid |
| Web page | Yes | Yes | One file. No scripts, and it fetches nothing |
| Markdown | No | Yes | |
| llms.txt | No | No | Short: only the first paragraph of each description |

What you wrote is Markdown, and nothing else: HTML in it stays text. Links only lead to web pages, and to mail addresses if
private things aren't left out.

## Pictures

- **As it's filtered now** leaves out what's hidden, and dims the rest as on the screen. What's hidden is in no part of the
  file
- **With a key** adds [what shapes, colours and lines mean](c4.md#the-key). A diagram that has a key always takes it along
- For a flow, the diagram is shown with the numbers of the steps. **Way through it** only shows one of its paths
- **Put the drawing in it** is off at first. With it, whoever gets the picture can open it in Excalidraw and read all names
- Pictures can be up to 16,000 pixels wide, and have 120 million in all

The exports in the File menu work on diagrams too, for PowerPoint for example. They also leave out what's hidden.

## Versions and proposals

![Exporting a version](screenshots/168-export-a-version.png)

**From** is there once a project has a version or a proposal. All formats can have these.

- The name and the revision go along: below the title of a document, below a picture, as `source` in JSON, and in the name of
  the file for tables
- If the version or proposal was deleted meanwhile, there's no file. You never get how things are now in its place
- The history itself, other versions and other proposals never go along, and nothing leads to them

## Leaving out what's private

That's on at first. It takes out paths on your computer, mail addresses, and links with a key or a password. It looks at how
things are written, so **read what you give away**. It can't know that a name is a secret. Decisions are only in
documents: those about the part you chose, and only accepted ones or what took their place. Drafts and rejected ones are in there
only if private things aren't left out, and proposals never are, not even by name. What's unknown to
this version of the app never go along, and names in pictures stay as they are.

## What gets lost

| Format | Is lost |
|---|---|
| Model (JSON) | What's only drawn, routes that were bent by hand, colours, pictures, decisions, versions, files attached to documents, where things are in the code, and rules. `omitted` in the file counts most of these |
| Model by hand, Structurizr DSL | [See there](by-hand.md#what-isnt-in-it) |
| CSV | Diagrams, flows and links of technologies. Contracts and channels have tables of their own, without the texts of contracts and schemas. A table is flat, with several values in a cell apart by `;` |
| Drawing | What it means: elsewhere there are only shapes, arrows and texts. With **Have this project know its objects again**, this project still does |
| PNG, SVG, PDF, PowerPoint | The same, and texts are shapes in SVG and PowerPoint shapes in PowerPoint |
| Documents | Where things are on a diagram, other than in its picture |
| Mermaid (C4) | Where things are, colours, tags, statuses and what's drawn. [Read again](#c4-diagrams-of-mermaid), it's the same objects and connections |
| Mermaid and PlantUML of a flow | See [flows](flows.md#copying-as-text) |

**None of these is a backup.** Only the `.excalipanel` file has everything.

## Import

![What an import would do](screenshots/125-import.png)

**Import a model…** in the menu of the landscape takes YAML or JSON, as a file or as text. That can also be a
[model that's written by hand](by-hand.md), or one of [Structurizr, LikeC4 or Backstage](by-hand.md#from-other-tools). What follows is about our
format for programs. First you see what would be added and
changed, and what's wrong, each with its line. If anything is wrong, nothing is done. An import is one step to undo.

- `exchange-3.json` is the [schema](exchange-3.json). A server hands it out at `/schemas/landscape.json`, so that an editor helps with a YAML file that begins with
  `# yaml-language-server: $schema=https://diagrams.example.com/schemas/landscape.json`. And **Show an example** shows what it looks like
- Version 2 has environments, nodes, instances, code, kinds of apps, [kinds of connections](insights.md#kinds-of-connections), and `docs` and `news` of technologies. A file without these says version 1, as before, and both are read. Version 3 has [contracts, channels and documents](contracts-and-documents.md), and is only written if there are any. An instance is of the
  `type` `instance`, on a node as its `parent`, and says what it's one `of`
- What has the `id` of something you imported before can be updated or left alone. Names alone are never matched
- If something is on diagrams and goes elsewhere, its lines go along, and you see what becomes of them first
- If something with the same `id` is in another place here, it's listed that it moves, as it may be something else
- An object isn't put on any diagram by it, and diagrams and flows in the file are passed over. The page counts them
- YAML has anchors, tags and several documents. None of these are read, and what's too deep or too large is refused

### C4 diagrams of Mermaid

The same page reads `C4Context`, `C4Container`, `C4Component`, `C4Deployment` and `C4Dynamic`, also several in one document and next to other Mermaid. They become objects, connections and a diagram each. All other
Mermaid is only drawn as shapes, by **Mermaid to Excalidraw** as before.

![A C4 diagram that's imported](screenshots/204-import-c4.png)

| In the code | Becomes |
|---|---|
| `Person`, `System`, `Container`, `Component`, with `_Ext` for external ones | An actor, a system, an app, a component |
| `ContainerDb`, `ContainerQueue` | A store that's a database or a queue |
| `Deployment_Node`, `Node` | A node of the environment that the title has in brackets at its end, as in `Shop (Live)`. Without one it's Live. A name that a title can't have is also in a comment after it, `%% environment: "Live; EU"` |
| What's in a `Deployment_Node` | An instance of the app, store or system with this name in the code, or else with the same name |
| `C4Dynamic` with `RelIndex` or `Rel` | A diagram with a flow. Lines that answer end in `(response)` |
| `System_Boundary`, `Container_Boundary` | The system or app that things are in. With only systems in it, a group |
| `Enterprise_Boundary`, `Boundary` | A group |
| `Rel` and its directions, `Rel_Back`, `BiRel` | A connection. Where the line goes is up to the layout |
| The technology, the description, `$link` | Technologies, one for each between commas, the caption, a link |

- The names in the code are kept as external ids. So a container diagram that uses the names of an earlier context diagram is about the same
  things, and adds what's inside them. Names such as `db` are easily used for something else in another file: you're told if something
  would get another name, another type or another place by it. In one document, a name for things in two places stops the import
- Where two diagrams describe the same thing in other words, the first one counts, and you're told
- A container has to be in a `System_Boundary`, and a component in a `Container_Boundary`, unless the model knows it already. If not,
  nothing is imported
- A `C4Deployment` doesn't say which system its containers are in. So import it together with the `C4Container` diagram, or after that
- Large diagrams, with more than 250 things or 600 lines, are put in rows and not in layers
- `Update…` lines and the like are passed over, and listed with their line. Anything else that isn't known stops the import
- Importing the same again adds nothing. A diagram with the same title in the same place gets what it doesn't have yet

### Drawings

**Bring in a drawing…** adds an Excalidraw drawing to a diagram. For each shape and arrow you say which object or connection
it is, a new one, or only a drawing. The app only guesses if the shape says that it came from this project.

### IcePanel

A file with `modelObjects` and `modelConnections` is read as one of IcePanel's, by what's public about its API and import
format.

**That was only tried with files made up for the tests, never with a real one.** So compare the outcome. Domains, objects,
groups, connections, tags (also those within their groups), technologies and teams are taken over. Diagrams and flows aren't, as there's no layout to go by:
the page counts them, and all fields that it doesn't know.

Files that somebody had an AI make with IcePanel's own instructions name technologies by the ids of IcePanel's catalog, and an icon by `icon.technologyId`:

- A technology that the file describes, in `technologies` or `catalogTechnologies`, has its name and addresses
- An id that reads like something in our own catalog, such as `NodeJS`, is that
- Any other id becomes a technology that's called by the id, so that all that use the same one still do. Rename it once, or **replace it everywhere** by another one. The page says how many there are
- The technology of the icon comes first at the object, which is what gives it its icon here. An icon with a picture is counted and left out

**What isn't known:** what these ids look like, and the schema itself, as its text isn't in the documentation. The field names are those that the documentation mentions, and what its API has in public.

![Technologies by their ids](screenshots/696-technologies-by-their-ids.png)

## Where there's little yet

The overview offers an import as long as a landscape has fewer than 20 objects, 10 connections and 3 diagrams, and you may import. Close it, and it isn't offered there again.

![An import is offered](screenshots/695-an-import-is-offered.png)
