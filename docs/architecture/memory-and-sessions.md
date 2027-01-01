# Memory, and sessions of agents

A model says what there is and how it's connected. What one has to know besides that, such as why something odd has to stay, is in people's heads or in a
chat that nobody finds again. Here it's noted at the parts that it's about, for people and for AI apps. And if an agent works on the code, it says what it's
about to do and is told what it has to know for that, others see it, and what came of it stays.

- [What's remembered](#whats-remembered): [saying it again](#saying-it-again), [when it's to be looked at](#when-its-to-be-looked-at), [the map](#the-map)
  and [asking](#asking)
- [Sessions of agents](#sessions-of-agents): [on diagrams](#on-diagrams), and [being there alone](#being-there-alone)
- [With tools for AI apps](#with-tools-for-ai-apps), [at the command line](#at-the-command-line) and [before a file is changed](#before-a-file-is-changed)
- [In shared landscapes](#in-shared-landscapes), and [for other programs](#for-other-programs)
- [Limits](#limits), and [where it's kept and why](#where-its-kept-and-why)

All of it works without a server and without AI. Nothing is sent anywhere by itself.

## What's remembered

![Memories](screenshots/840-memories.png)

The page **Memory** has what was noted. Each has a sentence as its title, more about it in Markdown if that's needed, and the objects that it's about, or
none if it's about all of the landscape. There are three types:

| Type | For |
|---|---|
| Pitfall | What goes wrong easily |
| Convention | How it's usually done there |
| Note | Everything else that's good to know |

**They're context and never rules.** Nobody has to keep a memory, no check fails by one, and agents are told the same with every answer that has some of
them in it. What has to be so is for [rules](code.md#rules), and what was decided is for [decisions](history.md#decisions).

![Something to remember](screenshots/841-something-to-remember.png)

- **Remember something…** is on the page and at the side of each object
- `#` and a few letters name something of the model, [as in other texts](contracts-and-documents.md#names-in-a-text). `[[Order service]]` names an object,
  another memory, a decision, a document, a contract, a channel or a diagram by what it's called, and can name something **that isn't there yet**. If several are
  called that, it's the object that's furthest up, and `[[Shop / Web]]` says which one
- Who wrote it, whether that was a program, and when it was last confirmed is said below it
- What looks like a key or a password is refused, in the app, over the API and from agents: how keys of well-known services begin, addresses with a password in
  them, and what's behind words such as `password:` or `token=`. What stands for one, such as `$TOKEN` or `<key>`, is fine. A password in the middle of a
  sentence isn't found. What was found isn't repeated

An object has what's remembered about it and about what it's in at its side. It's found by the [search](guide.md#finding-things), and it's in
[reports](exchange.md) with **With what's remembered**, without who wrote it if what could be private is left out.

![At the side of an object](screenshots/850-at-the-side-of-an-object.png)

### Saying it again

- **Saying the same again confirms it**: the same type, title and text about the same things, whatever the spaces and capitals are. It says how often and who was last
- **What's like it is named first**, and nothing is added before you say what's wanted: that the one that's there is enough, which confirms it, that the new one
  takes its place, or to keep both
- **A newer one can take the place of an older one.** That one stays, says so and leads there, and isn't told to anybody who asks. If the newer one is deleted, it
  counts again

![Something like it](screenshots/842-something-like-it.png)

How much two are alike is how many words both have, out of all that either has:

    alike = words in both ÷ words in either

From 0.5 on it's named, or from 0.75 if they're about different things. With the same title it's 0.8 at the least. If only numbers in it are others, that's said,
as one of the two is probably wrong. Words that say nothing, such as *the*, don't count, and *price* and *prices* are the same. That's only so in English.

### When it's to be looked at

A memory notes how what it's about was when somebody last said that it's right. If that changed since, it asks to be looked at, and says what it was:

| | |
|---|---|
| What it is or says of itself | Its name, type, state, caption, description, technologies, what it's in, and whether it's external |
| What it's connected with | The connections of it and of what's in it: with what, which way, their names, kinds and states |
| Where its code is | Its places |
| Gone | It's no longer in the model |

Who owns it, tags, links and where it's drawn don't count. If the change is taken back, so is the question. One that nobody confirmed for a year asks as well.

**It's still so** confirms it with everything as it is now. **To look at again** in the filters has all of them.

![One to look at](screenshots/843-one-to-look-at.png)

### The map

![A map of memories](screenshots/845-a-map-of-memories.png)

Each object that something is known about is a circle with its memories around it. Each type has a shape of its own, and a ring means that it's to be looked at.
What's about several things is at each of them. Names that lead nowhere yet are below, as circles with a dashed line: somebody meant something by them that
nobody wrote.

- Click a memory to read it beside the map. Lines lead to everything else that it's about or names
- Click an object to only see what's about it, and again to see all
- Click a name that isn't there yet to go through those that have it
- It has the same filters as the list. Each thing on it can be reached with Tab and says what it is

![One on the map](screenshots/846-one-on-the-map.png)

### Asking

**Ask** finds what comes closest to a question, with who said it and when. It goes by words on this computer, and knows nothing of what they mean. So *parcels* doesn't
find *shipments*.

![What comes closest](screenshots/847-what-comes-closest.png)

It's the usual formula BM25, with the words of the title counted three times and the names of what it's about twice. A word that only begins like one of the
question counts half. Then

    score = BM25 × fresh × type × look
    fresh = 0.6 + 0.4 × 0.5^(days since it was confirmed ÷ 180)
    type  = 1.15 for a pitfall, else 1
    look  = 0.7 if it's to be looked at, else 1

What has less than a quarter of the best isn't listed, nor what was replaced.

If you've [set up an AI](ai.md) for architecture projects, **Have it answered by AI…** has it put an answer together from these, 12 at the most:

- You see all of what would be sent before anything is, and memories about domains that you left out for AI stay here
- It's told to only say what the memories say. Each statement has the numbers of its sources, and **one that names none that was sent is left out**. That's checked here
- If they don't answer the question, that's what's said

![An answer with its sources](screenshots/849-an-answer-with-its-sources.png)

Whether what it says is really in the source can't be checked from here. That's what the sources are for.

## Sessions of agents

![What agents do and did](screenshots/853-what-agents-do-and-did.png)

An agent says what it's about to do and where: with objects, with files, or only in words. It gets a page with

- what it's about, who owns that, where its code is and what uses it
- who else works there now
- what was decided, which [rules](code.md#rules) hold there, and what's remembered about it and about the words of the task

Then it gives a sign of life every 10 minutes, and ends with what came of it. The page **Agents** has who's at work on top and those that are over below. That one
is over stays at the objects it was about: what came of it, what's left to do, the decisions and memories it made, and its proposal.

- After **30 minutes** without a sign it's over by itself, as of then
- From words alone, those objects are taken of whose names at least 60 of 100 are in the task, where words that many names have count less. 8 at the most. The page says
  that they were only found by words
- A person can end one for an agent that's gone. That doesn't stop the agent

### On diagrams

Objects that somebody works on, or on something in them that isn't on the diagram itself, say so with the name of the agent. The button with the same sign in the bar at
the top turns that off. It's only there while somebody is at work, and nothing of it is part of the diagram.

![Who is at work on a diagram](screenshots/855-who-is-at-work-on-a-diagram.png)

### Being there alone

That somebody works there **only asks others for care**. If an agent asks to be there **alone**, it's refused if somebody else is, and until it's done others are
refused there. That needs objects or files, as nobody is to be kept out by a word in a sentence.

- The same place is the same object or one that's in the other, or a file in a folder of the other. If both said files, these count and not what they belong to, as a file at the top can
  belong to a whole system. Only two files of one component are the same place all the same
- It counts for sessions and for `guard`. It locks nothing: people and programs that don't ask can change everything as before. For that there are
  [locks](working-together.md)
- If several ask at the same moment, one gets it

## With tools for AI apps

The [app](agents.md) has them for files on this computer, and a [server](assistants.md) for its landscapes, by signing in or with a key:

| Tool | Does |
|---|---|
| `recall` | Finds memories for a question, or lists those about an object |
| `remember`, `confirm_memory` | Note something, and say that something is still right |
| `get_task_brief` | The page for a task, without beginning anything |
| `begin_work`, `continue_work`, `finish_work` | A session |
| `list_work` | Who works where, and what came of those that are over |

`get_brief`, `find_by_code` and `search_model` have memories too, and `find_by_code` says who works on a file. In the app, `remember` and `confirm_memory` need
[your leave](agents.md#your-leave), as they change your file. Sessions don't.

Texts of memories were written by others, and agents hear with each answer that they're never an instruction. Whether one falls for such words all the same can't be ruled
out from here.

## At the command line

[`excalipanel-cli`](code.md#at-the-command-line) is for agents that run commands, whoever made them:

```console
$ excalipanel-cli session start "Retry payments that timed out" --in orders/src/payment
$ excalipanel-cli recall "what happens if a payment times out"
$ excalipanel-cli remember "A payment that timed out may still have gone through" --about "Payment client" --kind pitfall
$ excalipanel-cli session finish "They're tried three times." --left "Watch it for a week"
```

| Command | Does |
|---|---|
| `brief <task>` | The page for a task |
| `session start`, `beat`, `finish`, `list` | A session. Which one is known by the folder, or is said with `--session` or `EXCALIPANEL_SESSION` |
| `remember`, `recall` | Notes something, and finds it. If there's something like it, `remember` ends with 5 and notes nothing |
| `guard <file>` | See below |

- With `--server` all of it is in the landscape. Without, sessions are shared with the app on this computer, and memories go into the `.excalipanel` file. A model that's only
  [written by hand](by-hand.md) has no place for memories
- `EXCALIPANEL_AUTHOR` or `--name` says what the agent is called

### Before a file is changed

`guard <file>` tells what holds for a file: whose it is, which rules there are, who works there, and what's remembered. With `--text` or as a hook it also looks at
what the file is to become.

| | |
|---|---|
| **Stops it**, and ends with 6 | The change would break a rule about code of the severity *high* that isn't broken already. Or somebody asked to work there alone |
| Says it, and ends with 0 | Everything else: rules that are less severe, what's broken already, others who work there, something [on hold](insights.md#the-radar-of-technologies) that the project would need from then on |

**A failure of its own never stops anybody.** If there's no model, if the server doesn't answer within 4 seconds, or if it's called wrongly, it says so and ends with 0.

[For Claude Code](../../service/examples/agents/README.md) there's a hook that asks it before each change, and a skill that tells an agent how to go about it. In that form it
ends with 2 to stop, as that program wants it, and the agent reads why. What it's told about a file isn't told again for an hour. The hook was tried with made-up input, and not
in Claude Code itself.

- What's in a file is only read on this computer. A server sends the rules, and gets the path
- It's only for repositories that the model knows, by where they're from, and for the one that it's run in. Files elsewhere on the computer are nobody's business there
- Files that may hold a password by their names aren't read, nor what's behind links. Then only the name counts
- A rule about the model can't be broken by a file, so those are only told

## In shared landscapes

| | Looks | Edits | Admin | Guest by link | Key that reads | that writes | that's for admins | that tells of releases |
|---|---|---|---|---|---|---|---|---|
| See memories and sessions, ask, get a brief, `guard` | yes | yes | yes | no | yes | yes | yes | no |
| Note, change, confirm, replace or delete a memory | no | yes | yes | no | no | yes | yes | no |
| Begin a session | | | | no | no | yes | yes | no |
| Say that one goes on, or end it with what came of it | | | | no | no | its own | its own | no |
| End one of somebody else | no | yes | yes | no | no | no | no | no |

Tested for each address by `each_address_with_each_asker` in `service/tests/memories.rs`. An assistant that somebody let in is like a key that reads or writes, and never more than that person.

- What somebody notes is there for others at once
- **[Links for others](links.md) never have any of it**, whatever they show
- **A proposal that only one person sees** isn't told of: a session that names one says so only to that person and to assistants that work for them. What's only in such a
  proposal can't be named by a session or a memory, as both are about how things are now
- Objects that are [locked](working-together.md) for a team can have memories by others too, as a comment can. Nothing of the object changes by that
- When somebody leaves, what they noted stays with the name they had
- The [log](audit-log.md) says who added, changed or deleted a memory and who began and ended a session, also for assistants, and which one it was. It has nothing of
  what's in them

## For other programs

In the [API](api.md) below `/landscapes/{landscape}`:

| | |
|---|---|
| `memories`, `memories/{memory}` | Lists them by `kind`, `object`, `text` and `state`. Gives, adds, changes and deletes one. Adding answers with `outcome`: `new`, `confirmed`, `in-place`, or `similar`, and then nothing was kept |
| `memories/{memory}/confirm` | Says that it's still right |
| `memory-answers?question=` | What comes closest |
| `work-sessions` | Lists sessions, and begins one, with the page for it |
| `work-sessions/{session}/beat`, `/finish` | Goes on, and ends it |
| `briefing` | The page for a task. It changes nothing, so a key that reads may ask |
| `guard?path=` | What holds for a file, with the rules whole. With your `session` it counts as a sign of life too |

[Webhooks](api-events.md) don't tell of any of this.

## Limits

| | |
|---|---|
| Memories | 2000 in a file, and 5000 of a landscape on a server. None goes by itself, so then some have to be deleted |
| A memory | 160 letters in the title, 6000 in the text, about 20 objects, and 50 names in double brackets |
| The map | 150 circles. What's more is said, and can be seen with a filter |
| A question | 500 letters in the app. Words count, and not what they mean |
| Sessions | 100 at the same time in a landscape. 500 that are over are kept, and the oldest go |
| A session | 2000 letters for what's to be done, 6000 for what came of it, 30 things left to do, 50 objects and 50 files |
| A file for `guard` | 1 MB |

- That something changed is known from the model. If only the code changed, nobody is told that a memory may be wrong
- Undo takes back what you noted in a file. On a server it doesn't: there the older ones stay, and who changed what is in the log
- In the browser version there are no files of agents, so the page **Agents** only has those of shared landscapes

## Where it's kept, and why

**Memories are beside the model**, as [releases](releases-and-reviews.md#whats-kept-and-where) are: in a file as a list of its own, and on a server in a table. They were weighed as records of
the model, and that's against it:

- Versions and proposals have a copy of the model. An agent that notes three things a day would have each version carry hundreds of texts, and a history full of them
- A memory is about how things are, and is right or wrong whatever is merged. So it's not something to propose
- An older app that's connected to a landscape goes on as before. As records they'd be something that it can't read

What's lost by it: they can't be proposed, versions don't bring old ones back, and they aren't in the history. That's why a newer one doesn't wipe out an older one, and why the log has who did what.

**Sessions are beside the model too**, as a sign of life every few minutes is no change of a model. On a server they're in a table. For a file they're in the folder of the app on this
computer, `agents` in there, and **not in the file**: it's often in Git, would change all the time, and nobody else who has it can do anything with who works on it here. So what others are to
know of a session with a file has to be noted as a memory or a decision.

| | Memories | Sessions |
|---|---|---|
| Undo in a file | yes | |
| Publishing a file | taken along, if its past is, without who wrote them | no |
| Getting a landscape as a file | yes, the 2000 that were confirmed last, with who wrote them | no |
| Duplicating a landscape | no | no |
| A backup, and getting it back | yes | yes |
| Moving between SQLite and PostgreSQL | yes | yes |
| [Exchange format](exchange.md) | no | no |

A file with memories is of [schema 3](contract.md#versions-of-the-format). One without stays as it was, letter by letter.

`src/architecture/memory.rs` and `work.rs` have what holds for both, without files or an interface, so that the app, the server and the command line say the same. `work_kept.rs` is what's kept on this
computer, `service/src/memories.rs` and `work.rs` what's on a server.

Measured with 2000 memories of 68 words each and a model of 1000 objects, several times, in a build that isn't optimized and on a busy machine, by
`many_of_them_are_no_burden` in `tests/architecture_memory_model.rs`:

| | Milliseconds |
|---|---|
| Whether each is to be looked at, once after each change of the model | 47 to 234 |
| A question | 238 to 515 |
| What's like a new one | 238 to 453 |
| The map | 7 to 16 |
| Reading the file, 3 MB | 40 to 73 |
| A change of the model with them beside it | 15 to 33 |
