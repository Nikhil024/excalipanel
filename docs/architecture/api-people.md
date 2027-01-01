# People, comments, links and history for programs

What a program does with these [over the API](api.md). Everything goes by the rules that people have, so [organizations](organizations.md), [comments](comments.md),
[links](links.md) and [the history](history.md) tell what each of these is about.

## The organization and its landscapes

A key has one organization, so `/landscapes` lists the landscapes of that one: those that the key is for, and no others.

| | Needs |
|---|---|
| Look at the organization, its landscapes and who's in it | `read` |
| Change the name or the description of a landscape | `write` |
| Add, duplicate, copy or delete a landscape. Change the settings of the organization, members and invitations | `admin`, for all landscapes |

- **A new landscape** is empty, or has what's in a `project`: the contents of a file of the app, as they are
- **A duplicate** has what's in the landscape now, with ids of its own and with the teams that own things. The history, versions, proposals, comments and links
  stay behind. Whoever was given something else for the first one than for all landscapes has the same for the duplicate, so nobody sees more by it
- **Deleting** one takes it away from everybody. Whoever runs the server can still get at it for 30 days
- **Organizations** are only made and deleted by people

### Boards

[Boards](boards.md) are free drawings. They're listed, made, looked at and deleted at `/boards`, and `/boards/{board}/drawing` gives one as a file of Excalidraw.

| | Needs |
|---|---|
| List boards, look at one, get its drawing | `read` |
| Make one, empty or with a `drawing`, in a landscape or beside them | `write` |
| Delete one | `admin`, or `write` for one that this key made |

- A key for some landscapes only gets to boards in these. One that's only for some people is there for keys with `admin` for all landscapes, and isn't there for others
- One that's only for those who are named (`closed`) is only made by such a key, or by an assistant for whoever let it in
- A deleted one can be had back for 30 days, by people
- What's on a board isn't changed over the API. Several people may be drawing on it, and a program would have to put its work together with theirs

### What teams may do

