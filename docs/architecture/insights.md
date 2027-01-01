# What the model tells you

Four things that a model knows once it's there: what connections mean, which technologies are used and wanted, who owns what, and what's worth a look
in how things are put together. All of it is worked out on your computer by fixed rules, and without AI. The same model always gives the same.

What you want to be so yourself is said with [rules](code.md#rules). What breaks them is on the page of findings too. And whether the code is as the
model says is on [a page of its own](code.md).

- [Kinds of connections](#kinds-of-connections)
- [The radar of technologies](#the-radar-of-technologies), and [what a project depends on](#what-a-project-depends-on)
- [Who owns what](#who-owns-what)
- [Findings](#findings)
- [For other programs](#for-other-programs), and [how it's built](#how-its-built)

## Kinds of connections

A connection can have a kind: a word that stands between what it starts from and what it leads to.

![A kind that's offered](screenshots/700-what-a-connection-means.png)

| Kind | In files | Is offered for |
|---|---|---|
| Uses | `uses` | A person and anything, a system or a page in a browser |
| Calls | `calls` | An app or a component at the other end, or a system by HTTP, REST, gRPC, GraphQL or SOAP |
| Reads from, Writes to, Reads and writes | `reads-from`, `writes-to`, `reads-and-writes` | A database, a cache, files or a search. The name says which: *Reads prices*, *Stores orders*. If it doesn't, it's both |
| Sends to, Receives from | `sends-to`, `receives-from` | A queue, or names that begin with *sends*, *notifies*, *takes* and the like |
| Publishes to, Consumes from | `publishes-to`, `consumes-from` | A topic. With *listens* or *subscribes* in front it's the second |
| Depends on | `depends-on` | Names that begin with *depends* |
| Implements, Extends | `implements`, `extends` | A piece of code and an interface, or names that say so |

- **It's never set by itself.** Nobody has to say it. What's likely by the ends and the name is on a button below, and nothing happens before you
  click it
- For several at once, choose rows in the table of connections. **Set what it looks like** does it for all of them that have none, as one step
- On diagrams it's a small round mark next to the name, in the middle of the line if there's none. The [key](c4.md#the-key) says what each on the
  diagram means. Colours and dashes stay for what they meant before
- It's in the table with a filter, in **Filters** on the diagram, where the ends of what fits stay in sight, in the search, in reports, and in
  everything that's [exported](exchange.md)

![Kinds on a diagram, with the key](screenshots/701-kinds-on-the-diagram.png)

## The radar of technologies

**Radar** in the list at the side shows all technologies of the landscape in one picture.

![By use](screenshots/705-radar-by-use.png)

**Where on it** says what something is for. Technologies of the catalog know that, and for others it's chosen at the side:

| Part | Has |
|---|---|
| Languages | The languages of the catalog |
| Frameworks and libraries | Frameworks, and what pages and apps on phones are made with |
| Data and messages | Databases, queues, what works through data, and those services of the large clouds that keep data or pass it on |
| Infrastructure and other | All else, and what nobody knows |

**How far from the middle** goes by one of two things:

- **By use**: how many objects and connections have it, each counted once. *All* is how many objects and connections have any technology:

  | Ring | From |
  |---|---|
  | Widely | 5 uses, or a tenth of *all* if that's more |
  | At times | 2 uses, or a fiftieth of *all* if that's more |
  | Rarely | 1 |
  | Not used | 0 |

  A fixed number would have everything in the middle of a large landscape, and a share alone nothing outside of it in a small one. The page says what
  the numbers are for yours
- **By decision**: **Adopt** for the usual choice, **Trial** to be tried where it does little harm, **Assess** to be looked at, and **Hold** for
  nothing new. What nobody decided about is outside of the rings

![Vue.js is on hold](screenshots/707-one-on-hold.png)

- Click one to see why it's where it is, what uses it, and what's often used along with it: how many objects and connections have both
- Decide at the side, with a reason. Who it was and when is kept with it. A new decision takes the place of the whole one before, and history has both
- Names are only written where they're on nothing else. The numbers lead to the list at the side, also with all 193 technologies of the catalog at
  once
- **Table** has the same for the keyboard and for screen readers

![A crowded radar](screenshots/710-a-crowded-radar.png)

**On a server** an admin can decide **for the whole organization**. That's kept with the organization's technologies, where it has one by that name or
gets one, and all its landscapes go by it. What's decided in a landscape goes before it there. Others than admins only decide for landscapes that they
can change. If a technology is proposed for all organizations, the decision doesn't go along.

![For the whole organization](screenshots/728-for-the-whole-organization.png)

### What a project depends on

**Check a project** on the same page looks at the files that say what a project is made with, and holds that against the radar.

![What it depends on](screenshots/712-what-it-depends-on.png)

- Choose a folder, or some files. A browser only gives the page files, and no folder
- **They're only read**, and only on your computer. Nothing is run, sent or fetched, and links aren't followed

| File | What's read |
|---|---|
| `package.json` | `dependencies`, `peerDependencies`, `optionalDependencies`, and `devDependencies` for tests. Not `@types/…` |
| `Cargo.toml` | Those of the package, a target and the workspace, with `package = "…"` for the real name. Not what has a `path` |
| `go.mod` | `require`, but not what's `// indirect` |
| `requirements*.txt` | One name in each line. With `dev`, `test`, `lint` or `doc` in its name it's for tests |
| `pyproject.toml` | `project`, `dependency-groups`, Poetry and uv |
| `pom.xml` | `parent` and `dependencies`, with versions from `properties` |
| `build.gradle`, `build.gradle.kts` | `implementation`, `api` and the like with a text behind, and plugins with an `id`. It's a program, so what's written in other ways isn't seen, such as `libs.…` |
| `*.csproj`, `*.fsproj` | Packages, and ASP.NET Core by the kind of project |
| `Gemfile`, `composer.json` | Gems with their groups, `require` and `require-dev` |

**How names are told apart:** without case and signs, without the scope of npm, by the last part of a path in Go, by the group or the name in Java,
and without words such as `client`, `js` or `driver`. Drivers count for what they're for: `pg`, `psycopg2`, `pgx`, `Npgsql` and
`org.postgresql:postgresql` are all PostgreSQL. What fits nothing is **not known**, and that's no fault.

**Limits:** 60 files, 1 MB each, 5,000 names, 6 folders deep and 20,000 entries looked at. Folders such as `node_modules`, `target` and `vendor` and
those that begin with a dot are passed over. If there's more, it says so.

Tick what an object is made with and add it. What the landscape doesn't have yet is added along with it, as one step.

## Who owns what

**Ownership** has a circle for each team. The ground of it grows with how much the team owns.

![Who owns what](screenshots/714-who-owns-what.png)

- **What's counted:** systems, apps, stores and components. Not people, groups, code and nodes, not what's external or in something external, and not
  what's removed
- **What nobody owns** has a circle as well, unless you leave it out. That's what has no owner, and is in nothing that has one
- **With what's inside of what's owned** also counts what's in something that a team owns and has no owner itself
- **Lines** are connections between what two teams own, thicker for more of them. An end without an owner counts for that of what it's in. If a team
  owns both ends it's no line, also if others own one of them too
- Something with several owners counts for each of them
- Point at a circle to see only what's between it and others. Click a circle or a number for a list, with the way to each thing

![What lies between](screenshots/717-what-lies-between.png)

**How much has an owner:** those that have one of their own, out of all that's counted. The lighter part of the bars is what only has one by what it's
in. Hundredths are rounded down, so 100 % is only there if it's all of it.

**Table** has the same numbers. And **Colour by owner** in **Filters** on a diagram shows everything there in the colour of its team. With two owners
the ground is that of the first and the line that of the second. What nobody owns is grey. It's a way to look at it: nothing changes, and a picture
has it if you export it as it's filtered.

![In the colours of owners](screenshots/719-coloured-by-owner.png)

## Findings

**Findings** lists what's worth a look in how things are put together. None of it has to be wrong.

![Findings](screenshots/721-findings.png)

Each has a severity with the reason for it, what it's about, and what one can do. **Show it on a diagram** opens the one that shows most of it, with
that in the light.

![A ring on the diagram](screenshots/723-a-ring-on-the-diagram.png)

### The rules

Something in a system stands for that system towards all that's outside of it. So a connection between two apps of different systems is looked at as
one between these systems, and between two apps of the same one as one between the apps. What's removed isn't looked at.

| Finding | When | Severity |
|---|---|---|
| Ring of dependencies | Things that need each other, shown by the shortest ring. One connection that goes both ways is none, and people and connections without a direction don't count | High. Medium if they're components of the same app, if a step in it is only by something in between or of a kind that nobody waits for (sends, receives, publishes, consumes), or if different parts of them ask and answer |
| Single point | **5** others or more depend on it: systems, apps or stores, but not people. Many from the same system are one | Medium, from twice as many on high. Low if [where it runs](c4.md#what-runs-where) has it more than once in one environment |
| Outsider at a database | Something external is connected with a store of yours. Not for queues, topics and files, which are there for others | High |
| Gone or going, but still needed | It's removed or deprecated, and something that isn't still leads to it by a connection that isn't either | High if removed, medium if deprecated |
| Store that several systems write to | **2** systems or more, with its own. Not for queues, topics and files | Medium. Low if it isn't said of enough of them whether they write: neither the kind nor the name of the connection says so |
| Many connections in, or out | **8** or more from outside of it | Medium, from twice as many on high |
| Many connections in all | **12** or more, if neither in nor out is told of already | The same |
| Without any connection | Nothing leads to it, from it or through it, and there's something else beside it. If all it's in is by itself too, only that is told of | Medium. Low for people and components |
| Almost the same name | They differ only in case, spaces and signs, or in one letter: missing, another one, or two that changed places. Only from 6 letters on, and not if it's a number, the first letter, a plural or a letter by itself at the end | Low |
| Channel that nobody takes anything out of, or puts anything into | [Said of the channel](contracts-and-documents.md#channels), not of the topic or queue on diagrams. Without anybody at either end both are told | Medium |
| Without a description | A system, app or store without a description and without a caption | Low |

If something in a system is told of as a single point or for its many connections, the system isn't told of as well.

**Why these numbers:** five that wait for one thing are more than a team usually has in mind. Eight connections are about as many as one keeps apart
at a glance, and twelve are what's left between "none of the two is much" and "both together are". They're a start, and not a law.

### Limits

![Limits](screenshots/725-limits.png)

**Limits…** has the numbers for this landscape, and switches off what you don't want to know. They're kept in the project, so all see the same. Only
what isn't as usual is kept. For descriptions it says how far down they're looked for.

### Leaving something as it is

- **Leave it** with a reason takes it off the list. Who said so and when is kept in the project. **Also those left as they are** shows it, and **Look
  at it again** brings it back
- It comes back by itself once there's something new about it: one more that depends on it, another connection in the ring, another name. If there's
  less of it than there was, it stays left
- **Looked after by** gives it to a team. That stays, also if it comes back
- Choose several rows with `Ctrl` or `Shift` to do it for all of them

![Left as it is](screenshots/724-left-as-it-is.png)

**As a report…** has them at the end of what's [exported to read](exchange.md), with those that were left and why. **With findings** in the window for
exports does the same. They're only in there if you say so. The [health check](comments.md) says how many there are.

All of this goes into history and proposals like everything else. If two people say something about different findings, both stay.

## For other programs

| | |
|---|---|
| Kinds of connections | `relation` of a connection in the [API](api-model.md), in exports, in the [tools for AI apps](agents.md), and as the last column of the table of connections. When it's read, `readsFrom`, `reads_from` and `reads` are understood too |
| Findings | `GET /api/v1/landscapes/{landscape}/findings`, with `severity`, `rule`, `domain`, `left=true`, and `draft` or `version` for a proposal or a version. `list_findings` for AI apps. Both only look |
| Decisions | `ring`, `why` and `area` of `/organizations/{organization}/technologies/{technology}`, for admins. `verdict` and `area` of the technologies of a landscape |
| Reports | `"findings": true` for an export |

A pipeline that stops if there's anything severe:

```sh
n=$(curl -sf -H "Authorization: Bearer $EXCALIPANEL_KEY" "$server/api/v1/landscapes/$L/findings?severity=high" | jq '.items | length')
[ "$n" = 0 ] || { echo "$n severe findings"; exit 1; }
```

## How it's built

- `src/architecture/relation.rs`, `radar.rs`, `manifests/`, `ownership.rs` and `findings.rs` have all that's worked out, without an interface and
  without files. `manifests::check` takes texts, so that a program for the command line can use it as well
- In the project it's `relation` of a connection, `area` and `verdict` of a technology, and `checks` of the landscape. All of them can be left out,
  and then the file is what it was before, letter by letter. An older app keeps what it doesn't know, so they need no other `schema`
- On a server two columns were added to the organization's technologies
- Rings are strongly connected parts (Tarjan). The shortest one in each is looked for in steps from everything that leads to more than one other, and
  never longer than the best so far
- Circles are put in place by a fixed number of steps from a fixed start, so that a map is the same each time

How long it takes for 5,000 objects and 7,500 connections, in the middle of five times, on a computer with 4 cores and with a program that isn't
optimized:

| | |
|---|---|
| All findings (1,231 of them) | 210 ms |
| One ring of 5,000 | 195 ms |
| 5,000 in a row that go both ways | 205 ms |
| Who owns what | 60 ms |
| The radar | 7 ms |

It's worked out once for each change of the model, and only while the page is open.

## Limits

- Owners are teams. People can't own something by themselves
- A finding goes by what the model says. What isn't in it isn't found
- The radar isn't exported as a picture, and neither is the map of owners
- A [link for others](links.md) leaves out a filter by kinds of connections that's on when it's made. The kinds themselves are there
- What was decided for an organization reaches others who have a landscape open when they open it the next time
- Reading `libs.versions.toml`, lock files, `Directory.Packages.props` and files that include others isn't done. A requirements file that says `-r
  other.txt` is read, and the other one only if it's chosen too
