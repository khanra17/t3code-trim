# Stage 1: Antigravity

The goal is the same as for Claude Code: Antigravity with only the tools and prompt text this workflow uses, in the desktop app and the `agy` CLI. The rule is to remove, not rewrite. Whatever stays keeps Google's original wording.

Checked with the desktop app 2.38.0 and `agy` 1.5.25 on Windows. Both read `~/.gemini/config`.

## Why a custom agent

Antigravity has no setting that removes a tool together with the prompt text about it, the way Claude Code's deny list does.

- Permission deny rules only block a call. The tool's definition is still sent to the model.
- The app's internal config has switches for removing prompt sections (`remove_prompt_sections`, `include_sections`, `TemplateOverride { remove: true }`), but no file you can edit reaches them.
- `agent.md` has no key for removing sections, and unknown keys are silently ignored. See [Tried and doesn't work](#tried-and-doesnt-work).

What the desktop app, the CLI and ACP all honor is a custom agent: `~/.gemini/config/agents/<name>/agent.md`, with a `tools:` allowlist.

## The agent

`~/.gemini/config/agents/antigravity/agent.md`:

```markdown
---
name: antigravity
description: Antigravity agent.
tools:
    - read_file
    - edit_file
    - write_file
    - run_command
    - manage_task
    - search_web
    - invoke_subagent
    - manage_subagents
    - send_message
mainAgent: true
inheritMcp: true
---

# Identity

You are Antigravity, a powerful agentic AI assistant.
You are working with a USER to solve their task.
The USER will send you requests, which you must always prioritize addressing. User requests are enclosed within <USER_REQUEST> tags.
```

- **`tools:`** is the allowlist. Antigravity adds `manage_task` even when it's missing.
- **`mainAgent: true`** shows the agent in the desktop app's agent dropdown.
- **`inheritMcp: true`** gives the agent the MCP servers in `mcp_config.json`.
- **No `excludeDefaultComponents`.** With `excludeDefaultComponents: true`, the agent loses every stock section, including the list of skills, so the model can never pick a skill by itself. Without it, the agent keeps the stock sections in their original wording, and they update with the app.
- **The body** replaces the stock `identity` section, so it is that section copied word for word. It has no other rules, because the earlier ones repeated stock sections: code reading (`guidelines`), keeping unrelated comments (`guidelines`), not claiming unchecked results (`guidelines`), short replies and file links (`communication_style`), not polling (`messaging`), and running a copy of itself (`subagents`).
- **The name.** `antigravity` describes the agent without calling it a coding agent; it's used for other work too. `main` was dropped because the desktop already labels the built-in agent as the main agent. Names of built-in agents (`self`, `research`, `browser`, `image-generator`) are rejected.

## Using it

- **Desktop:** pick `antigravity` in a new conversation's agent dropdown.
- **CLI:** run `agy --agent antigravity`. No setting makes it the default: `--settings '{"agent":"antigravity"}'` fails with `unknown setting "agent"`.

If the name is wrong or `agent.md` doesn't parse, Antigravity silently runs the built-in agent. If something feels off, ask the agent to list its tools.

## Result

Desktop 2.38.0, no project open, prompt `Reply with just the word: ok`. Token counts are Gemini's own `usageMetadata`:

| Agent | Prompt tokens |
| --- | --- |
| Built-in | 14,859 |
| These tools, stock sections, earlier body with rules | 6,412 |
| These tools, `excludeDefaultComponents: true` | 3,384 |

The final body is shorter than the one in the 6,412 run. It hasn't been measured again.

## Tools

The built-in agent on the desktop has 21 tools. Sizes are estimated at 4 bytes per token.

`tools:` is an allowlist, so a tool added in an update never reaches this agent by itself. That's safe, but a useful new tool can go unnoticed. See [After an update](#after-an-update).

### Kept

| Tool | ~Tokens | Why it's kept |
| --- | --- | --- |
| `read_file`, `edit_file`, `write_file`, `run_command` | 1,853 | Core file and shell work. |
| `search_web` | 83 | Research. |
| `manage_task` | 199 | Manages background commands. Added even when not listed. |
| `invoke_subagent`, `manage_subagents`, `send_message` | 648 | Subagents: the agent can run copies of itself and message them. `invoke_subagent` also keeps the `subagents` section. |

### Present only with an MCP server

| Tool | ~Tokens | Why it's allowed |
| --- | --- | --- |
| `call_mcp_tool`, `list_resources`, `read_resource` | 255 | They come with `inheritMcp: true` while at least one MCP server is enabled. None is enabled now, so they're absent. `inheritMcp` stays on so a server you enable later works without editing the agent, and because stage 2 delivers T3's tools through `call_mcp_tool`. |

### Removed

| Tool | ~Tokens | What it does | Why it's removed |
| --- | --- | --- | --- |
| `swarm` | 1,244 | Runs a team of agents on a shared message board, for `/swarm` | Not used. |
| `update_steps` | 599 | Draws a live checklist in the desktop app | Display only, and each update costs a tool call. |
| `search_marketplace` | 517 | Searches the plugin marketplace | Plugin suggestions aren't wanted. |
| `schedule` | 499 | Timers and cron jobs that wake the agent, for `/schedule` and automations | Not used. |
| `run_workflow` | 425 | Runs a Python script that fans work out to many agents | Its description says to read the built-in `run-workflow` skill first, and custom agents never get built-in skills. `invoke_subagent` covers fan-out. |
| `define_subagent` | 225 | Creates a subagent type mid-conversation | Agents are defined as files, where you can read them. |
| `update_focus` | 223 | Sets the one-line status shown while tool calls are collapsed | Display only. |
| `ask_question` | 218 | Multiple-choice questions in the UI | Questions in plain text are enough. |
| `list_plugin_accounts` | 210 | Shows which plugin accounts are signed in | Plugins aren't used. |

Losing `update_steps` and `update_focus` means the desktop shows no checklist or status line for this agent.

### Not added

| Tool | Why |
| --- | --- |
| `generate_image` | A custom agent may list it (about 166 tokens), and it does most of the built-in `image-generator` subagent's job. Image generation isn't used. |
| The built-in browser tools | Not offered to custom agents. The `playwriter` skill covers browsing. |

Tool names from older versions are dropped silently: `list_dir`, `find_by_name`, `grep_search` and `read_url_content` no longer exist in 1.5.25, and `view_file`, `write_to_file` and `replace_file_content` are now `read_file`, `write_file` and `edit_file`.

## Prompt sections

Sizes are from the built-in agent's desktop prompt, at 4 characters per token.

| Section | ~Tokens | In this agent | Why |
| --- | --- | --- | --- |
| `identity` | 74 | Replaced by the body | The body is the same text. |
| `guidelines` | 1,097 | Kept | Code reading, comments, code quality and answer accuracy, in Google's wording. The code-quality part can't be removed on its own. |
| `communication_style` | 307 | Kept | Concise replies and file links. |
| `messaging` | 219 | Kept | Messages from subagents and background tasks arrive by themselves, so don't poll. |
| `user_information` | 209 | Kept | OS, workspace and paths. |
| `skills` | 1,620 | Only your skills | Custom agents never get Antigravity's built-in skills. |
| `subagents` | 2,108 | Only custom agents | Present because `invoke_subagent` is listed. The built-in agent's version is mostly a policy for its browser subagent. |
| `mcp_servers` | 117 | Follows enabled servers | None enabled now, so it's empty. |
| `artifacts` | 951 | Kept, unwanted | Artifacts aren't used, but this section appeared in every custom-agent run whatever the tools, and only `excludeDefaultComponents` removes it, which would also remove the skills list. Skills won. |
| `featured_plugins` | 1,233 | Gone | Marketplace suggestions, desktop only. Custom agents don't get it; checked on the desktop. |
| `slash_commands` | 382 | Gone | Commands the model may suggest. You can still type them. |
| `conversation_transcript` | 124 | Gone | Where the conversation's transcript file is. |
| `cli_overrides` | | Gone | CLI only. |

## Skills

`~/.gemini/config/skills` links to `~/.agents/skills`, which Claude Code shares.

| Skill | You type `/name` | The model picks it by itself |
| --- | --- | --- |
| Global, in `~/.agents/skills` | Yes | Yes, unless it has `disable-model-invocation: true` |
| Project, in `<project>/.agents/skills` | Yes, with a project open | Same as global |
| Antigravity's built-in skills | Not tested | Never, for a custom agent |
| Any skill, with `excludeDefaultComponents: true` | Yes | Never: there's no skills list |

- `notion-personal-vault`, `playwriter` and `youtube-library` have `disable-model-invocation: true`, so they run only when typed. `unslop` and project skills without the flag are listed for the model.
- A skill with `disable-slash-command: true` can't be typed as a command.
- Project skills are found by walking up from the working folder to the repository root.
- The app extracts its built-in skills again on every start, so deleting their folder does nothing. They don't reach this agent anyway.

## Subagents

A custom agent can invoke only custom agents. `self`, `research`, `browser` and `image-generator` fail with `subagent "<name>" not found or not allowed to be invoked`. They're switched on by the built-in agent's own config, and no frontmatter key reaches it: an `agents:` list doesn't help.

Invoking `antigravity` runs a copy of this agent: the same body and tools, plus the `user_information`, `subagent_reminder` and `messaging` sections. For research, invoke a copy with a research prompt. For anything that needs a built-in subagent, switch to the built-in agent for that conversation.

## MCP servers

In `~/.gemini/config/mcp_config.json`:

- **`playwriter` is deleted, and the `playwriter` skill is kept.** Both are the same npm package driving the same Chrome. The MCP server costs about 370 tokens in every request (its three tools and its `mcp_servers` entry), and the model reads its 14,000-token manual once per conversation before first use. The skill runs `npx playwriter` through `run_command`, costs nothing until you type `/playwriter`, and works in other harnesses.
- **`notion` and `ticktick` are `disabled: true`**, with some of their tools in `disabledTools` too. The built-in agent's desktop prompt still listed them by name, without tools. The desktop also connected to both at startup; that wasn't looked into.

## Where each setting applies

| Setting | Desktop | CLI | T3 Code (ACP) |
| --- | --- | --- | --- |
| Agent in `~/.gemini/config/agents` | Dropdown | `--agent` | Only through the stage-2 wrapper |
| `mcp_config.json`: `disabled`, `disabledTools` | Yes | Yes | Yes; T3 copies the file into its profile |
| `config.json` (plugins, user settings) | Yes | Yes | No; T3's profile has its own |
| `antigravity-cli/settings.json` | No | Yes | No; T3 rewrites its ACP settings on every launch |

## Tried and doesn't work

So nobody tries these again:

| Attempt | Result |
| --- | --- |
| Keys `disabledTools`, `includeSections`, `systemPromptConfig.includeSections`, `removePromptSections` in `agent.md` | Ignored without an error. |
| A `# artifacts` heading in the body | Adds a second `artifacts` section next to the stock one. |
| `skills:`, `agents:` or `inheritCustomizations: true` in `agent.md` | Don't bring back built-in skills or subagents. |
| `plugins.swarm.enabled: false` in `config.json` | No effect on the `swarm` tool, which is built in. |
| `--include-default-customizations=false` | No change. |
| `--settings '{"agent": ...}'` for a default agent | `unknown setting "agent"`. |
| Deleting the built-in skills folder | Extracted again on the next start. |
| Naming a custom agent after a built-in one | Rejected. |

## After an update

1. Start a conversation with the built-in agent and ask it to list its tools. Compare them with the tables above.
2. For each new tool, decide, add it to `tools:` if it's wanted, and record it here under Kept or Removed.
3. Start a conversation with `antigravity` and ask for its tool list, to check that the agent still loads and that no listed tool was renamed or dropped.