`grants` of a team is [what everybody in it may do](organizations.md#what-a-team-may-do), by landscape, and is changed there with a key for admins. `byTeams` of a member is what they have that way, and from which
team. Their own `grants` are only what they have by themselves. The most of both counts.

### Copying to another organization

This takes a right in both, and no key has that. So there are two: the usual one is for the organization of the landscape, and the other one comes in a
header of its own. Both have to be for admins, and for all landscapes.

```bash
curl -X POST https://diagrams.example.com/api/v1/landscapes/<landscape>/copy \
  -H "Authorization: Bearer $KEY_HERE" -H "X-Excalipanel-To-Key: $KEY_THERE" -H "Content-Type: application/json" \
  -d '{ "organization": "<the other organization>", "name": "Shop" }'
```

- The second key is never part of an address, and it's in no answer and no log of this server. If a proxy before the server logs headers, leave this one out there,
  as you do with `Authorization`
- `organization` has to be the one of the second key, so that two keys that got mixed up do nothing
- `/copy/preview` tells what [stays behind](organizations.md#copying-to-another-organization), and how many people would see the copy at once. Send the `revision`
  that it gives as `Expected-Revision`, and exactly that is copied or nothing
- It counts as an import for both organizations

## What a key can't do about admins

**A key never decides who decides.** With a key for admins, a program does what's done every day: it brings people in, changes what they may do, and takes them out.
But only a person can

- make somebody an admin, or invite somebody as one
- change what an admin may do, take one out, or withdraw an invitation as an admin. So a key can't remove the last admin, nor any other, nor whoever made the key
- change the settings that let something out: links, other programs, assistants and AI (`links`, `integrations`, `assistants`, `ai`, `aiModels`)
- make, change or revoke keys

**Why:** a key is a secret in some configuration, and sooner or later one gets to the wrong people. An admin then revokes it, and that has to be the end of it. If a key could
make an admin, whoever had it would stay as that admin. If it could remove admins, nobody would be left to revoke it. Somebody who's an admin and has to go is made an editor
by a person first, and then a program can take them out. If you bring in people from a directory, leave its admins to a person.

Revoking a key also withdraws the invitations that it made and that nobody accepted yet. Members who came in by it stay, and so do links that it made. The lists of both say who
it was, so look through them if a key got out.

## People

- `members` lists names, roles and teams. Mail addresses, what each was given, and when they were there last are only told to a key for admins of all landscapes
- Give access with `everywhere`, for all landscapes and those that come later, and `grants` for single ones: `{ "grants": { "<landscape>": "edit", "<another>": null } }`. Null takes
  a grant away, and `everywhere` counts again. It counts at once, also for what somebody has open
- `invitations` takes up to 50 addresses at once. The answer says for each what came of it: `invited`, `member`, `bad-address`, `too-many`, or `invited-as-admin` if a person
  invited them as an admin, which stays. Without `everywhere` they only get what's in `grants`
- **The mail** says that it was sent by a program of the organization, and what the key is called. So give keys names that people understand
- If the server sends no mail, the answer has the `address` of each invitation to pass on. It's told this once. If it's lost, invite them again

## Comments

Who may do what is [the same as for people](comments.md#on-a-diagram): a key that writes counts as an editor, and one for admins as an admin. A key that reads can read
comments, and nothing else.

- What a key says has its name with *(program)* behind it, for everybody who reads it, and `program` is true. An assistant that somebody let in is called such as *Ann with
  Helper*
- `anchor` says where: `{ "diagram": "…", "object": "…" }` for the corner of an object, with `x` and `y` for another place on it, or only a diagram with a place on that. With
  `draft` it's about a proposal
- `<@id>` in a text mentions somebody. `/landscapes/{landscape}/readers` lists whom that reaches. They hear of it as of any other comment. Everybody else becomes *@somebody*
- Answers are `replies`. A program isn't told of any, so it has to look. What's answered to an assistant is told to whoever let it in
- Comments have a `revision` of their own, and none of the landscape. `Expected-Revision` is refused here

## Links

By [the same rules](links.md#making-and-revoking-them): the organization has to have links turned on, a key for admins makes them then, and one that writes if editors can.

- The answer to a new link has its `address` and the code to `embed` it, **this once**. That's also so with an `Idempotency-Key`: if you ask again, you get the link
  without its address, as that's kept nowhere. `/links/{link}/rotate` gives it another one, and closes the one before
- `DELETE` ends it at once, also where it's open
- With a password in it, asking again also takes the same secret of the key. If that was changed in between, you get `conflict`
- Whoever has a link gets at nothing of the API with it

## History

`/landscapes/{landscape}/history` lists what was done, the latest first: who, when, and what `deed` it was, such as `edit`, `merge` or `version`.
`/organizations/{organization}/history` has all landscapes that the key is for in one list. The id of an event is the same in both.

`/history/{event}/changes` lists it one by one: which field of what, and how it was before and after.

- **What it tells is what the history in the app tells, and no more.** Ids are names, and what looks like a key or a password is left out, even if it's still in the
  landscape's own records of the past. Long texts are only said to have changed
- What was changed in a proposal is told for as long as the proposal is there. After that, only that something was
- A landscape begins when it was shared. What was done to the file before that isn't in here
- What's done to organizations, members, links and comments isn't in here. Only landscapes have a history

## Counts

| | |
|---|---|
| `/statistics/by-type` | How often each kind of deed was done, and how many records of each kind were made, changed and deleted |
| `/statistics/by-entity` | Each record that was touched, with how many changes, the most first |

Both are there for a landscape and for the organization. `from` and `to` are days such as `2027-01-31`, and both are counted. They're the days of the server, as in
[what's used](organizations.md#whats-used), and `today` in the answer says which one it is there now.

`changes` of a diagram or a flow is the number that the overview shows for the same days. As there, it leaves out what the server did by itself, what's in proposals that weren't
merged, and that something was deleted, which is counted by itself in `deleted`. The overview only has what's still there. Here the rest is listed too, with `exists` as false.

There's nothing about who looked at what.

## Search

`/search?text=` finds things by name, in all landscapes that the key is for, and `/landscapes/{landscape}/search` in one. All words have to be in the name and what it's in, as in
the search of the app.

## How it's built

- `service/src/v1/organizations.rs`, `discussions.rs` and `logs.rs` describe the operations and decide nothing. What a key can't do about admins is in `orgs.rs` and `invites.rs`,
  where pages ask as well, so no other way in gets around it
- `service/src/logs.rs` works out of `changes` what was done, and notes it in `deeds` and `touched` the first time that somebody asks after a change. Both can be thrown away
  and are made again. `changes` itself has whole records, so nothing of it is ever sent as it is
- The view `names` is what people are called to others. That's where *(program)* comes from
