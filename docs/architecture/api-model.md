# The model, for other programs

What can be read and changed in a landscape, with examples for what's needed most often. How to begin, and what's the same everywhere, is in
[For other programs](api.md). Each field is described in [openapi.json](api/openapi.json).

In all examples `$L` is a landscape and `$O` the organization:

```bash
api() { curl -s -H "Authorization: Bearer $EXCALIPANEL_KEY" -H "Content-Type: application/json" "$@"; }
at=https://diagrams.example.com/api/v1
```

| | Where | |
|---|---|---|
| Domains, objects, connections | `/landscapes/$L/domains`, `objects`, `connections` | Look, add, change, delete |
| Environments | `/landscapes/$L/environments` | Look, add, change, delete |
| What runs where | `/landscapes/$L/deployments` | Look |
| What needs what | `/landscapes/$L/objects/{object}/dependencies` | Look |
| Tables | `/landscapes/$L/objects.csv`, `connections.csv`, `dependencies.json` | Counted as an export |
| Tags | `/landscapes/$L/tag-groups`, `tags` | Look, add, change, delete |
| Technologies for everybody | `/technologies` | Look |
| Those of the organization | `/organizations/$O/technologies` | Look. A key for admins also changes them |
| Those that a landscape knows | `/landscapes/$L/technologies` | Look, add, change, delete |
| Teams | `/organizations/$O/teams` | Look. A key for admins also changes them |
| Decisions | `/landscapes/$L/decisions` | Look, add, change, delete |
| [Contracts](contracts-and-documents.md#for-other-programs) | `/landscapes/$L/contracts`, with `/{contract}/contents` and `/{contract}/compare` | Look, compare, add, change, delete |
| Channels | `/landscapes/$L/channels` | Look, add, change, delete |
| Documents | `/landscapes/$L/documents`, with `/{document}/attachments` | Look, add, change, delete |
| Proposals | `/landscapes/$L/drafts` | Look, begin, describe, put aside, merge, delete |
| Versions | `/landscapes/$L/versions` | Look, keep, describe. A key for admins also deletes them |
| Rules, repositories | `/landscapes/$L/rules`, `repositories` | Look, add, change, delete |
| What breaks rules | `/landscapes/$L/breaches`, `breaches/summary` | Look |
| Going back | `/landscapes/$L/reverts` | Look. A key for admins also goes back |

What's called *for admins* here needs a key for all landscapes of the organization.

## Objects and connections

A system and a store, with a connection by way of a queue:

```bash
api -X POST $at/landscapes/$L/objects -d '{ "id": "shop", "name": "Shop", "kind": "system" }'
api -X POST $at/landscapes/$L/objects -d '{ "id": "queue", "name": "Order queue", "kind": "store", "parent": "shop" }'
api -X POST $at/landscapes/$L/objects -d '{ "id": "books", "name": "Books", "kind": "system" }'
api -X POST $at/landscapes/$L/objects -d '{ "id": "ledger", "name": "Ledger", "kind": "store", "parent": "books" }'
api -X POST $at/landscapes/$L/connections -d '{ "name": "Sends orders", "from": "shop", "to": "ledger", "via": "queue" }'
```

What the ledger is needed by, and what goes through the queue:

```bash
api "$at/landscapes/$L/objects/ledger/dependencies?direction=incoming"
api "$at/landscapes/$L/connections?via=queue"
```

- Lists of connections go by `from`, `to`, `via`, `within`, `domain`, `text`, `status`, `relation`, `tag`, `technology`, `label`, `handle` and `externalId`. `from`, `to` and
  `within` also find what has an end somewhere inside of the object
- Dependencies are seen from the object. `inside` is what in it has the connection, if it isn't the object itself. `inside=false` leaves these out
- With another `from` or `to`, a connection is led there on each diagram that shows both ends, and taken off the others, as in the app
- With another `kind` or `parent`, an object may not fit on a diagram any more. Then nothing is done, and the answer says what would change with it. Ask with
  `?adapt=true` to have that
- Tables and `dependencies.json` are for the whole landscape, or for a `domain`, `object`, `diagram` or `flow`. Mail addresses and links with a key in them are left out, as in all
  [exports](exchange.md#leaving-out-whats-private)

### Where things run

A node in an environment, and three of an app on it:

```bash
api -X POST $at/landscapes/$L/environments -d '{ "id": "live", "name": "Live" }'
api -X POST $at/landscapes/$L/objects -d '{ "id": "cluster", "name": "Cluster", "kind": "node", "subtype": "cluster", "parent": "live" }'
api -X POST $at/landscapes/$L/objects -d '{ "id": "web-live", "name": "", "kind": "instance", "of": "web", "parent": "cluster", "count": 3 }'
api "$at/landscapes/$L/deployments?missing=true"
```

- An instance always has the name of what it's an instance of, whatever is sent. With that one it's renamed and deleted
- `deployments` has each app and store with its `state` in every environment: `runs`, `within` for only with the system it's in, `missing` if another environment
  has it, or `unknown`
- Objects can be looked for by `environment`, `of` and `subtype` as well. More about it is in [the diagrams of C4](c4.md#what-runs-where)

### Have a description suggested

```bash
api -X POST $at/landscapes/$L/connections/$C/suggest-description -d '{ "preview": true }'
api -X POST $at/landscapes/$L/connections/$C/suggest-description -d '{}'
```

The server asks an AI, and gives you what it says. **Nothing in the model changes.** If it's of use, change the connection with it yourself.

- It counts as an export, as it costs whoever runs the server something
- An admin has to allow AI in the settings of the organization, and for the model that the server has. If not, it's always `not-allowed`, whatever is asked about
- Whoever runs the server has to [set one up](../../service/README.md#ai). If not, it's a `conflict` that says so
- It gets what the [app would send](ai.md#whats-sent): the connection, what's at its ends, and decisions about these, without mail addresses and links with a key.
  `withoutDomains` leaves out whole domains. `preview` only shows what would be sent, and each answer has what was, in `sent`

## Tags, technologies and teams

```bash
api -X POST $at/landscapes/$L/tag-groups -d '{ "id": "data", "name": "Data", "icon": "shield" }'
api -X POST $at/landscapes/$L/tags -d '{ "id": "personal", "name": "Personal data", "group": "data", "color": "#ffc9c9" }'
api -X PATCH $at/landscapes/$L/objects/ledger -d '{ "tags": ["personal"], "technologies": ["postgresql"], "teams": ["'$TEAM'"] }'
api "$at/landscapes/$L/objects?team=$TEAM&tag=personal"
```

`technologies` and `teams` of an object take whatever the app offers there: ids that the landscape knows, those of `/technologies`, and those of the organization. What the
landscape doesn't know yet gets into it in the same step, as in the app: with a copy of the technology and its picture. So nothing in a diagram disappears if somebody tidies up the list
later. Something from `/technologies` can have another id in the landscape, which is in the answer.

### A technology with a picture

```bash
T=$(api -X POST $at/organizations/$O/technologies -d '{ "name": "Ledger core" }' | jq -r .id)
curl -X PUT -H "Authorization: Bearer $EXCALIPANEL_KEY" -H "Content-Type: image/svg+xml" --data-binary @ledger.svg $at/organizations/$O/technologies/$T/picture
```

Other APIs give you an address for the picture that anybody can send something to who has it. Here it's part of a request like any other, with a key each time. So there's no such address
that could get into other hands, or be used again. The server makes a small PNG of the picture, and nobody gets what was sent.

### Teams

`/organizations/$O/teams/{team}/objects` and `/landscapes` tell what a team owns, as far as the key goes: landscapes that it isn't for aren't mentioned. People get in with
`PUT …/members/{user}`, and out with `DELETE`. A team that's deleted can leave what it owns to another one, with `?heir=`.

## Decisions

```bash
api -X POST $at/landscapes/$L/decisions -d '{ "id": "one-queue", "title": "Use one queue", "decision": "All orders go by one queue", "objects": ["queue"] }'
api -X PATCH $at/landscapes/$L/decisions/one-queue -d '{ "status": "accepted" }'
```

They go the same ways [as in the app](history.md#decisions). Each begins as a draft.

## Contracts, channels and documents

A contract with its text, and what another text would break. It stops a build if that breaks anybody:

```bash
jq -n --rawfile text orders.yaml '{ id: "orders", name: "Orders", kind: "openapi", text: $text, providers: ["shop"] }' | api -X POST $at/landscapes/$L/contracts -d @-
jq -n --rawfile text orders-new.yaml '{ text: $text }' | api -X POST $at/landscapes/$L/contracts/orders/compare -d @- | jq -e '.breaks | not'
```

A document with a file. In a text, `[Shop](record:object/shop)` names a record:

```bash
api -X POST $at/landscapes/$L/documents -d '{ "id": "returns", "title": "Returns", "text": "Ask [Shop](record:object/shop).", "objects": ["shop"] }'
curl -sf -H "Authorization: Bearer $EXCALIPANEL_KEY" -H "Content-Type: application/octet-stream" --data-binary @plan.pdf "$at/landscapes/$L/documents/returns/attachments?name=plan.pdf"
```

[What's in them](contracts-and-documents.md) says the rules and limits.

| From | To |
|---|---|
| `draft` | `accepted`, `rejected` |
| `rejected` | `draft` |
| `accepted` | `superseded`, `deprecated` |

Any other way is a `conflict`. What's accepted can't be changed or deleted any more, also not by admins: that's `wrong` with `read-only`. If a later one takes its place, accept that with
`"supersedes": ["one-queue"]`. Both are done in one step, and the later one is linked to the one before.

## Proposals

```bash
api -X POST $at/landscapes/$L/drafts -d '{ "id": "split", "name": "Split the shop" }'
api -X PATCH "$at/landscapes/$L/objects/shop?draft=split" -d '{ "caption": "Only sells" }'
api $at/landscapes/$L/drafts/split
```

The last one has `changes`, which is all that it changes, `toDecide`, which is what others changed too since, and `reviewed`, the revisions that you looked at. Send `reviewed` back to merge it:

```bash
api -X POST $at/landscapes/$L/drafts/split/merge -d '{
  "reviewed": { "model": 41, "draft": 43 },
  "choices": [{ "kind": "object", "id": "shop", "field": "caption", "take": "draft" }]
}'
```

- `take` is `draft` or `latest`, for each of `toDecide`. Nothing is decided by itself: if something is left, the answer is `both`, with what
- One choice can lead to another. With `"preview": true` you get what's left with these choices, and nothing is merged
- If the draft or the landscape was changed since you looked, it's a `conflict`. Look at it again
- It's merged once. What comes of it is kept as a version, which is in the answer. What teams have locked stays locked, so that needs a key for admins

## Rules and repositories

```bash
api -X POST $at/landscapes/$L/rules -d '{ "id": "owners", "name": "Apps have an owner", "why": "Somebody has to be called", "severity": "high",
  "check": { "kind": "has", "of": { "kinds": ["app"] }, "needs": ["owner"] } }'
api "$at/landscapes/$L/breaches?severity=high"
api -X PATCH $at/landscapes/$L/rules/owners -d '{ "except": { "old-app": { "reason": "It goes in spring" } } }'
api -X PUT $at/landscapes/$L/repositories/shop -d '{ "name": "shop", "url": "https://github.com/example/shop" }'
api -X PATCH $at/landscapes/$L/objects/api -d '{ "places": [{ "repository": "shop", "path": "services/api" }] }'
```

- [What a rule can check](code.md#what-a-rule-can-check) has all kinds. One that can't be told, such as with an expression that's wrong, is refused
- `/breaches` has what isn't as the rules about the model want it. For rules about files it's `no-code` in `/breaches/summary`, as a server has none:
  [excalipanel-cli](code.md#at-the-command-line) checks them where the files are, with the rules from here
- What was decided for the organization on its radar counts as well
- `PATCH` changes single fields. Exceptions come and go one by one, `null` takes one away
- A repository goes with all places in it

## Versions and going back

```bash
api -X POST $at/landscapes/$L/versions -d '{ "id": "before-move", "name": "Before the move" }'
api "$at/landscapes/$L/objects/shop?version=before-move"
api -X POST $at/landscapes/$L/reverts -d '{ "version": "before-move", "reason": "The move was called off" }'
```

- `?version=` shows how something was then. It can't be changed in any way. A version only has a name and notes that can be
- Going back is for all of a landscape, and needs a reason. How it is now is kept as a version first: `kept` in the answer. Decisions, proposals and the history stay
- `/reverts` has each time that somebody went back, who, when and why. Like all of the history, that's only ever added to
- Versions are kept until somebody deletes them, and nothing does that by itself. Because there's no way back after that, a program needs a key for admins, while in the app whoever
  edits can do it. That it was deleted, and by whom, stays in the history, and links that showed it say that it's gone
