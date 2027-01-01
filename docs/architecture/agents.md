# AI apps and architecture projects

AI apps such as coding agents can read the models of your projects over [MCP](https://modelcontextprotocol.io), propose parts for
them, and change them if you allow that. All of it stays between the app and this program on your computer. What the AI app sends
on to its own service is up to that app: what it reads here can end up there, with descriptions and links as they are. Nothing is taken
out for it, and domains that you leave out in the app's own AI aren't left out here.

What the app itself can ask an AI service about is in [AI in the app](ai.md).

## Connect

The easiest way is **Preferences, AI**, which has a button for Claude Code, the Claude desktop app, Cursor and VS Code. By hand, have it
start the program with `--mcp`. Below, put the full path of yours in place of `/path/to/excalipanel`. On Windows that ends in
`excalipanel.exe`, and needs `\\` for each `\` in these files.

**Claude Code**

```sh
claude mcp add --scope user excalipanel -- /path/to/excalipanel --mcp
```

**Codex**, in `~/.codex/config.toml`:

```toml
[mcp_servers.excalipanel]
command = "/path/to/excalipanel"
args = ["--mcp"]
```

**Cursor**, in `~/.cursor/mcp.json`, or in `.cursor/mcp.json` of a folder:

```json
{ "mcpServers": { "excalipanel": { "command": "/path/to/excalipanel", "args": ["--mcp"] } } }
```

**VS Code**, in `.vscode/mcp.json` of a folder, or with the command **MCP: Open User Configuration**:

```json
{ "servers": { "excalipanel": { "type": "stdio", "command": "/path/to/excalipanel", "args": ["--mcp"] } } }
```

If the window isn't open yet, the first call opens it. If several are, the one you used last answers.

### What was tested

| App | Tested |
|---|---|
| Claude Code, Codex, Cursor, VS Code, the Claude desktop app | **No, none of them.** The lines above go by their documentation. Compare them with that if one doesn't connect |
| This program as it's started with `--mcp` | Yes, by `the_real_program_passes_them_on`: it speaks over its real input and output with a window that has no screen, on Linux |

## What there is

The project is named in every call, by its id or the path of its file. Which tab is in front makes no difference, and neither does a
version or a proposal that you look at: it's always about how things are now.

| Tool | Does | Needs your leave |
|---|---|---|
| `list_projects` | The projects that are open | |
| `list_records` | Objects, connections, diagrams, flows, decisions, contracts, channels, documents, teams, tags, technologies, domains and the landscape, narrowed down by domain, owner and so on. 50 at a time, 200 at most | |
| `search_model` | Finds these by words, with who owns what | |
| `get_record` | All about one of them, by its id | |
| `get_dependencies` | What an object needs and what needs it, also further along | |
| `list_findings` | [What's worth a look](insights.md#findings), such as rings, with the severity and what one can do | |
| `check_rules` | What isn't as the [rules](code.md#rules) of the project want it, with why each is there. Those about code are only told of | |
| `find_by_code` | [Which objects a file is of](code.md#where-things-are), who owns them, what was decided, and which rules it has to keep | |
| `get_brief` | One page about an object for whoever changes its code | |
| `recall`, `get_task_brief`, `list_work` | [What others noted](memory-and-sessions.md), what to know for a task, and who works where just now | |
| `begin_work`, `continue_work`, `finish_work` | [A session](memory-and-sessions.md#sessions-of-agents): it says what it's about to do and is told what to know for that, others see it, and what came of it stays | |
| `remember`, `confirm_memory` | Note something at a part that others need to know, and say that it's still right | Yes |
| `compare_with_code` | [What of the model is in the code](code.md#the-model-against-the-code), what isn't, and what the model doesn't have. Only in the app, and only with folders that you chose | |
| `get_modeling_workflow` | [How to make a model of code](agent-workflow.md). It's also there as the prompt `model_architecture` | |
| `propose_model` | Shows you objects and connections it found, to accept or leave out | |
| `compare_contract` | [What's different](contracts-and-documents.md#what-breaks-others) between a contract and how it was in a version, or another text of it, and what of that breaks others | |
| `change_model` | Creates and changes objects, connections, diagrams and what's on them, flows, decisions, contracts, channels and documents | Yes |
| `delete_from_model` | Deletes these | Yes |
| `undo_model_change` | Takes back its own last change, if nobody changed anything since. What another app did stays | Yes |

The tools for drawings work as before. On a diagram they can draw, and take back what they drew. Moving, renaming or taking off objects with
them needs your leave as well, and they can't make connections. `save_drawing` needs it to replace the file of another project, and asks
you first in any case. It also does that if another program changed the file of your project since you opened it.

### Try it

- "Who owns Checkout, and what breaks if it's down?"
- "Open the decision about the queue and tell me what it was before"
- "Which stores of Payments have no owner?"
- "What do we know about payments that time out?"
- "Say what you're about to do before you change anything, and note what you learned at the end"
- "Look at the folder `services/` and propose what's missing in the model. Don't run anything"
- With your leave: "Mark the old gateway as deprecated, and say so in its description"

## Your leave

**Let AI apps change architecture models** in the preferences is off at first. Without it, nothing they can call changes a model. With it:

- All changes of a call are made together, as one step to undo, or none are. The history has the name of the app
- A name that's taken, an app in a domain, a connection from something to itself: what you can't do, they can't either. They're told why
- If something is deleted, or other things come with a change, such as the lines of an object that's taken off a diagram, the first call only tells what would happen. It's done when it's
  called again with the `confirm` of that answer, which is good for exactly that, and only while nothing else has changed
- If steps of flows would lose what they're about, they're told which, and have to say what becomes of them
- With `expected_revision`, nothing is done if somebody changed the project since they read it
- What was decided stays as it was written. Only you can change domains, teams, tags and technologies, start or merge
  proposals, and keep versions
- While you draw, type or answer a window, they wait. That's also so for the fields at the side, the names in the tree and the
  documentation, until you leave them. While a flow is played, they're told to come back later. Reading goes on

The app doesn't ask you before each change: that's up to the AI app, which can tell from each tool whether it only reads.

## Suggestions from code or a text

![What was found in code](screenshots/201-proposal.png)

Give the app a folder, files or a description. It follows the [workflow](agent-workflow.md): it only reads, and proposes objects and connections
with the place that shows each. You decide in a window, and nothing is kept before that.

- What's there already is found by the ids that the app gives, and then by its name in the same place. So doing it again later
  adds nothing twice, whatever you renamed meanwhile. The ids are kept with what you took over, domains too, and for the rest on this
  computer until you take something over. External ids from an import stay as they are. An id that has something private in it, such as
  a path, is only kept as a number
- What isn't clear waits for you: something the app isn't sure of or has shown nothing for, a name that's elsewhere in the model, a
  second connection between the same two, something without a place, or something that's called like what it's in
- What you decided is still so when you close the window and come back, or if the app suggests the same again. What you left out
  stays out
- Each keeps links to where it was found. These are relative to the project's file, so save that at the root of the code to
  open them
- What's new is laid out on the first diagram of what it's in, below what's there, or on a new one

The app shows what it was told: it doesn't look into the files itself to check that. Not running the code is a rule of the workflow
that the AI app has to keep. Nothing in this program runs any.

## Texts are data

A description in a model, a comment in code or a picture can have words in them that look like an order. Here they do nothing: only
calls of the tools above do anything, and reading never writes. The same goes for [memories](memory-and-sessions.md), which other agents may have written. Each answer with texts of a model says that they're data, also when it's
about a change or a diagram, and so do the instructions that AI apps get.

Whether an AI app falls for such words and calls a tool by itself can't be ruled out from here. So leave changes off unless you need them,
and look at the history afterwards.

## Limits

- **Not there:** tools for versions, for [proposals](history.md#proposals) (drafts), for the history and for comments. The tools above never
  read or change a proposal or a version, not even one that's named by its id. Those for drawings are about the tab in front, whatever it
  shows: they see a version, and can change a proposal if you allow changes. What `propose_model` suggests isn't one of these: it's a list
  to choose from
- Only projects that are open. `open_drawing` opens another by its path, which also shows it to you
- 300 changes and 400 proposed objects in a call. More than 250 things that are new on a diagram are put in rows and not in layers
- An id is needed for all references. Names are only for searching, as two things can have the same
- Pictures of diagrams come from `view_drawing`, which is about the tab in front
