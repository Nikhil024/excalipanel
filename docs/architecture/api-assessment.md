# For a security assessment

Some programs and people assess the security of a design, and need to know the architecture for it. This says what of a landscape they get, what they don't, and who decides that. It's a file
that whoever has the landscape makes, looks at, and passes on.

**There's no integration with any vendor.** Seezo has one with another program, which is where the idea is from. Its contract couldn't be looked at, and nobody there has seen this format.

| | |
|---|---|
| Mapping, boundary, a program that makes and reads the file | Done, with the example that comes with the app |
| A vendor takes it | **Blocked** until it was tried with their permission, with made-up data at first |

## How to do it

```bash
cd service/examples/assessment
python3 assessment.py make landscape.json > context.json
python3 assessment.py read context.json
```

1. Export the landscape as *Model (JSON)*, or only a domain or a system of it, and leave on that private things are left out. [`landscape.json`](../../service/examples/assessment/landscape.json) is that of the
   example
2. `make` takes over what's in the table below, and nothing else. **Read what comes out**: nothing can know that a name is a secret
3. Pass on the result, [`context.json`](../../service/examples/assessment/context.json), and never the export itself
4. `read` does what the other side does first: it refuses what isn't whole or has more in it than it should, and lists stores, tags and what crosses the edge of your systems

`context.schema.json` describes the file. The program needs Python and nothing else, and connects to nothing.

## What they get

| In the file | From | What it's for |
|---|---|---|
| `about.name`, `label`, `revision`, `exported` | The landscape, and the version or proposal if it's one | To tell what was assessed, and whether it changed since |
| `domains` | Domains: id and name | Which area something belongs to |
| `parts[].id`, `name`, `type` | Objects | What there is: actor, system, app, store, component or group |
| `parts[].within`, `domain` | Parent and domain | What runs in what |
| `parts[].external` | External | Whether others run it |
| `parts[].status` | Status | Whether it's there already, still, or not any more |
| `parts[].technologies` | Their names | What it's built with |
| `parts[].tags` | Tags as `Group: Tag` | What you've marked, such as `Data: Card data` |
| `connections[]`: `from`, `to`, `via`, `direction`, `name`, `status`, `technologies`, `tags` | Connections | What talks to what, over what, and about what |
| `outside` | What's led to but wasn't exported: id and name | Where it goes on |
| `caption`, `description` | The same | **Only with `--with-texts`.** They explain the most and give away the most |

What an assessment would like to know and a model doesn't have: trust boundaries, how somebody signs in, encryption, what kind of data something has, and which ports are open. Only `external`, tags and texts hint at
it. Don't take it for safe if nothing is there.

## What isn't sent

Diagrams and where things are on them, flows, pictures, drawings. Teams, people, comments and who changed what when. Decisions, other versions and proposals. Links, ids of other programs, handles and labels, as they
often lead into your network. Icons, colours, dates. The id of the project.

The export takes out mail addresses, paths, and addresses with a key or password. `make` and `read` refuse a file that still has a mail address or a password in an address.

## Who decides

- **Whoever may export the landscape, each time, by making the file.** That's everybody who may look at it. This way is recommended. The other side gets a copy of one moment, and nothing that leads back here
- **An admin, by giving a key**, if it's to be done again and again. It's one that only reads, for this landscape only, with an end: *Programs*, *New key…*, *Reads*, *Only these*, *30 days*. The same fields are in
  `/landscapes/{landscape}/objects` and `/connections`. Other landscapes are as if they weren't there, nothing can be changed, and the page shows how much was asked for. **But a key reads more than the table has**: also
  texts, links, teams, labels and versions of this landscape. If that's too much, use the file, or run `make` on your side and give nobody a key
- To take it back, revoke the key. It ends with the next request. What was given already is theirs, so agree on what happens to it before
- A [webhook](api-events.md) isn't meant for this

## What was tried

`cargo test -p excalipanel-service --test assessment`, and with `-- --ignored` the program too. The export in the example is what the server really gives. Something private is put into each place that isn't to be told, and
looked for in the result. All data is made up.

To take a vendor out of *blocked*: their permission in writing, a place for tests of theirs, this example as the only data, and a note here of what they took, what they refused and which version it was.
