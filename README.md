# t3code-trim

[T3 Code](https://github.com/pingdotgg/t3code) gives every agent it runs 103 tools of its own, along with instructions on when to use them. t3code-trim removes the ones you don't use from Claude Code and Antigravity, together with the instructions about them.

It can also keep your own MCP servers out of T3 Code while they stay on in Claude Code and Antigravity themselves.

With the setup below:

| | Before | After |
| --- | --- | --- |
| T3 Code tools | 103 | 8 |
| T3 Code's instructions to Claude Code | 7,548 bytes | 3,207 bytes |
| T3 Code's instructions to Antigravity | 7,809 bytes | 2,650 bytes |
| Your own MCP servers in T3 Code | On | Off |

There is one small program per agent. T3 Code starts it in place of the agent, and it starts the real agent and filters what T3 Code sends. T3 Code, Claude Code and Antigravity stay unmodified.

## Install

Download the build for your system from [Releases](../../releases) and unzip it to a folder that isn't on your `PATH`, such as `%LOCALAPPDATA%\Programs\t3code-trim` on Windows or `~/.local/share/t3code-trim` on Linux and macOS. The folder must stay off `PATH` because one of the programs is named `agy`, like Antigravity's own command.

It's tested on Windows. The Linux and macOS builds pass the same tests but haven't been used with T3 Code yet.

For each agent there are two stages. The first trims the agent itself, so it's also lean outside T3 Code. The second trims what T3 Code adds. You can skip the first.

### Claude Code

1. Copy the settings from [stage 1](docs/stage-1-claude-code.md#settings) into `~/.claude/settings.json`. They turn off built-in tools you may want to keep, so read the [reasons](docs/stage-1-claude-code.md#denied) first.
2. In T3 Code, open **Settings → Providers → Claude**.
3. Set **Binary path** to the full path of `t3code-claude-trim.exe`, in the `t3code-claude-trim` folder.
4. Set **Launch arguments** to:

   ```
   --trim-deny t3,third-party --trim-keep orchestration,background-wait,html,send-to-user
   ```

T3 Code stops all running Claude threads when you change these settings.

### Antigravity

1. Save the agent from [stage 1](docs/stage-1-antigravity.md#the-agent) as `~/.gemini/config/agents/antigravity/agent.md`.
2. Save this as `t3code-agy-trim.json` in the `t3code-agy-trim` folder, next to `agy.exe`:

   ```json
   {
     "agent": "antigravity",
     "deny": "t3,third-party",
     "keep": "orchestration,background-wait,html,send-to-user"
   }
   ```

   If you skipped step 1, leave out the `agent` line. Antigravity then uses its built-in agent.
3. In T3 Code, open **Settings → Providers → Antigravity** and set **Binary path** to the full path of that `agy.exe`.
4. Start a new thread. Older threads keep the agent they started with.

On Linux and macOS the programs have no `.exe`. `third-party` needs version 0.6.0 or later.

## What's left on

| From | Claude Code | Antigravity |
| --- | --- | --- |
| T3 Code | `delegate_task`, `orchestrator_capabilities`, `task_cancel`, `task_status`, `html_preview`, `html_render`, `send_to_user`, `t3_background_wait` | The same eight, plus `tool_search` and `tool_call`, which it needs to reach some of them |
| The agent itself | `Read`, `Edit`, `Write`, `Glob`, `Grep`, `Bash`, `Monitor`, `TaskStop`, `WebSearch`, `WebFetch` (in the `web-fetch` subagent only), `Agent`, `SendMessage`, `Skill`, `ToolSearch` | `read_file`, `edit_file`, `write_file`, `run_command`, `manage_task`, `search_web`, `generate_image`, `invoke_subagent`, `manage_subagents`, `send_message`, `call_mcp_tool`, `list_resources`, `read_resource` |
| Third-party MCP servers | None | None |

[Every tool](docs/tools.md) lists all of them, on and off, with what each one does, where it comes from and its group.

## Choose what to remove

`deny` lists what to remove, and `keep` lists exceptions. The setup above denies everything from T3 Code and keeps four groups. To remove only a few groups, name just those:

```
--trim-deny pull-requests,issues
```

Every T3 Code tool is in one group:

| Group | What the tools are for |
| --- | --- |
| `orchestration` | Handing subtasks to other models |
| `threads` | Starting, reading, messaging and organizing threads |
| `projects` | T3 Code's project list |
| `worktrees` | The Git worktrees threads run in |
| `workflows` | Workflow runs |
| `pull-requests` | Pull requests and their CI checks |
| `issues` | Issues |
| `preview` | T3 Code's built-in browser |
| `devices` | iOS simulators and Android emulators |
| `html` | Charts and pages shown in the thread |
| `send-to-user` | Showing you a full message before the turn ends |
| `background-wait` | Keeping a thread active while a background command runs |
| `schedule` | Scheduled tasks |
| `secrets` | Asking you for passwords and tokens |
| `environment` | T3 Code's preferences and your linked machines |
| `mcp-servers` | Editing the list of MCP servers in T3 Code |
| `theme` | How T3 Code looks |
| `widgets` | Widgets on your phone's Home Screen |
| `feedback` | Feedback to the T3 team |
| `t3` | All of the above |

Both lists also take single tools. This removes the pull request tools but keeps `ci_logs`:

```
--trim-deny pull-requests --trim-keep ci_logs
```

For Claude Code, `deny` can name its built-in tools too, such as `WebSearch`. Antigravity's are chosen in the agent file.

## Your own MCP servers

`third-party` in `deny` turns off every MCP server you set up in Claude Code or Antigravity, but only inside T3 Code. Servers you add later are covered too. They aren't started, so neither their tools nor their instructions reach the model.

To use one in T3 Code anyway, add it to `keep` as `mcp__<server>`. A server named `notes` would be:

```
--trim-deny t3,third-party --trim-keep html,mcp__notes
```

To turn off a single server, put `mcp__<server>` in `deny` instead of `third-party`. For a single tool, use `mcp__<server>__<tool>`.

MCP servers you add in T3 Code's own settings stay on, since you added them for T3 Code. The [stage 2 doc](docs/stage-2-t3-code.md#third-party-mcp-servers) has the details.

## Updates

T3 Code doesn't offer Antigravity updates while a custom binary path is set. Run `agy update` instead. Claude Code updates as usual.

With the setup above, a tool added by a T3 Code update stays off in Antigravity until you add it to `keep`. In Claude Code it can show up until t3code-trim [knows about it](docs/reference.md#what-the-lists-take).

## Docs

- [Every tool](docs/tools.md)
- [Reference](docs/reference.md): all options, how the filter works, and how to uninstall
- [Stage 1: Claude Code](docs/stage-1-claude-code.md) and [Antigravity](docs/stage-1-antigravity.md): trimming the agents themselves, with the reason for each choice
- [Stage 2: T3 Code](docs/stage-2-t3-code.md): what T3 Code adds, what is removed, and why
- [Inspecting](docs/inspecting.md): how to see exactly what an agent sends to its model

## Build

GitHub Actions tests and builds every push to `main`. To build it yourself, run `cargo build --release`. The programs end up in `target/release` as `t3code-claude-trim` and `agy`.

## License

MIT
