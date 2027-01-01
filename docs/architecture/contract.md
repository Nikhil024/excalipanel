# Architecture projects

What every part of the app can rely on. The types are in [`src/architecture`](../../src/architecture), the shape of
the file is in [`schema-1.json`](schema-1.json), [`schema-2.json`](schema-2.json) and, with all that came later, [`schema-3.json`](schema-3.json). An example is
[`two-views.excalipanel`](../../tests/data/architecture/two-views.excalipanel).
`tests/architecture_contract.rs` keeps these and this page in step.

## Drawings and projects

| | Drawing | Project |
|---|---|---|
| File | `.excalidraw`, `"type": "excalidraw"` | `.excalipanel`, `"type": "excalipanel"` |
| Read and written by | `model::Scene` | `architecture::Project` |
| Holds | One canvas | One landscape: a model, its diagrams, and its history |

- `type` decides, not the name of the file. Each reader refuses the other's files.
- Opening or saving a drawing never makes it a project. That takes a command of its own, which leaves the drawing as it was.
- A diagram that's exported as a drawing loses its meaning. The user is told so first.
- Elements that stand for something in the model have `customData.excalipanel`. Nothing else uses that key. A drawing
  that has it is still a plain drawing.

## The file

```text
{ "type": "excalipanel", "schema": 1, 2 or 3, "id", "revision", "model", "files", "versions", "drafts", "journal", "schedule", "releases", "memories", "looks", "dashboards" }
```

- `model` is all that a version or a draft has its own copy of. `files` has the images of all of them and what's attached to documents, so
  one is only left out when no model uses it.
- Names are in camelCase, and values that are one of a few are in kebab-case. Times are milliseconds since 1970.
- Defaults are left out. Collections, placements and edges are objects with the id as the key, which has to be the
  record's own `id`. Lists are only used where the order matters or there's just an id.
