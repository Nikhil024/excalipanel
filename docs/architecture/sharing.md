# Working on a landscape together

The app needs no server, and never will for files of your own. A server is for landscapes that several people work on at the
same time, for discussing them, and for showing them to people without the app. You run it yourself: it's one program,
`excalipanel-server` from the folder `service`, and one folder with its data, or [Postgres](postgres.md) if you want that. [How to run it](../../service/README.md).

This is how it's built, and what it promises. Whatever is checked is checked by the server. The app hides what somebody can't
do, but nothing depends on that.

```mermaid
flowchart LR
  subgraph yours[A computer]
    app[Excalipanel]
    files[(Files of your own)]
    copy[(Copy and queue\nof shared landscapes)]
    app --- files
    app --- copy
  end
  subgraph server[Your server]
    api[Requests, events, pages]
    rules[The same rules\nas in the app]
    policy[Who may do what]
    db[(server.db\nand images)]
    jobs[Weekly versions,\nbackups, mail]
    api --> policy --> rules --> db
    jobs --> db
  end
  browser[A browser] -->|only what a link has| api
  app -->|requests with an id| api
  api -->|events in order| app
  api <-->|sign-in| idp[Your identity provider\nOpenID Connect]
  jobs --> smtp[Your mail server]
  db -.-> backup[(Backups)]
```

## What's where

- **Files** (`.excalipanel`) stay as they are. They're never uploaded by themselves: publishing one makes a landscape on the
  server from a copy of it, and the file goes on by itself
- **A shared landscape** is a project like in a file, kept by the server. The server is the only one that changes it. It goes by the
  code that the app has too (`src/architecture`), so there's one set of rules for what a model can be
- **Organizations** hold landscapes, members, teams and settings. Nothing in one is seen in another. Ids of records are only looked
  up within their landscape, and the ids of landscapes are made by the server, so the same id in two organizations is two things

## Who may do what

How organizations are looked after is in [a page of its own](organizations.md).

Somebody has a role in an organization, and for each landscape none, view or edit. Without a grant there's no access. What they have comes from two sides, and the most counts:

- **By themselves**: what they were given for this landscape, and if nothing was said about it, what they have for all landscapes
- **By each team they're in**: what [the team was given](organizations.md#what-a-team-may-do) for this landscape

A viewer never does more than look, whatever a team has. All that asks goes through one place, `orgs.rs` and `policy.rs`, which looks it up anew each time. So taking somebody out of a team counts
from the next request on, and what they had open is closed: in the app, in a browser, and for assistants that act for them.

| | Admin | Editor with edit | Editor or viewer with view | Whoever has a link |
|---|---|---|---|---|
| Look at a landscape | Yes | Yes | Yes | Only what the link is for |
| Change what isn't locked, and proposals | Yes | Yes | No | No |
| Change something locked | Yes | If they're in a team that owns it | No | No |
| Keep versions, merge proposals | Yes | Yes, if what changes is theirs to change | No | No |
| Comment, answer and resolve | Yes | Yes | Yes | No |
| Export | Yes | Yes | Yes | No |
| Make and revoke links | Yes | If the organization lets them | No | No |
| Go back with a whole landscape, import into one | Yes | No | No | No |
| Members, teams, settings, landscapes | Yes | No | No | No |
| Invite people | Yes | If the organization lets them, with no more than they have | No | No |
| Copy it to another organization | If they're an admin there too | No | No | No |

It's checked with each request, for each change that comes of it, and again for whoever is listening when anybody's rights change.

[Boards](boards.md) have the same three, and go by the landscape that they're in, or by what somebody has for all landscapes. What's different is [in a table](boards.md#whom-its-for).

### What a lock is about

An object that's **locked** and has teams can only be changed by these teams and by admins. That goes for

- its own fields, moving it, deleting it, and whatever takes it along, such as deleting what it's in
- connections that go **out** of it
- the diagrams, groups of diagrams and flows directly inside of it

It isn't about what's inside of it: that has owners of its own. Anybody who can edit may also take it off a diagram that isn't its
own, connect something to it, and change it in a proposal. Merging that is a change like any other.

Teams are those of the organization, with the same ids in all of its landscapes. What one is called is changed on its page, and the server brings that to
each landscape. An editor can have a landscape know a team that it didn't know yet, exactly as it is, and change nothing else about it.

IcePanel's guides say two things about what's nested, so this takes the stricter one for diagrams and flows (C10).

## How changes travel

1. Whoever opens a landscape gets all of it with the number of its last change
2. They're told of each change since, in order and without gaps. Each event has its number, so after a break the app says which one
   it had last, and gets the rest
3. A change is asked for with an id of its own and the number that the app had seen. The same id twice is done once, and answered
   the same
4. If others changed something since, the server joins both by the rules of [merging proposals](history.md#merging): different fields and
   different things on a diagram go together. If it's the same field, or something that's gone, nothing is done, and the app is told what
   it was about
5. In the app a change is seen at once. It's sent behind that, and what comes from others goes below what's still to be sent.
   Undo takes back what's one's own and nothing else. If others built on something, it can't be undone any more, and it says so
6. If the server was put back from a backup, whoever has a copy of what came after that loads all of it again. A backup has a name of its own,
   which tells them apart, also once the numbers are the same again

## Without a connection

- The app opens files and drawings, and saves them, whatever a server does. Nothing waits for one
- A shared landscape that was open stays open, and says that it's not connected. What's changed is kept on this computer until it can be
  sent, also over a restart
- Once it's back, it first asks what it may do now, then gets what others did, and only then sends its own. Whatever can't be joined
  is shown, and nobody has to do it again from memory: it can be kept as a file
- Signing out, or with another account, deletes the copies of shared landscapes from this computer

## What's kept, and for how long

| | Where | Until |
|---|---|---|
| Every change of a landscape, with who made it | `server.db` | The landscape is deleted, and 30 days |
| Images | `server.db`, once for each landscape | The same |
| Versions, proposals, decisions | In the landscape | Somebody deletes them |
| Comments | By themselves, not in the landscape or its versions | They're deleted, or the landscape is |
| Invitations and requests to join, with the addresses in them | `server.db` | 90 days after they're settled or ran out |
| [Boards](boards.md), with their images | `server.db`, each element as it is now, without what it was before | They're deleted, and 30 days |
| Who opened and changed which diagram or flow, by day | `server.db` | 90 days, and after that only how often |
| Mail | `server.db` | It's sent. That it was is known for 90 days |
| Sessions | `server.db`, only as a hash | Signed out, 30 days, or 14 without use |
| Backups | The folder you say | As many as you say |

With an identity provider, passwords of people are never here: it has them, and also confirms addresses and helps those who forgot. Without one there are [accounts with a password](accounts.md), of which only what Argon2id makes of it is kept.

## What it doesn't do

- **Several servers for the same data.** One process holds what's open. For what a team does that's plenty, and it can be moved
- **Hide a part of a landscape** from somebody who may look at it. Links can be for a part, members see all of it. To keep something
  from members, put it into a landscape of its own
- **Keep AI away for sure.** The app asks whether the organization allows it, and does as it's told. Whoever may read a landscape can still copy it into
  something else
- **Encrypt from whoever runs it.** Somebody with `server.db` can read it
