# The code and the model

A model says what a program should be made of, and the code is what it's made of. Here both know of each other: an object says where it is in the
code, the model is held against folders with code, rules say what's to be so in both, and a program for the command line does all of it where there's
no app. It's worked out by fixed rules on your computer, without AI, and nothing is sent or fetched unless you ask for it.

- [Where things are](#where-things-are)
- [The model against the code](#the-model-against-the-code), with [the number](#the-number) and [links that lead nowhere](#links-that-lead-nowhere)
- [Rules](#rules), with [what they can check](#what-a-rule-can-check) and [collections](#collections)
- [At the command line](#at-the-command-line), and [in a build](#in-a-build)
- [For AI apps and other programs](#for-ai-apps-and-other-programs)
- [Limits](#limits), and [how it's built](#how-its-built)

The whole model as text, and models of other tools, are on [a page of their own](by-hand.md).

## Where things are

A system, an app, a store, a component and a piece of code can say **where it is**: a repository, a folder or a file in it, and a line if that helps.

![Where something is](screenshots/795-where-something-is.png)

- **Repositories** are listed on the page **Code**. Each has a name, and an address on the web and a main branch if you like. They're in the project
- **Which folder of your computer** a repository is in stays on your computer. It's in the settings of the app and never in the project, so everybody
  has their own
- **Add a folder…** tells by what's in the folder which repository it is. Only the files of Git are read for that, and Git isn't run
- At an object, **Say where it is** takes a path from the top of the repository on, such as `services/api` or `services/api/main.go:12`. Once a folder
  was looked through, it says which folders go on from there, and whether there's anything at that place
- **Links to code count as well.** If a link leads to GitHub, GitLab, Bitbucket, Gitea or Azure DevOps, and to one of the repositories, the object is
  there too. For links to a repository that isn't in the list there's a button that adds it
- A file belongs to **the most inner object** that has it: a file in `services/api/prices` to the component *Prices*, and not also to the app. If
  several have the same place, it's of all of them
- Taking a repository away takes the places in it away as well. All of it can be undone

A copy of an object doesn't take its places along, as it'd say that two things are the same code.

## The model against the code

The page **Code** holds the model against the folders that you chose.

![Before a folder is chosen](screenshots/790-before-a-folder-is-chosen.png)

![The code against the model](screenshots/791-the-code-against-the-model.png)

**Only names and places of files are looked at.** Nothing in them is read, run or sent. What `.gitignore` leaves out isn't there, nor what nobody writes
by hand, such as `node_modules` and `target`. The folders are looked through when you press the button, in the background, and it can be stopped.

| Part | Has |
|---|---|
| **Not found** | What the model has and the code doesn't. Either it says where it is and nothing is there, or it says nothing and no folder has its name |
| **Not in the model** | Folders that look like an app or a component, and that no object is at |
| **Links to nowhere** | [See below](#links-that-lead-nowhere) |
| **Found** | All else, with what it was found by |

Something is found **where it says**, or **by its name**, if there's a folder in what it's in that's called like it, or **by its parts**, if one of them
is found. Names are compared by their words, so *Order service*, `order-service`, `OrderService` and `orders` are the same. What was only found by its
name can keep the place with a button, so that it's still found if either is renamed.

If something is gone, say where it is now, or that it was removed or isn't there yet.

![Something that's gone](screenshots/792-something-that-is-gone.png)

### What isn't in the model

![What the model doesn't have](screenshots/793-what-the-model-does-not-have.png)

An app is told by files such as `package.json`, `go.mod`, `Cargo.toml`, `pom.xml` or `Dockerfile` in a folder, or by folders like `services` and `cmd`,
in which each folder is something by itself. Below an app whose components are in the model, other folders with code in them count as components. Tests,
examples, tools and folders that begin with a dot don't.

- Choose one or several, say what each is part of, and see below what would be added
- **Propose it** makes a proposal with these in it, which is looked at and merged like any other. **Add it right away** is for when that's too much
- **Leave out** keeps, with a reason, that something isn't in the model on purpose. Everybody who has the project sees it that way from then on

![Proposed from the code](screenshots/794-proposed-from-the-code.png)

### The number

    number = 100 × found ÷ counted, rounded down

- **Counted** are systems, apps, components and code that are there now, and stores that say where they are
- **Not counted** are people, groups, where things run, what's external or in something external, what's only planned or was removed, and what's in a
  repository without a folder here
- What's **only in the code** is shown next to it and changes nothing about the number. It's a guess what's worth to be in a model
- **Keep today's number** puts it into the project, one for each day and 400 at the most. Once there are two, there's a line of how it went. It's never
  kept by itself, as a project shouldn't change because somebody looked at it

### Links that lead nowhere

- Places and links to code are held against the folders here
- Links to files on this computer are looked at too
- **Pages on the web are only asked for if you press the button**, which says how many there are and at which hosts. Nothing is sent but the address, by
  up to four at a time, 300 at the most and for 12 seconds each. What only some may see looks as if it weren't there, or says that somebody has to sign in

![Links that lead nowhere](screenshots/796-links-that-lead-nowhere.png)

## Rules

[Findings](insights.md#findings) are what stands out in any model. **Rules** are what you want to be so in yours. They're in the project, so
everybody has the same ones, they're merged with proposals, and builds can check them.

![A rule and what it finds](screenshots/797-a-rule-and-what-it-finds.png)

- A rule has a **name**, which is best a sentence, **why** it's there, a **severity**, and what's checked. It can be off
- **What it finds now** is below while you write it, so you see what it comes to before it's there
- For a rule about files, look at the code first

![A new rule](screenshots/798-a-new-rule.png)
![A rule about the code](screenshots/802-a-rule-about-the-code.png)

- What breaks rules is on the page **Findings** under **Broken rules**, and on diagrams with **Mark what breaks a rule** in **Filters**
- **Leave it** makes an exception with a reason: for an object with all that's in it, a connection, or a file. Exceptions are listed at the rule and can
  be ended there. For files they can be a pattern, such as `legacy/**`
- What was looked at is said above, with how many files weren't read, and why

![What breaks the rules](screenshots/800-what-breaks-the-rules.png)

![Marked on a diagram](screenshots/801-marked-on-a-diagram.png)

### What a rule can check

| Kind | In files | Says |
|---|---|---|
| Names look like this | `names` | Names fit a regular expression (`like`), or don't (`not`) |
| What may use what | `uses` | These mustn't use those, or with `only` they mustn't use anything else. A connection between parts counts for what they're in |
| Used by only so many systems | `shared` | At most so many systems use each of these. The one that it's in is one of them |
| Something is said of each | `has` | They have an owner, a description, a caption, a technology, a tag, a link, a place in the code, or are on a diagram |
| Something is said of each connection | `lines-have` | The same for connections: a name, a kind, a technology, a description |
| Each has one of these tags | `tagged` | One of some tags, or one of a group of tags |
| What things are made with | `made-with` | Not with these technologies, or what's on these rings of the radar. With `only`, with nothing else |
| No rings of dependencies | `no-rings` | These don't need each other in a ring |
| Only so many levels | `levels` | What's in them isn't deeper than that |
| Only so many of something | `at-most` | Parts, others that it uses, or others that use it |
| Words in files | `text` | No line of these files has it (`never`), or each file does (`always`) |
| Names of files | `file-names` | They fit a regular expression, or don't |
| What files import | `imports` | These files don't import those, or modules by their names. With `only`, nothing else of the repository |

**Which ones** a rule is about goes by the type and kind, and under **Only some of them** by tags, domains, teams, technologies, groups, ours or
external, whether people or others use it, words in the name, or single objects with what's in them. All that's said has to fit, and of each list one.
Without anything it's about systems, apps, stores and components. What was removed is never looked at, and what's planned only if a rule says so.

- **Files** are named by patterns from the top of the repository on: `*` is anything but `/`, `**` any folders, `?` one letter, `{a,b}` one of these. A
  pattern without `/` fits in every folder, and one that begins with `/` only at the top. A `\` takes its meaning from the sign after it
- **Expressions** are those of [Rust's regex](https://docs.rs/regex/latest/regex/#syntax). They take the same time however a file looks, so none can make
  the app hang. There's nothing that looks ahead or back, no classes
  by general category such as `\p{Lu}`, and one that becomes larger than 2 MB, such as `\w{1,50}`, is refused: `[a-z0-9_]{1,50}` isn't
- **Imports** are read line by line, in JavaScript and TypeScript, Python, Java, Kotlin, Scala, C#, Go, Rust, PHP, Ruby, C and C++, Swift and Dart.
  What's put together while a program runs isn't seen
- **May only use** is about others: what's inside of something may use each other
- A rule about something that's gone says that it can't be told, and `check` doesn't pass then. One of a newer version of the app is kept, and says so too

### Collections

![Collections](screenshots/799-collections-of-rules.png)

| Collection | Is about |
|---|---|
| The basics | Owners, descriptions, technologies, names of connections, and no names that are only for now |
| Systems that stay apart | No rings, a database for each system, nothing external and no people in databases, systems of a size that somebody can know |
| What we build with | What's decided on the radar, and that apps say where their code is |
| Nothing in the code that has no place there | Keys, passwords, checks of certificates that were turned off, leftovers of merges and breakpoints. It's not a program that looks for holes |
| Layers in the code | What a business is about knows nothing of the web and the database, and pages don't get at the database |

They're taken over as a whole or one by one, and are yours from then on. Taken over again, only those come that aren't there.

## At the command line

`excalipanel-cli` answers the same questions for people, builds and AI agents. It works with a project, with [YAML by hand](by-hand.md) and with files
of other tools, and **doesn't use the network unless a server is given**.

```console
$ excalipanel-cli needs "Order service"
Store / Order service needs
   1 Payment provider
   1 Store / Catalogue service  Storefront
   …
To be told if it changes: Storefront

$ excalipanel-cli why orders/src/prices/list.ts:2
$ excalipanel-cli check --changed orders/src/prices/list.ts
```

| Command | Does |
|---|---|
| `search <words>` | What's in the model by these words |
| `show <name>` | All about one thing. `System/App` if several have the name, or an id |
| `needs <name>` | What it needs and what needs it, by steps, with owners |
| `belongs <file>…` | Which objects files are of, and who owns these. `-` reads them from what comes in |
| `why <file>[:<line>]` | Its objects, decisions, owners, rules, and in which versions of the model they changed |
| `page <name or file>` | One page of Markdown for an agent that's to change something: what it is, what's beside it, what was decided, which rules to keep and which are broken already |
| `check` | The rules, the code against the model, places that lead nowhere, and what's needed and [on hold](insights.md#the-radar-of-technologies) |
| `codeowners` | A block for `CODEOWNERS` from owners and places. `--write` puts it in, `--check` says whether it's right. All around it stays as it is, also what's below a block whose last line is gone. It writes through no link unless `--file` says where |
| `diff <file>`, `apply <file>` | What a model in files would change, and doing it |
| `brief`, `session`, `remember`, `recall` | For [agents that write code](memory-and-sessions.md#at-the-command-line): what to know for a task, what they work on, and what they noted |
| `guard <file>` | [What holds for a file](memory-and-sessions.md#before-a-file-is-changed) before it's changed, also as a hook of Claude Code |
| `export` | The model as YAML by hand, JSON, Structurizr DSL, Markdown, `llms.txt` or a project |

`excalipanel-cli help <command>` has all options.

- **The model** is `--model <file>`, or else what's around: `excalipanel.yaml`, a single `.excalipanel` file or `workspace.dsl`, in the folder, at the
  top of the repository, or in `architecture` or `docs` there
- **The code** is the repository around, or `--folder`. Which repository of the model that is, is told by its address, by there being only one, or by
  `--repository`
- **Teams in `CODEOWNERS`** are called `@organization/team` with `--organization`. If the description of a team has something with an `@` in it, that's
  what it's called
- With `--json` everything is for programs. Colours are only used at a terminal, and not with `NO_COLOR`

| Ends with | When |
|---|---|
| 0 | All is well |
| 1 | It was called wrongly |
| 2 | A file is wrong or missing. It says which one, and the line |
| 3 | The server refuses |
| 4 | The server can't be reached |
| 5 | Something was found: a rule is broken, a number is too low, `CODEOWNERS` isn't right, or with `diff --exit-code` there's something to change |
| 6 | `guard` says that a file isn't to be changed like that |

### With a server

`--server` takes the landscape from a server. The address, the id and the key only come from the environment, and a key among the arguments is refused, as
others could see it there. It's in nothing that's written.

```sh
export EXCALIPANEL_ADDRESS=https://diagrams.example.com EXCALIPANEL_LANDSCAPE=<id>
read -rs EXCALIPANEL_KEY && export EXCALIPANEL_KEY
excalipanel-cli check --server
```

A [key](api.md#keys) that reads is enough for all but `apply`, which needs one that may import. `--draft <id>` looks at a proposal, or changes it.

[`excalipanel-sync`](api-jobs.md#from-a-build) stays what it is: a small program that only imports.

### In a build

[Examples for GitHub and GitLab](../../service/examples/ci/README.md) are to be copied.

- `check` fails for what's severe. `--fail-on medium`, `low` or `never` changes that, and `--least 80` wants so many of a hundred in the code. It
  fails too if nobody could look, such as where it isn't said which repository it is
- `--changed` with files reads only these for the rules about code, so that a pull request isn't about all the rest. Rules about the model are still about
  all of it: `git diff --name-only main... | excalipanel-cli check --changed -`
- `--as github` marks lines in a pull request, `--as gitlab` is for the code quality of a merge request, and `--as sarif` for code scanning and editors.
  What was found has the same fingerprint each time, by names and not by ids, so that others know what's new
- What's left as it is isn't told, unless with `--all`

### Get it

It's in the image of the [server](operating.md) next to `excalipanel-sync`. Else build it: `cargo build --release -p excalipanel-cli`. It's one file
without anything beside it.

## For AI apps and other programs

[AI apps](agents.md) have `check_rules`, `find_by_code`, `get_brief` and `compare_with_code`. They only read. The last one is only in the app, as a server
has no folders. It never says where on your computer something is.

On a server, rules, what breaks those about the model, and repositories are part of the [API](api-model.md#rules-and-repositories).

## Limits

| | |
|---|---|
| Files of a repository | 200,000, and a million entries in 64 folders deep. More isn't looked at, and that's said |
| A file that's read for rules | 1 MB, and only text. 50,000 lines of it for imports |
| Never read | Links to elsewhere, files outside of the folder, and files that are for secrets by their names, such as `.env`. How many that were is said |
| Rules | 500, with 1,000 things told of in all, and 100 for each file |
| Places of an object | 50 |
| Folders that aren't in the model | 500 are told of |

- Whether a file does what the model says isn't known. Two folders with the same name can be taken for each other, which is why a place is better
- A page in a browser gets at no folders. Rules about the model, places and what others kept are there all the same
- The number and what's found are of this moment on this computer. If somebody has another branch, it's another number
- Rules about files aren't checked by a server, as it has no files

## How it's built

- `src/architecture/code/` has places, patterns, `.gitignore`, imports and what's held against each other, `rules/` the rules with the forms for others,
  and `brief.rs` what's told of a file or an object. None of these reads files or has an interface
- `src/folder.rs` is the only one that reads folders. `cli/` is a crate of its own that needs nothing of the server, so it's small and builds for Windows
- In the project it's `places` of an object, and `code` and `rules` of the landscape. All of it can be left out, and then the file is what it was before,
  letter by letter. An older app keeps what it doesn't know, also in a shared landscape, so there's no other `schema`
- What a rule says of something is by its id, and an exception too. Merging a proposal takes rules and repositories one by one

How long it takes with 50,000 files and a model with 5,000 objects, in the middle of three times, on a computer with 4 cores and with a program that isn't
optimized:

| | |
|---|---|
| Looking through the folder | 125 ms |
| The model against it | 220 ms |
| Whose each of the files is | 100 ms |
| Rules about the model, all collections | 110 ms |
| Rules about the code, all collections, with every file read | 3.5 s |

The model is held against it once for each change, and only while the page is open. Files are only read when somebody asks to look.
