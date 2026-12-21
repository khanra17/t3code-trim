# Stage 1: Antigravity

The goal is the same as for Claude Code: Antigravity with only the tools and prompt text this workflow uses, in the desktop app and the `agy` CLI. The rule is to remove, not rewrite. Whatever stays keeps Google's original wording.

Checked with the desktop app 2.38.0 and `agy` 1.5.25 on Windows, and again with `agy` 1.6.1 on 2026-12-21: the agent gets the same tools and sections, and there is still no setting that removes one. Both apps read `~/.gemini/config`.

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
    - generate_image
    - invoke_subagent
    - manage_subagents
    - send_message
mainAgent: true
inheritMcp: true
---

# identity

You are Antigravity, a powerful agentic AI assistant.
You are working with a USER to solve their task.
The USER will send you requests, which you must always prioritize addressing. User requests are enclosed within <USER_REQUEST> tags.
```

- **`tools:`** is the allowlist. Antigravity adds `manage_task` even when it's missing.
- **`mainAgent: true`** shows the agent in the desktop app's agent dropdown.
- **`inheritMcp: true`** gives the agent the MCP servers in `mcp_config.json`.
- **No `excludeDefaultComponents`.** With `excludeDefaultComponents: true`, the agent loses every stock section, including the list of skills, so the model can never pick a skill by itself. Without it, the agent keeps the stock sections in their original wording, and they update with the app.
- **The body** replaces the stock `identity` section, so it is that section copied word for word. Its heading is `# identity`, lowercase like the stock section's name, and the prompt shows it as `<identity>`. It has no other rules, because the earlier ones repeated stock sections: code reading (`guidelines`), keeping unrelated comments (`guidelines`), not claiming unchecked results (`guidelines`), short replies and file links (`communication_style`), not polling (`messaging`), and running a copy of itself (`subagents`).
- **The name.** `antigravity` describes the agent without calling it a coding agent; it's used for other work too. `main` was dropped because the desktop already labels the built-in agent as the main agent. Names of built-in agents (`self`, `research`, `browser`, `image-generator`) are rejected.

## Using it

- **Desktop:** pick `antigravity` in a new conversation's agent dropdown.
- **CLI:** run `agy --agent antigravity`. No setting makes it the default: `--settings '{"agent":"antigravity"}'` fails with `unknown setting "agent"`.

If the name is wrong or `agent.md` doesn't parse, Antigravity silently runs the built-in agent. If something feels off, ask the agent to list its tools.

## Result

Prompt `Reply with just the word: ok`. Token counts are Gemini's own `usageMetadata`.

| Run | Built-in agent | `antigravity` |
| --- | --- | --- |
| CLI 1.5.25 over ACP, Gemini 4 Hydrogen High, a small git repository, measured as in [Inspecting](inspecting.md) | 10,274 | 5,760 |
| Desktop 2.38.0, no project open, with an earlier body that had its own rules | 14,859 | 6,412 |

On the desktop, the same tools with `excludeDefaultComponents: true` came to 3,384.

## Built-in and stage 1, item by item

Every name below is copied from the CLI captures. The desktop adds the items marked desktop only. Sizes are estimated at 4 characters per token.

### Tools

| Status | Tools |
| --- | --- |
| Removed | `swarm` (1,244), `update_steps` (574), `schedule` (499), `run_workflow` (425), `define_subagent` (225), `ask_question` (218) |
| Removed, desktop only | `search_marketplace` (517), `update_focus` (223), `list_plugin_accounts` (210) |
| Kept | `edit_file`, `run_command`, `write_file`, `invoke_subagent`, `manage_task`, `read_file`, `manage_subagents`, `send_message`, `search_web` |
| Kept, only while an MCP server is enabled | `call_mcp_tool`, `list_resources`, `read_resource` |

### Prompt sections

