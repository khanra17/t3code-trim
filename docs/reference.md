# Reference

## Options

Claude Code takes options as launch arguments in T3 Code. T3 Code has no launch arguments for Antigravity, so there they are keys in `t3code-agy-trim.json`, next to `agy.exe`.

| Claude Code | Antigravity | Variable | What it does |
| --- | --- | --- | --- |
| `--trim-deny <list>` | `"deny"` | `DENY` | What to remove. |
| `--trim-keep <list>` | `"keep"` | `KEEP` | What to keep although `deny` covers it. |
| `--trim-target <path>` | `"target"` | `TARGET` | The real agent. The default for Claude Code is `~/.local/bin/claude`, where its native installer puts it. For Antigravity it's the `agy` on `PATH`, or else the copy T3 Code manages in `~/.t3/tools/antigravity-acp`, which is the order T3 Code uses too. |
| `--trim-log <file>` | `"log"` | `LOG` | Writes what was removed to a file. |
| `--trim-disable` | `"disable": true` | `DISABLE=1` | Passes everything through unchanged. |
| | `"agent"` | `AGENT` | A custom agent from `~/.gemini/config/agents`. Without it, Antigravity uses its built-in agent. |
| | `"linkAgents"` | | Links the agents folder of T3 Code's Antigravity profile to `~/.gemini/config/agents`. On by default. |
| | `"t3McpInAgent"` | | With `agent`, serves T3 Code's tools from the profile's `mcp_config.json`. On by default. |
| | `"acpArgs"` | | Extra arguments for `agy acp`, for example for a [capture](inspecting.md#stage-2-what-t3-code-sends). They apply even with `disable`. |

The variables start with `T3CODE_CLAUDE_TRIM_` or `T3CODE_AGY_TRIM_`, as in `T3CODE_AGY_TRIM_DENY`. `DENY` and `KEEP` add to the lists. For the rest, a launch argument wins over the variable for Claude Code, and the variable wins over the file for Antigravity. `T3CODE_AGY_TRIM_CONFIG` names a different options file.

Two more arguments are for running a program by hand. `--trim-preview <file>` prints a saved block of T3 Code's instructions as it would be filtered, and lists what was removed. `--trim-help` lists the options and the patterns behind each group.

## What the lists take

Separate entries with commas or spaces.

| Entry | In `deny` | In `keep` |
| --- | --- | --- |
| A [group](tools.md#t3-codes-tools), such as `issues`, or `t3` for all of T3 Code's tools | Removes its tools | Keeps them |
| A T3 Code tool, such as `link_issue`, or a pattern, such as `mcp__t3-code__*issue*` | Removes it | Keeps it |
| `third-party` | Turns off every MCP server set up in the agent itself | |
| `mcp__<server>` | Turns off that server | Keeps it on |
| `mcp__<server>__<tool>` | Hides that tool. The server stays on | |
| A tool of Claude Code's own, such as `WebSearch` | Removes it. No effect for Antigravity, where the [agent file](stage-1-antigravity.md#the-agent) decides | |

With `t3` in `deny`, a tool that T3 Code adds in an update stays off for Antigravity until you keep it, because the wrapper filters the tool list itself. Claude Code does its own removing, from a deny list that can't have exceptions. So when `keep` is used, the wrapper names the tools to remove, and it can only name the ones it knows. A new tool can show up in Claude Code until it's added to `src/t3.rs`. `node tools/t3-source.mjs tools` lists the ones that are missing.

## How it works

### Claude Code

T3 Code puts its instructions in the first message to Claude Code, as `appendSystemPrompt`. When its browser or devices are on, it also sends their instructions to every subagent, in the answer to a `SubagentStart` hook. The wrapper filters those two and passes on everything else as it is.

The tools are removed by Claude Code, which gets the deny list as `--disallowedTools`. Third-party MCP servers are turned off with [Claude Code's own arguments](stage-2-t3-code.md#third-party-mcp-servers). Your settings files aren't changed.

If you've turned off tools in Claude Code's settings, T3 Code's instructions about them go too. The wrapper reads `permissions.deny`, `disableWorkflows` and `disableArtifact`, and their opposites `enableWorkflows` and `enableArtifact`.

### Antigravity

T3 Code adds three things to an Antigravity session:

- `<t3_code_instructions>`, a block of text in a prompt. The wrapper filters it. It also removes the lines about Claude Code's tools, which Antigravity doesn't have, and a paragraph on calling T3 Code's tools from a terminal, which would get around the deny list.
- `<pull_request_linking>`, a part of the system prompt. It's filtered the same way, and removed when nothing is left.
- The `t3-code` MCP server. The wrapper runs it and sits in between. It hides denied tools from the tool list and from `tool_search`, filters the tool descriptions, and refuses calls to denied tools, also through `tool_call`.

With `agent` set, the wrapper also starts `agy` with that agent. Two things need care for that:

- T3 Code runs `agy` with a profile of its own, which has none of your agents, and `agy` silently falls back to the built-in agent when it can't find one. So the wrapper links the profile to your agents.
- Custom agents ignore MCP servers that T3 Code passes in the session. So the wrapper adds T3 Code's server to the profile's `mcp_config.json`, next to the servers of yours that aren't denied. The entry holds no secrets: the thread's address and token come from the environment T3 Code gives `agy`.

### The instruction filter

Both wrappers use the same filter. It only removes text. Every sentence that reaches the model was written by T3 Code or the agent's maker, so when they reword something, the new wording comes through.

The filter looks for tool names, not exact sentences:

- A line about a removed tool is dropped. Within a paragraph, only the sentences that name it are dropped, along with the ones that continue them.
- When a removed tool is one item in a list, only the item goes. "Don't poll it (`task_status`, `sleep`, ScheduleWakeup)" becomes "Don't poll it (`task_status`, `sleep`)", so the rule itself isn't lost.
- A wildcard such as `preview_*` counts as removed when every tool it matches is.
- A line about a T3 Code feature, such as threads, is dropped when all of its tools are removed.
- Headings and blocks left empty are removed.

A message that doesn't look as expected passes through untouched.

## Uninstall

Clear **Binary path** in T3 Code, and for Claude Code also **Launch arguments**. For Antigravity, also delete `config/mcp_config.json` in T3 Code's profile, `~/.t3/userdata/providers/antigravity/<hash>/`. T3 Code then copies yours again.

If Antigravity runs from the copy T3 Code manages, because there's no `agy` on `PATH`, updates need the path cleared too: clear it, update in T3 Code, and set it again.

## Source

| File | What's in it |
| --- | --- |
| `src/t3.rs` | T3 Code's tools and the groups |
| `src/filter.rs` | The instruction filter |
| `src/sys.rs` | Helpers for processes and files |
| `src/bin/t3code-claude-trim/` | The wrapper for Claude Code |
| `src/bin/t3code-agy-trim/` | The wrapper for Antigravity |
| `tests/fixtures/` | T3 Code's real instructions, which the tests run the filter on |
| `tools/t3-source.mjs` | Compares the tool list and test texts with the installed T3 Code |
| `tools/inspect.mjs` | Captures and compares what the agents send |
