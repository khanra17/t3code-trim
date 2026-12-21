# t3code-trim

[T3 Code](https://github.com/pingdotgg/t3code) runs coding agents such as Claude Code and Antigravity. It gives each one its own tools, plus instructions for all of them, including tools you never use. This repository has a wrapper for each harness. You set it as that provider's binary in T3 Code and list the tool groups you don't want. It removes those tools and the instructions about them, and leaves the rest of the prompt alone. It can also turn off third-party MCP servers, the ones you set up in the harness yourself, inside T3 Code only. They stay on when you use the harness directly.

| Harness | Wrapper | Executable | Options in T3 Code |
| --- | --- | --- | --- |
| Claude Code | `t3code-claude-trim` | `t3code-claude-trim` | Launch arguments |
| Antigravity | `t3code-agy-trim` | `agy`, because T3 Code runs a custom Antigravity binary only under that name ([why](docs/stage-2-t3-code.md#why-the-executable-is-named-agy)) | `t3code-agy-trim.json` next to the executable, because T3 Code has no launch arguments for Antigravity |

Both are small Rust binaries that relay the harness's input and change only what T3 adds. Neither modifies the harness.

## Docs

The wrappers are the second of two stages. Each harness is first trimmed on its own, with its own settings, so it's lean outside T3 Code too. The wrappers then remove T3's additions on top. Each stage doc lists, by name, every tool and prompt section removed and kept, and why.

- [Stage 1: Claude Code](docs/stage-1-claude-code.md): settings only.
- [Stage 1: Antigravity](docs/stage-1-antigravity.md): a custom agent for the desktop app and CLI.
- [Stage 2: T3 Code](docs/stage-2-t3-code.md): what T3 adds to each harness, and which tool groups and instructions are removed.
- [Inspecting](docs/inspecting.md): how to capture what each harness sends, vanilla, after stage 1, and from T3 Code, to check all of the above after an update.

## Setup

Download the build for your system from [Releases](../../releases). It has a folder for each wrapper. Unzip it to a folder that isn't on `PATH`, such as `%LOCALAPPDATA%\Programs\t3code-trim` on Windows or `~/.local/share/t3code-trim` on Linux and macOS: on `PATH`, the wrapper's `agy` would run in place of the real one. Tested on Windows. The Linux and macOS builds pass the same tests but haven't been used with T3 Code yet.

### Claude Code

In T3 Code, open **Settings → Providers → Claude** and set:

- **Binary path**: the full path to `t3code-claude-trim/t3code-claude-trim.exe` (no `.exe` on Linux and macOS).
- **Launch arguments**: what to remove and what to keep. The setup in use here, and a good start:

  ```
  --trim-deny t3,third-party --trim-keep orchestration,background-wait,html,send-to-user
  ```

This removes every T3 tool except delegating work to other models, waiting for background commands, showing charts and pages in the thread, and sending a full message mid-turn: 8 of 103 tools. It also turns off every [third-party MCP server](#third-party-mcp-servers). To remove only a few [groups](#groups), list just them: `--trim-deny pull-requests,issues`.

T3 Code stops a provider's running threads when its settings change, so do this while none is working.

### Antigravity

1. Create `t3code-agy-trim.json` in the `t3code-agy-trim` folder, next to `agy.exe`:

   ```json
   {
     "agent": "antigravity",
     "deny": "t3,third-party",
     "keep": "orchestration,background-wait,html,send-to-user"
   }
   ```

   The lists are the same as for Claude Code. `agent` runs your own [custom agent](docs/stage-1-antigravity.md#the-agent), here one named `antigravity`; leave it out to keep the built-in agent. `keep` is optional too: without it, list the groups to remove in `deny`.

2. In T3 Code, open **Settings → Providers → Antigravity** and set **Binary path** to that `agy.exe` (no `.exe` on Linux and macOS).
3. Start a new thread. Existing threads keep the agent they started with.

The wrapper runs the same `agy` T3 Code would: the one on `PATH`, else T3's managed runtime. T3 Code doesn't offer updates while a custom binary path is set, so update a `PATH` install with `agy update`; for the managed runtime, clear the binary path, update in T3, then set it again. To stop using the wrapper, clear the binary path and delete `config/mcp_config.json` in the T3 profile (`~/.t3/userdata/providers/antigravity/<hash>/`); T3 then copies yours again.

## Options

Each option has the same name everywhere: a `--trim-` launch argument for Claude Code, a key in `t3code-agy-trim.json` for Antigravity, and an environment variable for either.

| Option | Claude Code | Antigravity | Variable | Effect |
| --- | --- | --- | --- | --- |
| deny | `--trim-deny <list>` | `"deny"` | `DENY` | What to remove: see [What the lists take](#what-the-lists-take). |
| keep | `--trim-keep <list>` | `"keep"` | `KEEP` | Groups, T3 tools or MCP servers to keep although `deny` covers them. |
| target | `--trim-target <path>` | `"target"` | `TARGET` | The real harness. Default: `~/.local/bin/claude`, where Claude Code's native installer puts it; for Antigravity, `agy` on `PATH`, else T3 Code's managed runtime in `~/.t3/tools/antigravity-acp`, the order T3 Code uses. |
| log | `--trim-log <file>` | `"log"` | `LOG` | Append what each rewrite removed to a file. |
| disable | `--trim-disable` | `"disable": true` | `DISABLE=1` | Pass everything through unchanged. Antigravity still gets `acpArgs`. |
| agent | | `"agent"` | `AGENT` | A custom agent from `~/.gemini/config/agents`, the one the desktop app and CLI use. Leave it out to keep Antigravity's built-in agent. |
| linkAgents | | `"linkAgents"` | | Link the T3 profile's `config/agents` to `~/.gemini/config/agents`. Default `true`. |
| t3McpInAgent | | `"t3McpInAgent"` | | With `agent`, serve T3's tools from the profile's `mcp_config.json`. Default `true`. |
| acpArgs | | `"acpArgs"` | | Extra arguments for `agy acp`, such as `--cloud_code_endpoint` for a [capture](docs/inspecting.md#stage-2-what-t3-code-sends). |

Variables are `T3CODE_CLAUDE_TRIM_<name>` and `T3CODE_AGY_TRIM_<name>`, for example `T3CODE_AGY_TRIM_DENY`. A `deny` or `keep` variable adds to the list; the others are overridden by launch arguments for Claude Code and override the file for Antigravity. `T3CODE_AGY_TRIM_CONFIG` names a different options file.

Both wrappers also take `--trim-preview <file>`, which prints a saved block of T3's instructions as it would be filtered and lists what was removed, and `--trim-help`. For Antigravity, run them on `agy.exe` directly; they read the same options file.

## What the lists take

| In `deny` | Claude Code | Antigravity |
| --- | --- | --- |
| A [group](#groups) of T3 tools, a T3 tool such as `link_issue`, or a pattern such as `mcp__t3-code__*issue*` | Removed | Removed |
| `third-party` | Every MCP server that isn't T3's is off | Same |
| `mcp__<server>` | That server is off | Same |
| `mcp__<server>__<tool>` | That tool is hidden; its server stays on | Same |
| A built-in tool, such as `WebSearch` | Removed | No effect: Antigravity's built-in tools are chosen by the [custom agent](docs/stage-1-antigravity.md#the-agent) |

`keep` takes groups, T3 tools and patterns, and `mcp__<server>`.

## Groups

Every T3 tool is in one group, by the feature it's used for.

| Group | Tools | For |
| --- | --- | --- |
| `orchestration` | `delegate_task`, `task_*`, `orchestrator_capabilities` | Handing work to other models |
| `threads` | `t3_thread_*`, `create_threads`, `t3_queue`, `t3_submit_output`, `t3_pending_request`, `t3_attachment_*` | Starting, reading, steering and organizing threads, their files, and the questions waiting in them |
| `projects` | `t3_project_*` | T3's project list |
| `worktrees` | `t3_worktree_*` | Threads' git worktrees |
| `workflows` | `t3_workflow`, `t3_workflow_stop` | Workflow runs |
| `pull-requests` | `*pull_request*`, `ci_logs`, `ci_rerun` | Pull requests and their checks |
| `issues` | `*issue*` | Issues |
| `preview` | `preview_*`, `t3_preview_*` | T3's shared browser |
| `devices` | `device_*` | Simulators, emulators and phones |
| `html` | `html_preview`, `html_render` | Charts and pages shown in the thread |
| `send-to-user` | `send_to_user` | A full message before the turn ends |
| `background-wait` | `t3_background_wait` | Keeping a thread open for a background command |
| `schedule` | `schedule_task`, `*_scheduled_task*` | Scheduled tasks |
| `secrets` | `request_secret` | Asking for passwords and tokens |
| `environment` | `t3_environment_*` | T3's own settings and linked machines |
| `mcp-servers` | `t3_mcp_server_update`, `t3_mcp_servers_read` | The MCP servers set up in T3 |
| `theme` | `t3_theme_*` | T3's look and sidebar |
| `widgets` | `t3_widget_*` | Phone widgets |
| `feedback` | `t3_feedback` | Feedback to T3's makers |
| `t3` | every T3 tool | |

`mcp-servers` is T3's own tools for editing its server list. To turn servers off, use [`third-party`](#third-party-mcp-servers).

[Stage 2](docs/stage-2-t3-code.md#whats-kept) lists every tool by name. To remove a group except a few of its tools, deny the group and keep those: `--trim-deny pull-requests --trim-keep ci_logs`.

`--trim-help` shows the patterns behind each group.

With `"deny": "t3"`, a tool T3 adds in an update is off for Antigravity until you add it to `keep`, because there the wrapper filters the tool list itself. For Claude Code it depends: Claude Code's own deny list does the removing and can't make exceptions, so with `--trim-keep` the wrapper passes it the known tools you don't keep, one by one where needed, and a new tool can show up until it's in `src/t3.rs`. `node tools/t3-source.mjs tools` lists the ones that are missing.

## Third-party MCP servers

These are the servers you set up in Claude Code or Antigravity yourself, for example to control a browser. With `third-party` in `deny`, all of them are off inside T3 Code, including ones you add later, and stay on when you use the harness directly.

Off means the server isn't started, and neither its tools nor its instructions reach the model. Hiding only the tools would leave the rest.

- **To use one in T3 Code**, add `mcp__<server>` to `keep`, with the name it has in the harness's MCP settings: `--trim-keep html,mcp__notes` for a server named `notes`.
- **To turn off only some**, list those as `mcp__<server>` in `deny` instead of `third-party`.
- **Servers you add in T3 Code's own settings** are meant for T3, so `third-party` leaves them on. In Claude Code, once you keep a server by name, name these in `keep` too.

[Stage 2](docs/stage-2-t3-code.md#third-party-mcp-servers) describes how each wrapper does it.

## What each wrapper changes

### Claude Code

T3 sends its instructions as `appendSystemPrompt` in the first message to Claude Code. When its browser or devices are on, it also sends their section to every subagent, as the answer to a `SubagentStart` hook. The wrapper rewrites only those two, passes `deny` on as `--disallowedTools` so the tools themselves go too, and passes everything else through unchanged. Third-party servers are turned off with Claude Code's own arguments for that; your settings files aren't touched.

Tools you remove in Claude Code's own settings count too: `permissions.deny`, `disableWorkflows` (or `enableWorkflows: false`) and `disableArtifact` (or `enableArtifact: false`). T3's instructions about them are removed even if you don't list them.

### Antigravity

T3 adds three things to an Antigravity session, and the wrapper filters each:

| T3 addition | Where | What the wrapper does |
| --- | --- | --- |
| `<t3_code_instructions>` | Text of a `session/prompt` | Removes lines and sentences about denied tools and about Claude Code's tools, which Antigravity doesn't have, and T3's paragraph on calling its tools from a terminal, which would go around the deny list. |
| `<pull_request_linking>` | `_meta.antigravity.systemPrompt.append` | Filtered the same way. Removed when nothing is left. |
| `t3-code` MCP server | `mcpServers` in the session requests | Runs it through the wrapper, which hides denied tools from `tools/list` and `tool_search`, filters the tool descriptions like the instructions, and refuses calls to denied tools, including calls through `tool_call`. `tool_search` and `tool_call` themselves stay as long as any tool behind them does. Removed when every T3 tool is denied. |

With `agent` set, it also:

- adds `--agent <name>` and links T3's private profile to your agents. T3 runs `agy` with its own `GEMINI_HOME`, and an agent name `agy` can't find silently falls back to the built-in agent;
- moves T3's MCP server into the profile's `mcp_config.json`, because custom agents ignore MCP servers passed over ACP. The file is your `~/.gemini/config/mcp_config.json`, without the third-party servers you deny, plus a `t3-code` entry that starts T3's bridge through the wrapper. The entry holds no secrets: the bridge reads the thread's endpoint and token from the environment T3 gives `agy`. The agent then reaches T3's tools with `call_mcp_tool`, as it does any MCP server's.

## How the instructions are filtered

Both wrappers use the same filter. It only removes: every sentence that reaches the model is T3's or the harness's own, so new wording from T3, Claude Code or Antigravity comes through as written. It goes by tool names rather than exact wording, so small changes to T3's text don't break it:

- A line whose topic is a removed tool is dropped. Elsewhere, a sentence that names a removed tool is dropped along with the sentences that continue it.
- A removed tool that is only one item of a list goes without its sentence: "Don't poll it (`task_status`, `sleep`, ScheduleWakeup)" becomes "Don't poll it (`task_status`, `sleep`)". So a rule isn't lost because one of its examples is off.
- A wildcard such as `preview_*` counts as removed when every tool it matches is.
- A line about a T3 feature whose tools are all removed, such as threads or pull requests, is dropped.
- Instructions that name tools you still have stay, including ones about Claude Code's own tools like `Agent`.
- Headings and blocks left empty are removed.

If a message isn't what the wrapper expects, it passes through untouched.

## Build

```
cargo build --release
```

This builds `target/release/t3code-claude-trim` and `target/release/agy`. Shared code is in `src/`: `t3.rs` for T3's tools and groups, `filter.rs` for the instruction filter, `sys.rs` for process and file helpers. Each wrapper is in `src/bin/<wrapper>/`. `cargo test` checks the filter against T3's real instruction text in `tests/fixtures`. [`tools/inspect.mjs`](tools/inspect.mjs) captures and compares what the harnesses send, and [`tools/t3-source.mjs`](tools/t3-source.mjs) checks the tool list and test texts against the installed T3 Code. GitHub Actions tests and builds every push to `main`, so you don't need Rust on your own machine.

## License

MIT