| Section | Topics | Desktop | CLI | Stage 1 |
| --- | --- | --- | --- | --- |
| `identity` | Antigravity, working with the user, `<USER_REQUEST>` tags | 74 | 74 | Replaced by the body, the same text |
| `guidelines` | Keep unrelated comments; never bypass access controls or CAPTCHAs; `efficient_code_reading`; `code_quality`; `final_answer_accuracy` | 1,097 | 1,098 | Kept |
| `communication_style` | Concise replies; ask when unsure; clickable file links | 307 | 115 | Kept |
| `messaging` | Messages and background results arrive by themselves; don't poll | 219 | 219 | Kept |
| `user_information` | OS, workspace folders, paths | 209 | 206 | Kept |
| `artifacts` | When to use artifacts; alerts, Mermaid, file links, carousels; where scratch files go | 951 | 883 | Kept, unwanted |
| `mcp_servers` | Enabled MCP servers and their tools | 117 | 90 | Kept |
| `subagents` | Invoking and messaging subagents; the available types | 2,108 | 457 | Kept, shorter (251): only custom agents |
| `skills` | The available skills | 1,620 | 842 | Kept, shorter (162): only your skills |
| `conversation_transcript` | Where the transcript files are; finding subagents in them; conversation links | 124 | 124 | Gone |
| `slash_commands` | When to suggest `/goal`, `/compact`, `/schedule`, `/browser`, `/plan`, `/grill-me`, `/teamwork`, `/learn`, `/boost` | 382 | 382 | Gone |
| `cli_overrides` | No `sidecar://` links; no references to the desktop UI | | 122 | Gone |
| `work_efficiently` | New in the built-in agent by 1.6.1 | | 141 | Gone |
| `featured_plugins` | Plugin marketplace suggestions | 1,233 | | Gone |

### Lists inside the sections

| List | Built-in agent (CLI) | `antigravity` |
| --- | --- | --- |
| Skills | `agy-customizations`, `antigravity-guide`, `conversations`, `run-workflow`, `swarm_monitor`, `swarm_pane`, `unslop` | `unslop` |
| Subagents | `self`, `research`, `image-generator`, `antigravity`; the desktop adds `browser` | `antigravity` |

## Why each tool is kept or removed

The built-in agent on the desktop has 21 tools: the 9 kept, the 3 MCP tools and the 9 removed below. The CLI has 15, without the MCP tools and the three desktop-only ones.

`tools:` is an allowlist, so a tool added in an update never reaches this agent by itself. That's safe, but a useful new tool can go unnoticed. See [After an update](#after-an-update).

### Kept

| Tool | ~Tokens | Why it's kept |
| --- | --- | --- |
| `read_file`, `edit_file`, `write_file`, `run_command` | 1,853 | Core file and shell work. |
| `search_web` | 83 | Research. |
| `generate_image` | 166 | Makes images. The built-in agent leaves this to its `image-generator` subagent, which custom agents can't use. |
| `manage_task` | 199 | Manages background commands. Added even when not listed. |
| `invoke_subagent`, `manage_subagents`, `send_message` | 648 | Subagents: the agent can run copies of itself and message them. `invoke_subagent` also keeps the `subagents` section. |

### Present only with an MCP server

| Tool | ~Tokens | Why it's allowed |
| --- | --- | --- |
| `call_mcp_tool`, `list_resources`, `read_resource` | 255 | They come with `inheritMcp: true` while at least one MCP server is enabled, and are absent otherwise, as in the captures above. `inheritMcp` stays on so a server you enable works without editing the agent, and because stage 2 delivers T3's tools through `call_mcp_tool`. |

A custom agent gets MCP tools lazily: `<mcp_servers>` lists each server's tools under `Lazy:`, and the agent reads a tool's schema from `<appDataDir>\mcp\<server>\<tool>.json` and calls it with `call_mcp_tool`. The built-in agent gets servers passed over ACP eagerly, as declared tools named `mcp_<server>_<tool>`. The switch is agy's internal `McpToolConfig.enable_lazy_load`; no file setting reaches it.

### Removed

| Tool | ~Tokens | What it does | Why it's removed |
| --- | --- | --- | --- |
| `swarm` | 1,244 | Runs a team of agents on a shared message board, for `/swarm` | Not used. |
| `update_steps` | 574 | Draws a live checklist in the desktop app | Display only, and each update costs a tool call. |
| `search_marketplace` | 517 | Searches the plugin marketplace (desktop) | Plugin suggestions aren't wanted. |
| `schedule` | 499 | Timers and cron jobs that wake the agent, for `/schedule` and automations | Not used. |
| `run_workflow` | 425 | Runs a Python script that fans work out to many agents | Its description says to read the built-in `run-workflow` skill first, and custom agents never get built-in skills. `invoke_subagent` covers fan-out. |
| `define_subagent` | 225 | Creates a subagent type mid-conversation | Agents are defined as files, where you can read them. |
| `update_focus` | 223 | Sets the one-line status shown while tool calls are collapsed (desktop) | Display only. |
| `ask_question` | 218 | Multiple-choice questions in the UI | Questions in plain text are enough. |
| `list_plugin_accounts` | 210 | Shows which plugin accounts are signed in (desktop) | Plugins aren't used. |