- `relation` of a connection, `area` and `verdict` of a technology and `checks` of the landscape came later. They're only there if somebody
  said something, and older apps keep them, so `schema` stays what it is. See [what the model tells you](insights.md#how-its-built).
- `places` of an object and `code` and `rules` of the landscape came the same way. A place names one of `code.repositories` by its id, and what
  a rule is about is there by ids. None of that has to be there: a rule about something that's gone says so, and isn't an error. Which folder
  of a computer a repository is in is never in the file. See [the code and the model](code.md).
- `ties` of an environment came the same way: what somebody said about what runs there, by `namespace/kind/name`. One that leads to an object that's deleted goes with it. See
  [what runs](what-runs.md)
- Every record keeps the fields it doesn't know in `extra` and writes them again. That's also so for the project, the
  model, steps, links and the like.
- Numbers have to be finite, as JSON has no others.
- No sign-in state, API keys or sharing secrets go in here, ever.

`Project::parse` only reads. It doesn't look at whether references make sense.

| `ReadError` | When |
|---|---|
| `NotJson` | It isn't JSON, or it's cut off |
| `NotProject(type)` | It's a drawing or something else |
| `Newer(schema)` | Its schema is newer than `SCHEMA`. This is looked at before anything else in it |
| `Malformed` | A field is missing or has the wrong type or an unknown value, an id is there twice or isn't the record's own, or an element or image can't be read |

## Ids

- An `Id` is a string that isn't empty. New ones come from `model::new_id()`. Nothing can be told from how one looks.
- No two records of a model have the same id, whatever their kinds. Placements and edges are unique in their diagram, as
  are steps and paths in their flow, and links in their record.
- An id never changes and isn't used again. Renaming, moving and changing the kind of an object keep it.
- Versions and drafts have the same ids as the model they were made from. That's how they're compared.
- Copying to another project gives new ids to all of it, and to the project itself.
- `externalId` is what something is called where it was imported from. Nothing refers to it.
- `handles` of a domain, an object or a connection is what AI apps call it that looked at code: a list, as several can have
  another name for it. It's only there to find the record again (`proposal::kept_name`). A name that isn't in it is as before, so
  it's an optional field and `schema` stays 1. What `exchange::redacted` would change is in there as `#` with 16 digits, the FNV-1a
  hash of it. Copies of an object have none

## What's in what

Each domain has exactly one hidden object of the kind `root`, which `Domain.root` names. It's made and deleted with its
domain, and its name isn't shown.

| Kind | `parent` | Can be on a diagram of the level | Diagrams that look into it |
|---|---|---|---|
| `root` | None | None | `context`, `deployment` |
| `actor` | A root | All but `deployment` | None |
| `system` | A root | All but `deployment` | `app`, `deployment` |
| `app`, `store` | A system | `app`, `component`, `code` | `component`, `code` |
| `component` | An app or a store | `component`, `code` | `code` |
| `code` | A component, an app or a store | `code` | None |
| `group` | A root | All but `deployment` | None |
| `node`, `infrastructure` | An environment or a `node` | `deployment` | None |
| `instance` | A `node` | `deployment` | None |

- A diagram of the level `landscape` has the id of the landscape as its `scope`, which no object has
- `node`, `infrastructure` and `instance` say where things run. For these `domain` is the environment they're in, and `parent` is that too for
  what's not on another node. An environment is a record of its own, in `environments`, and `deployment` diagrams name theirs in
  `environment`. Everything on such a diagram is of that environment
- An `instance` has `of`, the system, app or store that it's one of. Its `name` is always that of this: `run` and merging keep it so, and it can't be
  changed by itself. Several on a node can have the same name. `count` is how many of an instance or a node there are, one if it's not said
- `subtype` is what kind of an app, a store, code or a node something is. Which ones fit is in `ObjectKind::subtypes`. A change of `kind` clears one that
  doesn't fit any more
- Code right in an app that has components isn't refused. The health check tells of it

- `contracts`, `channels` and `documents` are records of their own: see [what's written next to the objects](contracts-and-documents.md). `providers`,
  `consumers` and `producers` are any objects but a root, and so is `object` of a channel. An attached file is in `files` of the project under the id
  that it has in `attachments`
- A text can name an object, a diagram, a decision, a document, a contract or a channel: `[Shop](record:object/x)`. What's shown is the name that this
  has now. Copies lead to the copy. One that's gone is shown as that, and is no invalid reference. `attachment:` with an id is a file of the same document

- `labels` of an object or a connection is what other programs noted about it, by names of their own. They come and go one by one, and are left out of
  copies, exchange files and links
- `domain` is always that of the parent. `move` keeps it so for all that's inside.
- An object can be on no diagram at all, and is there at most once on each. The same goes for connections.
- Objects on a diagram don't have to be inside its scope, but the scope itself can't be on it.
- Groups have nothing to do with `parent`. Any object but a root or a group is in as many `groups` as wanted, and a
  group is in at most one other by `groupParent`. Deleting a group leaves what's in it.
- `external`, `status` and `teams` only say something about the object itself, not about what's in it. `removed` is a
  status, and not the same as deleting.
- A connection goes between two different objects, neither inside the other, that aren't a root or a group. `via` can
  be a system, app, store or component. Two objects can have any number of connections.
- A node or infrastructure has connections of its own, with others of its environment and with instances there. Two instances can't be
  connected: what's between them is what's between the things they're instances of. A deployment diagram draws those as edges
  whose ends are the placements of instances. The same connection can be on it several times, for different instances.
- A node is always a frame around what's on it that's on the diagram, without `inside`.
- `key` of a diagram is where the key is. What it says is made from what's shown, and isn't stored.
- A frame goes around what's in it: a group around its members on that diagram, and an object whose placement has
  `inside.open` around what it has inside there. The stored size of a frame always fits, with nested ones included, so
  whoever changes a model has `refit` add what's needed to the same transaction. `Session::run` does. An empty one has
  the size it was given. While an object is closed, `inside` remembers what was shown in it. Nothing goes by that until
  it's opened again, so ids in there may lead nowhere.
- An edge joins the placements of the connection's own ends. If `lower` is set, one or both show something that the end
  is inside of.

Names are compared without the spaces around them, with any run of spaces as one, and without regard to case. They're
kept as typed. Objects can't be without a name, can't have the name of another with the same parent, and can't have the
name of something they're inside of. Roots and instances don't count. Groups are only compared with groups in the same `groupParent`. Environments have names of their own too.

## Changing a model

All changes go through one function that takes a `Transaction`: the inspector, the canvas, undo, import and MCP alike.
Nothing else writes to a model.

```json
{
  "revision": 4,
  "author": "Ann",
  "time": 1798502400000,
  "label": "Add the web app",
  "commands": [
    { "op": "put", "record": { "object": { "id": "web", "name": "Web", "kind": "app", "parent": "shop", "domain": "commerce" } } },
    { "op": "patch", "kind": "object", "id": "shop", "fields": { "name": "Checkout", "caption": null } },
    { "op": "patch", "kind": "diagram", "id": "business", "fields": { "placements": { "business-shop": { "x": 480.0 } } } },
    { "op": "move", "object": "web", "parent": "bank" },
    { "op": "unplace", "diagram": "support", "placement": "support-bank" },
    { "op": "place", "diagram": "support", "placement": { "id": "p", "object": "bank", "x": 0.0, "y": 0.0, "width": 200.0, "height": 120.0 } },
    { "op": "show", "diagram": "support", "edge": { "id": "e", "connection": "authorizes", "from": "support-shop", "to": "p" } },
    { "op": "hide", "diagram": "business", "edge": "business-authorizes" },
    { "op": "delete", "kind": "object", "id": "shopper" }
  ]
}
```

1. A `revision` other than the current one is refused as `stale`.
2. The commands are carried out in order on a copy. The first one that can't be ends it.
3. The outcome is checked as a whole. So a domain and its root, or a connection's new ends and its edges, go together.
4. If all is well the copy takes the place of the model, `revision` goes up by one, and there's one `ChangeSet`. Else
   nothing has changed, and there's an `Error`.

- `patch` is a JSON merge patch (RFC 7396) on the record. `null` brings back the default, objects are merged and lists
  are replaced. It can't change `id`, nor `parent` and `domain` of an object: those are `invalid-field`.
- Ids and times are in the transaction, so doing it again from the same start gives the same model. Records that have
  `updated` get `time` there, and new ones also in `created` if that isn't set.
- One gesture or edit is one transaction, and one step to undo. Moving the camera, choosing and playing back aren't
  changes: `camera` is saved with the project, but without a revision or a step to undo.
- `delete` takes these with it, which the `ChangeSet` lists. Trying it on a copy is how to preview it.

| Deleted | Goes too | Is cleared |
|---|---|---|
| Domain | All its objects | `defaultDomain` |
| Object | What's inside it, the instances of all of these, their connections, placements, and the diagrams and diagram groups that look into them | `via`, `groups`, `groupParent`, `ties` |
| Environment | Its nodes with what's on them, and its deployment diagrams | |
| Connection | Its edges | |
| Diagram | Its flows | |
| Diagram group, team, technology, tag | | `group`, `teams`, `technologies`, `tags` |
| Any that contracts, channels and documents refer to | | `providers`, `consumers`, `producers`, `object`, `objects`, `diagrams`, `decisions`, `tags` |
| Tag group | Its tags | As for those tags |

The last domain, and a root by itself, can't be deleted: `in-use`.

### What comes of it

```json
{
  "revision": 5,
  "changes": [
    {
      "kind": "tag",
      "id": "risk",
      "before": { "tag": { "id": "risk", "name": "Risk", "group": "review" } },
      "after": { "tag": { "id": "risk", "name": "High risk", "group": "review" } }
    }
  ]
}
```

This is the only event. It has each record that changed once, whole, so undo swaps `before` and `after`, and an open
diagram knows whether to draw itself again. Undoing makes a new revision. `Model::get` and `Model::set` take and put
back any record by its `Kind` and id.

```json
{ "code": "missing-reference", "message": "Web is in something that isn't there.", "id": "web", "field": "parent" }
```

`id` is the record that's wrong, and `field` is where, as `placements.<id>.object`, `edges.<id>.from` or
`steps.<id>.object`. The interface goes by `code` for its own texts. Codes that aren't about references:

| Code | When |
|---|---|
| `stale` | See above |
| `read-only` | It's in a version or a merged draft, or it's the text of an accepted decision |
| `not-found` | What a command is about isn't there |
| `empty-name`, `duplicate-name`, `enclosing-name` | See the names above |
| `in-use` | See deleting above. Also if something depends on it that this version doesn't know |
| `invalid-field` | A value of the wrong type, one that isn't finite, or paths nested deeper than `MAX_PATH_DEPTH`. Also what would be in more than `MOST_INSIDE` (100) others, but a file that has that is opened with all of it |

## What's shown

`Session::showing` is `Current`, a `Version`, a `Draft` or the `Base` a draft was started from. `Session::model`, `graph` and
`revision` are of what's shown, and `Session::current` is always how things are now.

- `run` and `carry_out` change what's shown. In a version, in a base and in a draft that's closed they fail with `read-only`
- `carry_out_on_current` is for tools that work on the model, such as those of MCP. It never changes a draft because one
  happens to be shown. Tools that draw are about the tab in front, so they draw on a draft that's shown there
- Each of these has its own steps to undo. A draft has its own `revision`, which starts at the one it was made from
- In a draft, new objects and connections are `future`, and `kind` and `parent` of what the base has can't be changed

A change to the current model adds one entry to `journal`: `author`, `time`, the `revision` that it made, the `op`, the `subject`
and a field change for each field, or for the whole record if it's new or gone. Placements and edges are noted one by one,
with `of` as the name of what they show. What's drawn and steps are only counted. Nothing that looks like a secret is noted.

`merge::merge(draft, latest, choices)` is a function of these alone. It gives a model that's always whole, whatever was chosen so
far, and all conflicts, each of which has a choice that settles it. `merge_draft`
refuses while one isn't decided, and if either revision isn't the one that was looked at. `kept` and `bring_back` are for a
merge that couldn't be saved.

What a decision says can change while it's a `draft` or `rejected`. Later, only its status can, to `superseded` or
`deprecated`. `transitions` is written by `run` alone.

## Invalid references

Each has a small project in `tests/data/architecture/invalid`. `expected.json` there has the `code`, `id` and `field`.
They can be read, so it's for the check to find them. If something is wrong in more than one way, the first in this order
counts, with records in the order of their ids and fields in that of the schema. An object of another landscape can't be told from a missing one.

| Code | Fixtures |
|---|---|
| `duplicate-id` | `duplicate-id` |
| `missing-reference`, for a landscape or domain | `missing-default-domain`, `missing-root` |
| `wrong-target`, for a domain | `wrong-root` |
| `cycle` | `parent-cycle`, `group-cycle` |
| `missing-reference`, for an object | `missing-domain`, `no-parent`, `missing-parent`, `missing-group`, `missing-group-parent`, `missing-tag`, `missing-technology`, `missing-team` |
| `wrong-target`, for an object | `second-root`, `wrong-domain`, `wrong-parent`, `wrong-group`, `wrong-group-parent` |
| `missing-reference`, for where something runs | `missing-environment`, `instance-of-nothing`, `missing-original` |
| `wrong-target`, for where something runs | `wrong-environment`, `instance-off-nodes`, `wrong-original` |
| `invalid-field`, for an object | `wrong-subtype`, `wrong-count` |
| `wrong-target`, for a connection between nodes | `instances-connected`, `across-environments`, `half-deployed` |
| `missing-reference`, for a connection | `missing-end`, `missing-via` |
| `wrong-target`, for a connection | `wrong-end`, `same-ends`, `nested-ends`, `wrong-via` |
| `missing-reference`, for a diagram or diagram group | `missing-scope`, `missing-diagram-group`, `missing-group-scope`, `missing-object`, `missing-connection`, `missing-placement` |
| `wrong-target`, for a diagram | `wrong-scope`, `wrong-diagram-group`, `wrong-object`, `landscape-of-domain`, `node-of-other-environment` |
| For the environment of a diagram | `diagram-without-environment`, `environment-on-other-level` |
| `already-placed` | `object-twice`, `connection-twice` |
| `detached-edge` | `detached-edge` |
| `missing-reference`, for others | `missing-tag-group`, `missing-flow-diagram`, `missing-provider`, `missing-producer`, `missing-channel-object`, `document-about-nothing` |
| `wrong-target`, for others | `contract-of-root` |

A project with any of these isn't opened for editing. The user is told what's wrong, and the file stays as it is.

Some references are allowed to lead nowhere, as what they're in is still of use. They have `"soft": true` in
`expected.json`, and are only warned about. Deleting what they refer to leaves them, so undoing that mends them. A
transaction can't add new ones: that's a `missing-reference`. What's in more than `MOST_INSIDE` others is treated the same.

| Refers to | What's shown instead | Fixture |
|---|---|---|
| The `icon` of an object | The icon of its first technology | `soft-icon` |
| The file of a custom technology | No icon | `soft-technology-file` |
| The file of an image | The same as in a drawing | `soft-image` |
| A landing | The first diagram inside the object | `soft-landing` |
| What a step is about, or isn't on the diagram | The step, asking to be mended | `soft-step-object`, `soft-step-connection` |
| The flow a step leads to | The step, which can be skipped | `soft-step-flow` |
| What a decision is linked to | That it's no longer there | `soft-decision` |

## Versions of the format

- Adding an optional field doesn't change `schema`, if older apps do no harm by keeping it without understanding it.
- Anything else does: a new value where there's a fixed choice, a required field, another meaning, or a reference that
  has to be cleared when something is deleted.
- An app reads all older schemas, and never writes to a newer one.
- Older files are brought up to date in memory, one step per schema, before they're read into the types. Opening doesn't
  write. The first save keeps the old file next to it as a backup.
- **Schema 2** has `code`, `node`, `infrastructure` and `instance` as kinds, `landscape`, `code` and `deployment` as levels, `environments`, `subtype`, `of`,
  `count`, `environment`, `key` and `words`, and groups of landscape diagrams. Nothing of schema 1 changed, so there's no step between them
- **Schema 3** has `contracts`, `channels` and `documents`, and `releases`, `memories`, `looks` and `dashboards`, which are lists beside the model. Nothing of schema 2 changed either
- On a server an app says which schema it reads, as `reads` in the address when it opens a landscape or listens to it. One that's too old for a landscape is told so, in place of getting what it can't read. What it did and couldn't send stays on its computer
- A project is written with the oldest schema that has all that's in it (`Project::schema`), with its versions and proposals. So files that use nothing new
  stay as they are and open in older apps, and those say of the others that they're from a newer version
- Transactions, change sets and errors aren't stored, so they can get new values at any time. The journal is stored, and
  has free text where it names an operation or a kind.

## Who changes which file

| File | Owner |
|---|---|
| `src/architecture/mod.rs`, `data.rs`, `file.rs`, `command.rs`, and `docs/architecture` | The integrator. A change here is a change of this contract |
| `graph.rs` (lookups and checks), `run.rs` (transactions), `session.rs` (an open project and its undo) | F03, F05, F07. No egui, and they don't touch the disk |
| `scene.rs` (a diagram as elements, and edits as commands) | F08. The same |
| Other files in `src/architecture/` | The ticket that adds them. The same |
| `src/architecture_ui/` | The ticket that adds the file |
| `src/lib.rs`, `app.rs`, `ui.rs`, `editor.rs`, `canvas.rs`, `side.rs`, `home.rs` | The integrator. Tickets keep to a call or two in there, and one at a time |
| `src/model.rs`, `src/geom.rs` | As before. They don't know about projects |
