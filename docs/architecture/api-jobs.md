# Importing, exporting and pictures for other programs

What takes a while is a job of the [API](api.md). You ask for it and get a job at once, look at how far it is, and fetch the result. The examples leave out the
beginning of the addresses, `/api/v1/landscapes/<landscape>`.

```bash
at=https://diagrams.example.com/api/v1/landscapes/<landscape>
curl -X POST -H "Authorization: Bearer $EXCALIPANEL_KEY" -H "Content-Type: application/json" -d '{ "format": "pdf" }' $at/exports
curl -H "Authorization: Bearer $EXCALIPANEL_KEY" $at/jobs/<job>
curl -H "Authorization: Bearer $EXCALIPANEL_KEY" -o landscape.pdf $at/jobs/<job>/result
```

## Jobs

`state` is `waiting`, `running`, `done` or `failed`, and `progress` goes from 0 to 100. If it failed, `problem` says why, and nothing was changed.

- **Who gets it**: whoever asked for it, and keys for admins. Whether they may is looked at when it's asked for, when it's begun, and again when the
  result is fetched
- **Results are kept for a day**, and that there was a job for 30 days. `DELETE /jobs/<job>` is for those that you don't need any longer
- **If the server is stopped**, jobs go on when it's started again. One that was stopped twice in the middle fails, and so does one that waited for more than a day
- **How many**: an organization can have 20 waiting, and one is done at a time. A result can have 64 MB, and all that are kept 256 MB. Each job, and each look
  at a file before importing it, counts for the limits of a minute

## Importing

