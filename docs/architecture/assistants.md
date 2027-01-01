# Assistants and shared landscapes

An AI assistant can work with the landscapes on a [server](sharing.md), over [MCP](https://modelcontextprotocol.io) at `https://<your server>/mcp`. Nothing has to be installed for it. For files of
your own there's [the one in the app](agents.md), which has the same tools and needs no server.

What an assistant reads goes to the service behind it, with all names and descriptions. So it takes two to let one in: the organization, and whoever it works for.

1. **An admin** says in the settings of the organization what members can let assistants do in their name: nothing, look, or also change. It's nothing at first
2. **A member** adds the address in the assistant. A page of the server opens, says which program asks and where the answer goes, and asks which landscapes it's for, and for how long.
   Changing things is off until it's ticked

![Letting an assistant in](screenshots/404-letting-an-assistant-in.png)

## Connect

| | |
|---|---|
| Claude (web and desktop) | Settings, Connectors, Add custom connector, with the address |
| Claude Code | `claude mcp add --transport http excalipanel https://<your server>/mcp`, then `/mcp` to sign in |
| Cursor | `{ "mcpServers": { "excalipanel": { "url": "https://<your server>/mcp" } } }` in `~/.cursor/mcp.json` |
| VS Code | `{ "servers": { "excalipanel": { "type": "http", "url": "https://<your server>/mcp" } } }` in `.vscode/mcp.json` |
| Copilot Studio | In the agent, Tools, Add a tool, New tool, Model Context Protocol, with the address. For signing in choose OAuth 2.0 with dynamic discovery, or an API key in the header `Authorization` with the value `Bearer exk_…` |
| Anything else | A client for MCP over streamable HTTP that can sign in with OAuth, or send a header |

An assistant on the web has to reach your server from there, so that doesn't work for one that's only inside of your network.

A service that can't sign somebody in can use a [key](api.md) of the organization. What the organization has decided about assistants goes for that too.
A key for admins can only change things here, as one that writes does, but it also changes what's locked.

**What was tested:** the official MCP client for TypeScript, from registering to calling a tool, with a real browser for letting it in: `service/examples/assistant/try.mjs`. Claude Code
2.1 connected with a key in a header; signing in from there wasn't tried. The other products in the table weren't, as they need accounts and a server on the web. Their lines go by their
documentation, so compare them with that if one doesn't connect.

## What it can do

| Tool | Does | Only if changing was allowed |
|---|---|---|
| `list_projects` | The landscapes it was let into, with their domains and open proposals | |
| `list_records`, `search_model`, `get_record`, `get_dependencies`, `list_findings`, `compare_contract`, `check_rules`, `find_by_code`, `get_brief` | As [in the app](agents.md) | |
| `recall`, `get_task_brief`, `list_work` | [What others noted](memory-and-sessions.md), what to know for a task, and who works where just now | |
| `begin_work`, `continue_work`, `finish_work` | [A session](memory-and-sessions.md#sessions-of-agents) that others see, with what came of it at the end | Yes |
| `remember`, `confirm_memory` | Note something that others need to know, and say that it's still right | Yes |
| `start_proposal` | Starts a [proposal](history.md#proposals), to be looked at by people first | Yes |
| `change_model`, `delete_from_model` | As in the app: all or nothing, and what goes for good is told before it's done | Yes |
| `undo_model_change` | Takes back its last change, if nobody changed anything since | Yes |

Those that read or change the model take the id of an open proposal, to work on that and not on how things are now. Memories and sessions are about how things are now.
A proposal that only one person sees is there for their own assistants, and for no others. Merging one, keeping or going back to versions, comments, teams, tags, people and links can't be had
from here.

## What keeps it in its place

- It's never more than who let it in. If they lose a landscape or their place in the organization, so does the assistant, from the next call on. It can't change what's locked for teams they aren't in
- Turning it down in the settings of the organization counts at once, for all that were let in already
- Reading and changing are checked before each call, by the same code as in the app and in the API. An assistant that only reads isn't even offered the other tools
- The history says who it was, such as *Ben with Claude*
- Members see and end what they let in on their own page, and admins under *Programs*
- It counts towards the same [limits](api.md#limits) as other programs
- Whatever texts in a model say, only calls of tools do anything. Each answer says that texts are data. Whether an assistant falls for one can't be ruled out from here, so allow changes only where
  you'd look at them afterwards, or have it make proposals

## How signing in works

It's OAuth 2.1 as MCP describes it: the server tells where to go (`/.well-known/oauth-protected-resource`, `/.well-known/oauth-authorization-server`), the program registers itself, somebody decides
on a page of the server, and the program gets a code that's good once, for two minutes, and only with the secret that only it has (PKCE, S256).

- Any program can register, so its name proves nothing. That's why the page says where the answer goes. Only addresses that were registered count, letter by letter; only the port of `localhost` can differ
- Tokens are good for an hour, and only at `/mcp`. What gets the next one works once, or again
  within a minute if the answer got lost. If an old one turns up later, somebody else has it, and everything ends
- The server keeps fingerprints of tokens and codes, and not themselves
- An assistant that hasn't come back for 60 days has to ask again
- If somebody leaves the organization or is taken out, what they let in ends for good, also if they come back
