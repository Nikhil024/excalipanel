# For other programs

A [server](sharing.md) has an API at `/api/v1`. Programs read and change shared landscapes with it, by the same rules as people in the app.

- **[openapi.json](api/openapi.json)** describes every operation. Each server has its own at `/api/v1/openapi.json`, and a page
  to read at `/reference`
- **[operations.csv](api/operations.csv)** says what there is for each operation of the API that this was compared with, or why there's none. Only what it does is
  comparable: addresses and contents are other ones, so a program for that API doesn't work with this one
- **[The model](api-model.md)** has examples for objects, connections, tags, technologies, teams, decisions, proposals and versions
- **[People, comments, links and history](api-people.md)**: what a key can do about these, and what's left to people
- **[Diagrams and flows](api-diagrams.md)**: what's on them, pictures, and flows as text or code
- **[Imports and exports](api-jobs.md)**, and how to keep a landscape in step with files from a pipeline
- **[Clients](../../service/clients/README.md)** for TypeScript and Java. **[Assistants](assistants.md)** come in over MCP
- **[Webhooks](api-events.md)** tell other programs of changes, and **[this](api-assessment.md)** is what a security assessment is given

## Begin

An admin turns on *Other programs can get at landscapes* in the settings of the organization, and makes a key under *Programs*. It's shown once.

![Keys, and how much they ask for](screenshots/403-keys-and-their-use.png)

```bash
curl -H "Authorization: Bearer $EXCALIPANEL_KEY" https://diagrams.example.com/api/v1/landscapes
```

```bash
curl -X POST -H "Authorization: Bearer $EXCALIPANEL_KEY" -H "Idempotency-Key: add-stock-1" -H "Content-Type: application/json" \
  -d '{ "name": "Stock", "kind": "system", "labels": { "cmdb": "4711" } }' https://diagrams.example.com/api/v1/landscapes/<landscape>/objects
```

## Keys

| | Reads | Reads and changes | Also looks after people and landscapes |
|---|---|---|---|
| In the API | `read` | `write` | `admin` |
| Look at landscapes, and export | Yes | Yes | Yes |
| Change what isn't locked, comment, work on proposals | No | Yes | Yes |
| Change what teams have locked | No | No | Yes |
| Share by link | No | If editors can | If there can be links |
| Import into a landscape | No | No | Yes |
| Go back to a version, delete one, members, invitations, new and deleted landscapes | No | No | Yes, if it's for all landscapes |
| Make keys, or delete the organization | No | No | No, only people do |

A fourth one, `report`, only [tells of releases](releases-and-reviews.md#from-a-pipeline), changes those that it told of, and tells [what runs in a cluster](what-runs.md#a-cluster-that-tells-of-itself). It reads nothing.
Whatever a key may do, it goes by [the rules of a landscape](releases-and-reviews.md#only-by-proposals): if that's only changed by proposals, so it is for keys.

- A key is for all landscapes of its organization, or for some. Any other is as if it weren't there
- It belongs to the organization. If whoever made it leaves, it goes on, so look through the list then
- What it changes has its name on it, in the history as well as under activity. It's no member, and doesn't count as one
- It can end by itself, be given another secret, with the one before going on for up to a week, or be revoked. That works from the next request on
- The server keeps a fingerprint of it, from which nobody gets back to the key. It begins with `exk_`, so that programs that look for leaked secrets can find it

## What's the same everywhere

- **Ids** never change and are never used again. You can choose the `id` of something new, up to 64 letters, digits, `-` and `_`
- **Names of your own**: `externalId` for where it came from, `handles` for what a program that looks at code calls it, and `labels` for anything else you want to
  note, such as `{"cmdb": "4711"}`. Lists can be searched by each, for example `?label=cmdb:4711`
- **Lists** come in pages of 50. `limit` can be up to 200, and `next` is the `cursor` of the page after it. While others add and delete, nothing is left out or comes twice
- **Changing** something sends only the fields to change. `null` brings back what's there by default. Lists replace the ones before, and labels are changed one by one
- **Proposals and versions**: with `?draft=<id>` most of it works on a proposal. With `?version=<id>` it can be looked at as it was then, and not changed
- **Asking twice**: give each change an `Idempotency-Key`. If the answer is lost, ask again with the same one within a day. It's done once, and the answer is the same
- **Revisions**: answers have a `Revision`. Send it back as `Expected-Revision` with a change. If somebody changed the same field since, nothing is done and you get `both`.
  If they changed something else, both changes are kept. Without it, the last one wins
- **What isn't known is refused**: a misspelled field or word in the address is an error, and never just ignored

## If it doesn't work

`error` is for programs and doesn't change. `message` is for people.

| Status | `error` | |
|---|---|---|
| 400 | `bad-request` | What was sent makes no sense |
| 401 | `sign-in` | No key, or one that doesn't work any more |
| 403 | `not-allowed` | The key can't do this |
| 404 | `not-found` | It isn't there, or not for this key |
| 409 | `conflict` | It can't be done as things are, such as a name that's taken |
| 409 | `both` | Somebody changed the same. `both` lists what |
| 410 | `behind` | Too much was changed since the expected revision |
| 422 | `wrong` | The model can't be like this. `wrong` has the record, the field and a code |
| 429 | `too-many` | Wait for as many seconds as `Retry-After` says |
| 503 | `busy` | The same is still being done, by its `Idempotency-Key`. Ask again with it after `Retry-After` |
| 503 | `away` | The server can't reach its database just now, which can only be if that's [Postgres](postgres.md). Ask again, with an `Idempotency-Key` if something was to be changed |

## Limits

What looks, changes, imports and exports is counted by itself, and each has a limit for a minute, for all keys of an organization together. Each answer says how it stands, with
`RateLimit-Limit`, `RateLimit-Remaining` and `RateLimit-Reset`. Admins see under *Programs* how much each key asked for on which day. Whoever runs the server sets the limits.

## What stays

Version 1 can get more operations and more fields, so skip those you don't know. Nothing is taken away or changes its meaning. If that's needed one day, it's `/api/v2`, next to this one.
