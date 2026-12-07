# t3code-trim

[T3 Code](https://github.com/pingdotgg/t3code) runs coding agents such as Claude Code and Antigravity, and gives each its own tools plus instructions for all of them, including tools you never use. This repository has a wrapper for each harness. You set it as that provider's binary in T3 Code and list the tool groups you don't want. It removes those tools and the instructions about them, and leaves the rest of the prompt alone.

| Harness | Wrapper | T3 Code setting |
| --- | --- | --- |
| Claude Code | `t3code-claude-trim` | Binary path and launch arguments |
| Antigravity | `agy` | Binary path; options go in `agy-trim.json` |

Both are small Rust binaries that relay the harness's input and change only what T3 adds. Neither modifies the harness.

## Two stages

The wrappers are the second of two stages. Each harness is first trimmed on its own, with its own settings, so it is lean outside T3 Code too. The wrappers then remove T3's additions on top.

- [Stage 1: Claude Code](docs/stage-1-claude-code.md): settings, and why each tool is denied or kept.
- [Stage 1: Antigravity](docs/stage-1-antigravity.md): a custom agent for the desktop app and CLI, and why each tool and prompt section is removed or kept.
- [Stage 2: T3 Code](docs/stage-2-t3-code.md): what T3 adds to each harness, which groups are denied and why.

## Setup

Download the build for your system from [Releases](../../releases) and unzip it anywhere. Tested on Windows. The Linux and macOS builds pass the same tests but haven't been used with T3 Code yet.

### Claude Code

In T3 Code, open **Settings → Providers → Claude** and set:

- **Binary path**: the full path to `t3code-claude-trim.exe` (`t3code-claude-trim` on Linux and macOS).
- **Launch arguments**: the groups to remove, for example:

  ```
  --trim-deny orchestration,threads,pull-requests,issues,ci
  ```

It starts Claude Code from `~/.local/bin/claude`, where the native installer puts it. Set `T3TRIM_TARGET` to use a different path.

### Antigravity

1. Keep the `agy` folder from the download as it is. The executable must be named `agy` because T3 Code accepts no other name, and it reads `agy-trim.json` from its own folder.
2. Create `agy-trim.json` next to it:

   ```json
   {
     "agent": "antigravity",
     "trimDeny": "orchestration,threads,pull-requests,issues,ci"
   }
   ```

3. In T3 Code, open **Settings → Providers → Antigravity** and set **Binary path** to that `agy.exe` (`agy` on Linux and macOS).
4. Start a new thread. Existing threads keep the agent they started with.

T3 Code has no launch arguments for Antigravity, so the options live in that file:

| Key | Effect |
| --- | --- |
| `agent` | A custom agent from `~/.gemini/config/agents`, the same file the desktop app and CLI use. Leave it out to keep Antigravity's built-in agent. |
| `trimDeny` | Groups, T3 tool names or patterns, as for Claude Code. |
| `target` | The real `agy`. Default: T3 Code's managed runtime in `~/.t3/tools/antigravity-acp`. |
| `linkAgents` | Link the T3 profile's `config/agents` to `~/.gemini/config/agents`. Default `true`. |
| `t3McpInAgent` | With `agent`, serve T3's tools from the profile's `mcp_config.json`. Default `true`. |
| `workspaceHint` | With `agent`, add `<workspace>path</workspace>` to a new session's first prompt. Only needed for an agent with `excludeDefaultComponents: true`, which gets no workspace information. Default `false`. |
| `acpArgs` | Extra arguments for `agy acp`. |
| `log` | Append what each rewrite removed to this file. |

Environment variables override the file: `AGYTRIM_AGENT`, `AGYTRIM_DENY`, `AGYTRIM_TARGET`, `AGYTRIM_LOG` and `AGYTRIM_CONFIG` (another config file). `AGYTRIM_DISABLE=1` passes everything through.

While a custom binary path is set, T3 Code doesn't update its managed Antigravity runtime. To update, clear the binary path, update in T3, then set it again. To stop using the wrapper, clear the binary path and delete `config/mcp_config.json` in the T3 profile (`~/.t3/userdata/providers/antigravity/<hash>/`); T3 then copies yours again.

## Groups

| Group | Removes |
| --- | --- |
| `orchestration` | `delegate_task`, `task_*`, `orchestrator_capabilities` |
| `threads` | `t3_thread_*`, `create_threads`, `t3_queue`, `t3_submit_output`, `t3_workflow*` |
| `projects` | `t3_project_*` |
| `theme` | `t3_theme_*` |
| `environment` | `t3_environment_*`, `t3_mcp_server_update`, `t3_mcp_servers_read` |
| `worktrees` | `t3_worktree_*` |
| `devices` | `device_*` |
| `schedule` | scheduled task tools |
| `secrets` | `request_secret` |
| `pull-requests` | pull request tools |
| `issues` | issue tools |
| `ci` | `ci_logs`, `ci_rerun` |
| `attachments` | `t3_attachment_*`, `t3_thread_send_attachments` |
| `pending` | `t3_pending_request` |
| `preview` | `preview_*`, `t3_preview_*` |
| `html` | `html_preview`, `html_render` |
| `background-wait` | `t3_background_wait` |
| `send-to-user` | `send_to_user` |
| `feedback` | `t3_feedback` |
| `t3` | every T3 tool |

A tool belongs to the group of the feature it serves. The MCP server tools are in `environment` and `t3_thread_send_attachments` is in `attachments`, because T3 ships them in those toolkits.

The deny list also takes single T3 tool names, such as `link_issue`, and deny patterns, such as `mcp__t3-code__*issue*`. Run either wrapper with `--trim-help` to see the patterns behind each group.

## What each wrapper changes

### Claude Code

T3 sends its instructions as `appendSystemPrompt` in the first message to Claude Code. The wrapper rewrites only that field, passes `--trim-deny` on as `--disallowedTools` so the tools themselves go too, and passes everything else through unchanged.

Tools you deny in Claude Code's `permissions.deny` setting count too, as do `disableWorkflows` and `disableArtifact`. T3's instructions about them are removed even if you don't list them.

| Option | Effect |
| --- | --- |
| `--trim-preview <file>` | Print a file as it would be filtered and list what was removed. |
| `--trim-off` | Pass everything through unchanged. |
| `--trim-help` | List the options and groups. |
| `T3TRIM_DENY` | Same as `--trim-deny`. |
| `T3TRIM_LOG=<file>` | Append what was removed in each session to a file. |

### Antigravity

T3 adds three things to an Antigravity session, and the wrapper filters each:

| T3 addition | Where | What the wrapper does |
| --- | --- | --- |
| `<t3_code_instructions>` | Text of a `session/prompt` | Removes lines and sentences about denied tools and about Claude Code's tools, which Antigravity doesn't have. Rewrites the paragraph on deferred tools to list only the allowed ones. |
| `<pull_request_linking>` | `_meta.antigravity.systemPrompt.append` | Filtered the same way. Removed when nothing is left. |
| `t3-code` MCP server | `mcpServers` in the session requests | Runs it through the wrapper, which hides denied tools from `tools/list` and `tool_search` and refuses calls to them, including calls through `tool_call`. Removed when every T3 tool is denied. |

With `agent` set, it also:

- adds `--agent <name>` and links T3's private profile to your agents. T3 runs `agy` with its own `GEMINI_HOME`, and an agent name `agy` can't find silently falls back to the built-in agent;
- moves T3's MCP server into the profile's `mcp_config.json`, because custom agents ignore MCP servers passed over ACP. The file is your `~/.gemini/config/mcp_config.json` plus a `t3-code` entry that starts T3's bridge through the wrapper. The entry holds no secrets: the bridge reads the thread's endpoint and token from the environment T3 gives `agy`. The agent then reaches T3's tools with `call_mcp_tool`, and the rewritten instructions say how.

`agy --trim-preview <file>` prints a captured `<t3_code_instructions>` block as the wrapper would send it.

## How the instructions are filtered

Both wrappers use the same filter. It goes by tool names rather than exact wording, so small changes to T3's text don't break it:

- A line whose topic is a removed tool is dropped. Elsewhere, a sentence that names a removed tool is dropped along with the sentences that continue it.
- A line about a T3 feature whose tools are all removed, such as threads or pull requests, is dropped.
- Instructions that name tools you still have stay, including ones about Claude Code's own tools like `Agent`.
- Headings and blocks left empty are removed.

If a message isn't what the wrapper expects, it passes through untouched.

## Build

```
cargo build --release
```

This builds `target/release/t3code-claude-trim` and `target/release/agy`. Shared code is in `src/` (`t3.rs` for T3's tools and groups, `filter.rs` for the instruction filter), and each wrapper is in `src/bin/`. `cargo test` checks the filter against T3's real instruction text in `tests/fixtures`.

## License

MIT
