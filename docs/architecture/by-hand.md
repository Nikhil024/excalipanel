# Models as files

A model can be a text that lies next to the code, is changed in any editor and looked at in a pull request. There's a format for that, and those of
Structurizr, LikeC4 and Backstage are read as well.

- [By hand](#by-hand): how it's written, [again and again](#again-and-again), [what isn't in it](#what-isnt-in-it)
- [From other tools](#from-other-tools), and [to Structurizr](#to-structurizr)
- [Where it's used](#where-its-used), and [limits](#limits)

The [format for programs](exchange.md#import), with ids for everything, stays as it is. Which one a file has is seen from the file.

## By hand

```yaml
excalipanel: 1
name: Shop
teams: [Pages, Orders]
technologies:
  Vue.js: { ring: hold, why: New pages are made with Next.js }
repositories:
  shop: { url: https://github.com/example/shop }
people:
  Customer: Buys things
systems:
  Shop:
    caption: Sells things
    apps:
      Web:
        kind: web-app
        owner: Pages
        technologies: [Next.js]
        at: web
        uses:
          API: Asks for prices
      API:
        owner: Orders
        at: services/api
        uses:
          - Bank: Has it paid
          - to: Orders
            name: Tells of an order
            relation: publishes-to
            via: Events
        components: [Prices]
      Orders:
    stores:
      Events: { kind: queue }
  Bank:
    external: true
diagrams:
  Inside the shop:
    of: Shop
    shows: [Web, API, Orders, Events]
rules:
  Apps have an owner:
    why: Somebody has to be called
    severity: high
    kind: has
    of: { kinds: [app] }
    needs: owner
```

- It begins with `excalipanel: 1`, which also says the version. JSON of the same shape is read as well
- **Names stand for things.** If several have a name, what it's in goes before it: `Shop/API`. A name with something odd in it is written in quotes
- **What's in something is below it**: `systems`, `apps`, `stores`, `components`, `code`, and for where things run `environments`, `infrastructure`, `nodes`
  and `runs`. A list of names is enough where there's nothing more to say
- **Connections** are at what they start from, under `uses`: names with what it does there, or `to:` with all there's to say. Or in a list of their own:
  `connections: ["Web -> API: Asks for prices"]`
- `people`, `groups`, `tags` in groups, `domains` if there are several, `flows` with their steps, and `decisions` are there too. So is `at` for
  [where something is in the code](code.md#where-things-are)
- **What isn't said stays as it is.** An empty text takes one away
- A technology is found by its name in the [catalog](knowledge.md), so nothing has to be said of it but what was decided
- Diagrams that don't say where things are get laid out when they're new, and what's added is put where there's room. `[x, y]` or `[x, y, width, height]`
  behind a name says it

[The JSON schema](by-hand-1.json) has all of it with descriptions. For completion in an editor put this in the first line, with your own server, or with
the file that **Copy the schema** on the page **Import** gives you:

```yaml
# yaml-language-server: $schema=https://diagrams.example.com/schemas/by-hand.json
```

### Several files

```yaml
excalipanel: 1
include: [systems/*.yaml, teams.yaml]
```

Paths are from the file on that names them, and **never lead out of the folder of the first one**. All files together are one model. A name can refer to
what's in another file, and what's there twice is an error with both places.

### Again and again

The same file can be imported as often as you like. Something is found again by its name and what it's in, so nothing is there twice.

- **Another name** makes it another thing, unless it has an `id` beside it: `API: { id: api, … }`. Any word will do, and an export can put them everywhere
- **What's no longer there stays**, unless you say that it's to go: with *Take out what isn't in it* on the page Import, `--remove` at the command line, or
  `rest=remove` in the API. That goes list by list: if a file has no `teams`, no team goes. If it'd be more than a quarter of all of a kind, and at least 6,
  it's **refused**, as a file was most likely forgotten or cut off. It can be forced. What something in the files still refers to stays, and that's told
- All that would change is shown before: new, changed, gone and as it was
- **What's wrong is told with its file and line**, all of it at once, and nothing is done then

![By hand and back](screenshots/803-by-hand-and-back.png)

![What's wrong, and where](screenshots/806-what-is-wrong-and-where.png)

### What isn't in it

**Export**, *Model by hand*, writes all of a model this way. Imported into the same one there's nothing to change, and into an empty one it's the same
model again. Left out, and told of, is what nobody would write by hand:

- What's drawn on diagrams, looks of single things, and lines that were bent by hand
- Limits of findings and what was said about them, the numbers of the days, and folders that were left out
- Pictures of technologies, and labels that other programs gave
- With *Leave out what could be private*: paths of this computer, mail addresses and links with keys. They stay in the model if it's imported again
- Comments, proposals, versions and the history

## From other tools

![From another tool](screenshots/804-from-another-tool.png)

Choose the first file on the page **Import**. What belongs to it is read from its folder, or give a ZIP with all of it. A shared landscape in a browser
takes the ZIP. **Nothing in the files is ever run, and no address is fetched.** What isn't taken over is told with the line and why.

| | Is read | Isn't |
|---|---|---|
| **Structurizr DSL** `.dsl` | People, systems, containers, components, groups, tags, `!include` of files, constants, deployment with instances, and views of the landscape, systems, containers, components, deployment and dynamic ones | Scripts and plugins, documentation, custom elements, filtered and image views, styles, perspectives, and addresses |
| **LikeC4** `.c4`, `.likec4` | Kinds that are made up, by their words and by what they're in, connections with kinds, `extend`, tags, deployment, views with what they show, and dynamic ones | Styles, conditions in views, and what's imported from other projects |
| **Backstage** `catalog-info.yaml` | Systems, domains, components, resources, groups as teams, who owns and needs what, who provides and uses which API, and `Location` with files | People, templates, and what an API looks like |

- Something is found again by what the other tool calls it. Imported again, it's updated in place, and what you added stays
- These were made from what the documentation of the formats says, and tried with files that were made for that. No real workspace of a company was at hand
- An API of Backstage becomes a connection to whoever provides it. The definitions are counted and passed over

### To Structurizr

![Export for others](screenshots/805-export-for-others.png)

**Export**, *Structurizr DSL*, writes people, systems, containers, components, deployment, groups and tags with those diagrams that it has a word for. What it
hasn't is told of after saving: flows with branches, code, decisions, rules, and where things are on a diagram, which it lays out itself.

## Where it's used

| | |
|---|---|
| In the app | **Import** and **Export**. In a browser too |
| At the command line | `excalipanel-cli diff`, `apply` and `export`. See [the code and the model](code.md#at-the-command-line) |
| By the [API](api-jobs.md#importing) | The text, or a ZIP with several files, and `rest` for what's no longer there |
| The schema | `/schemas/by-hand.json` on a server |

## Limits

- By hand: 200 files, 16 MB together. Files of others: 2,000 files, 32 MB together. 8 MB for one, and 20,000 records in all, things and connections
  each. All views of a file of others can show 500,000 things together, and things can be 60 deep in each other
- A ZIP is unpacked in memory with the same limits, and never to a folder. A path in it that leads out of it is an error
- The order of things in lists isn't kept, but written by name
- With 5,000 objects it's 1.4 MB. Writing it takes 0.8 s, and looking what it'd change 2 s, with a program that isn't optimized
- A model by hand can't be a part of a landscape. For that there are domains, or a proposal