Losing `update_steps` and `update_focus` means the desktop shows no checklist or status line for this agent.

### Not added

| Tool | Why |
| --- | --- |
| The built-in browser tools | Not offered to custom agents. The `playwriter` skill covers browsing. |

Tool names from older versions are dropped silently: `list_dir`, `find_by_name`, `grep_search` and `read_url_content` no longer exist in 1.5.25, and `view_file`, `write_to_file` and `replace_file_content` are now `read_file`, `write_file` and `edit_file`.

## Why each section is kept or removed

A custom agent decides only the tools and the identity. The other sections follow from those, so "removed" below means the custom agent doesn't get the section.

| Section | Why |
| --- | --- |
| `identity` | The body is the same text. |
| `guidelines` | Code reading, comments, code quality and answer accuracy, in Google's wording. The code-quality part can't be removed on its own. |
| `communication_style` | Concise replies and file links. |
| `messaging` | Messages from subagents and background tasks arrive by themselves, so don't poll. |
| `user_information` | OS, workspace and paths. |
| `mcp_servers` | Follows the enabled servers. |
| `subagents` | Present because `invoke_subagent` is listed. The built-in agent's desktop version is mostly a policy for its browser subagent. Its first paragraph still mentions `define_subagent`, which this agent doesn't have. |
| `skills` | Custom agents never get Antigravity's built-in skills. |
| `artifacts` | Artifacts aren't used, but this section appeared in every custom-agent run whatever the tools, and only `excludeDefaultComponents` removes it, which would also remove the skills list. Skills won. |
| `conversation_transcript`, `slash_commands`, `cli_overrides`, `featured_plugins` | Custom agents don't get them. You can still type slash commands. |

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
- **`user-browser` and `windows` are enabled**: control of the user's own browser and of the Windows desktop. The agent sees their tool names under `Lazy:` and reads a schema only when it uses one. Both are for using Antigravity on its own; inside T3 Code the wrapper leaves them out ([stage 2](stage-2-t3-code.md#your-own-mcp-servers)).
- **`notion` and `ticktick` are `disabled: true`**, with some of their tools in `disabledTools` too. Disabled servers can still show up by name, without tools: the built-in agent's desktop prompt listed both, and the 1.5.25 CLI prompt lists `# ticktick` under `mcp_servers` for both agents. Deleting an entry would remove the line. The desktop also connected to both at startup; that wasn't looked into.

## Where each setting applies

| Setting | Desktop | CLI | T3 Code (ACP) |
| --- | --- | --- | --- |
| Agent in `~/.gemini/config/agents` | Dropdown | `--agent` | Only through the stage-2 wrapper |
| `mcp_config.json`: `disabled`, `disabledTools` | Yes | Yes | Yes; T3 copies the file into its profile. With the stage-2 wrapper, the wrapper writes the copy |
| `config.json` (plugins, user settings) | Yes | Yes | No; T3's profile has its own |
| `antigravity-cli/settings.json` | No | Yes | No; T3 rewrites its ACP settings on every launch |

## Tried and doesn't work

So nobody tries these again:

| Attempt | Result |
| --- | --- |
| Keys `disabledTools`, `disabled_tools`, `disallowedTools`, `excludeTools`, `includeSections`, `excludeSections`, `systemPromptConfig.includeSections`, `removePromptSections` in `agent.md` | Ignored without an error, in 1.6.1 too: the tools and sections named there were all still sent. (`disabledTools` works for an MCP server in `mcp_config.json`.) |
| A `# artifacts` heading in the body | Adds a second `artifacts` section next to the stock one. |
| `skills:`, `agents:` or `inheritCustomizations: true` in `agent.md` | Don't bring back built-in skills or subagents. |
| `plugins.swarm.enabled: false` in `config.json` | No effect on the `swarm` tool, which is built in. |
| `--include-default-customizations=false` | No change. |
| `--settings '{"agent": ...}'` for a default agent | `unknown setting "agent"`. |
| Deleting the built-in skills folder | Extracted again on the next start. |
| Naming a custom agent after a built-in one | Rejected. |

## After an update

1. Capture the built-in agent and `antigravity` as in [Inspecting](inspecting.md), and `diff` them.
2. Compare the tools, sections and lists with this page. For each new tool, decide, add it to `tools:` if it's wanted, and record it here under Kept or Removed.
3. Check that the `antigravity` capture is a `custom_agent` request with the 10 tools above. If it's an `agent` request, the agent didn't load and Antigravity fell back to the built-in one.