The body is the file as it is: JSON or YAML of [our schema](exchange-2.json), files of IcePanel, C4 diagrams of Mermaid, a [model by hand](by-hand.md), or one
of [Structurizr, LikeC4 or Backstage](by-hand.md#from-other-tools), up to 8 MB. If it's in several files, send a ZIP with them. All that's said about
[importing in the app](exchange.md#import) is so here too.

`POST /imports/check` says what would come of it and changes nothing, so a key that reads is enough. `changes` has it field by field, `issues` what's
wrong with its line, and `nothing` is `true` if all of it is there already.

`POST /imports` does it. That needs a key for admins, or with `?draft=<proposal>` one that changes. It's one change in the history. The
result of the job is the same as that of the check.

- `known=keep` leaves what's there already as it is
- `rest=remove` takes out what's no longer in a model by hand, and refuses if that's [more than a quarter](by-hand.md#again-and-again). `rest=force` does it
  however much it is. If nothing is said it's `keep`, and other formats have nothing else. `counts` says how much is `gone`
- `issues` and `notes` say the `file` if there are several
- What was left out of an export as private isn't taken for a change when it comes back: such texts and links stay as they are
- A file can have 20,000 rows, and objects can be in 100 others at most
- **The same file again changes nothing**, as things are known by the ids in the file. The same `Idempotency-Key` gives the same job
- **If anything is wrong, nothing is imported**
- With `Expected-Revision` it's only done if nothing at all was changed since. Without it, it's worked out by how things are when it's its turn
- An `.excalipanel` file is refused, as in the app: it's a landscape of its own, and there'd be no way to tell what of it is here already

## Exporting

`POST /exports` with a `format`:

| | |
|---|---|
| `json`, `yaml` | The model by our schema. `schemaVersion` says up to which version you can read, 1 or 2. Without anything of [the diagrams of C4](c4.md) in it, it's always 1. If it needs more, the export fails and says so |
| `excalipanel` | All there is, with versions, proposals and images. Only of a whole landscape as it is now |
| `pdf`, `html`, `markdown`, `llms` | Documents. A PDF can have a `paper` and an `orientation` |
| `objects-csv`, `connections-csv`, `dependencies` | Tables |
| `by-hand`, `structurizr` | [The whole model as a text](by-hand.md), to go on with by hand or in another tool. `ids` puts an id beside each name |

`domain`, `object`, `diagram` or `flow` export a part of it, and `draft` or `version` how it is there. `redact` is on if nothing is said, as in
[the app](exchange.md#leaving-out-whats-private).

## Pictures

`POST /diagrams/<diagram>/pictures`, for which `{}` is enough:

| | |
|---|---|
| `format` | `png`, `svg` or `pdf` |
| `theme`, `background` | `light` or `dark`, and whether there's a color behind it |
| `width` or `scale` | In pixels, or how much larger than on the screen. A PNG can have 40 million dots |
| `paper`, `orientation` | For a PDF. Without a paper the page is as large as the diagram |
| `flow`, `path` | With the numbers of a flow's steps, or only those on the way over one path |
| `focus`, `hide` | `{ "tags": [], "technologies": [], "teams": [], "status": [] }`. The rest is dimmed, and what's hidden is in no part of the file |
| `editable` | Puts the drawing into a PNG or SVG, for Excalidraw |
| `draft`, `version` | Of a proposal or a version, which is said below the picture |

## From a build

`excalipanel-sync` keeps a landscape as it's in a file. It's built along with the server, needs neither a desktop nor a window, and is in the same image.

```
excalipanel-sync check <file>     says whether the file is right by itself. It needs no server and no key
excalipanel-sync diff <file>      says what importing it would change. A key that only reads is enough
excalipanel-sync import <file>    says it too, and imports it if there's something to change
```

```
+ object “Shop API”
~ object “Shop”, caption: “Sells things” -> “Sells all sorts of things”
1 new, 1 changed, 8 as they were.
```

`EXCALIPANEL_ADDRESS`, `EXCALIPANEL_LANDSCAPE` and `EXCALIPANEL_KEY` have to be in the environment. `--draft <id>` works on a proposal, `--keep` only adds, and
`--json` is for other programs.

| Ends with | |
|---|---|
| 0 | All is well, also if there was nothing to do |
| 1 | It was called wrongly, or something in the environment is missing |
| 2 | The file is wrong. Each thing is said with its line |
| 3 | The server refuses: the key is wrong, or not enough for this |
| 4 | The server can't be reached, or takes too long. It was tried four times |

- What it said is what's done. If somebody changes something in between, it looks again
- The key is only taken from the environment, never sent anywhere but to the address, and in nothing that's written, even if a file or the server has it
- [Examples](../../service/examples/ci/README.md) for GitHub Actions and GitLab CI: pull requests show what would change, and the main branch imports

It's a program of its own rather than a script because it reads a file by the same code as the app and the server. So what's wrong is found before there's a
server or a key, and there's nothing else to keep in line with. It isn't a part of the server's program, as a build has no use for that.

[`excalipanel-cli`](code.md#at-the-command-line) can do that and much more: what's in several files, what's to be taken out, rules, and the code against the
model. `excalipanel-sync` stays for what it does.

## Where it is

`service/src/v1/jobs.rs` and `service/src/bin/excalipanel-sync.rs`. The tests are in `service/tests/v1_jobs.rs` and `v1_sync.rs`:

| | Test |
|---|---|
| The same import, asked for twice or with the same content, changes the model once | `the_same_import_changes_the_model_once` |
| One that fails leaves nothing | `an_import_that_fails_leaves_nothing` |
| Rights are looked at again before a result is given | `rights_are_looked_at_before_a_result_is_given` |
| Jobs go on after the server was stopped | `jobs_go_on_after_a_restart` |
| A build that runs twice does nothing the second time | `the_second_time_there_is_nothing_to_do` |
| Wrong files and missing keys are said plainly, and the key is in nothing that's written | `what_is_wrong_is_said_plainly`, `nothing_odd_gets_into_the_log` |
| The commands in the examples do what they should | `the_examples_work` |

**Not tried**: the two examples on GitHub and GitLab themselves. Their commands were run by the test, and the files were only read as YAML.
