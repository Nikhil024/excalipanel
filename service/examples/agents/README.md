# For agents that write code

With these an agent is told what it has to know before it changes something, others see what it works on, and a change that breaks a severe rule is
stopped. What it does is in [memory and sessions](../../../docs/architecture/memory-and-sessions.md).

| File | Goes to | Does |
|---|---|---|
| [`settings.json`](settings.json) | `.claude/settings.json` of the repository, or what's in it below `hooks` into the one that's there | Has Claude Code ask `excalipanel-cli guard` before each change of a file |
| [`skill/SKILL.md`](skill/SKILL.md) | `.claude/skills/architecture-work/SKILL.md` | Tells an agent when to begin and end a session, and what to note |

Both need [`excalipanel-cli`](../../../docs/architecture/code.md#get-it) where commands are found, and a model: `excalipanel.yaml` or an `.excalipanel` file
in the repository, or a landscape on a server.

## With a landscape on a server

Put `--server` behind `guard --hook`, and give it where that is. The key never goes into a file of the repository:

```sh
export EXCALIPANEL_ADDRESS=https://diagrams.example.com EXCALIPANEL_LANDSCAPE=<id>
read -rs EXCALIPANEL_KEY && export EXCALIPANEL_KEY
```

A key that reads is enough for `guard`, `brief` and `recall`. Sessions and memories need one that writes. What's in your files never goes there: the rules
come from the server, and the files are looked at where they are.

An assistant that speaks MCP needs none of this for sessions and memories: it has [tools for them](../../../docs/architecture/agents.md).

## Other agents

`guard <file>` ends with 6 if the change is to be stopped, and with 0 otherwise. `--text -` takes what's to be in the file. So any agent or hook that can run a
command and look at what it ends with can use it:

```sh
excalipanel-cli guard src/orders.ts --text - < new-version.ts || exit 1
```

## What was tried

| | |
|---|---|
| What the hook gets and what it answers | Tried with made-up input as [its documentation](https://code.claude.com/docs/en/hooks) has it, for `Edit`, `MultiEdit` and `Write`: `a_file_is_guarded_before_it_is_changed` in `cli/tests/commands.rs`. And by hand, as below |
| Claude Code itself with this `settings.json` and this skill | **Not tried** |
| Windows | **Not tried**. Paths with `\` are taken apart as the system has them |

```console
$ echo '{"session_id":"x","cwd":"'$PWD'","hook_event_name":"PreToolUse","tool_name":"Edit",
  "tool_input":{"file_path":"'$PWD'/api/src/prices/more.ts","old_string":"export","new_string":"import { a } from \"../../../web/src/index\";\nexport"}}' \
  | excalipanel-cli guard --hook; echo "it ends with $?"
```
