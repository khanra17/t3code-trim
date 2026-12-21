# Stage 2: T3 Code

T3 Code runs Claude Code and Antigravity as providers and adds its own tools and instructions to both. Stage 2 keeps the stage-1 setup inside T3 and removes the T3 additions that aren't used, through the wrappers in this repository. Nothing in T3 Code or the harnesses is modified.

The T3 tool catalog was checked against the installed app on 2026-12-21 (T3 Code 0.1.18, nightly 20261221.6559) with [`tools/t3-source.mjs`](inspecting.md#after-a-t3-code-update). To see what T3 sends in your setup, and what the wrappers remove from it, see [Inspecting](inspecting.md#stage-2-what-t3-code-sends).

## What T3 adds

### Claude Code

- **Instructions**, sent as `appendSystemPrompt` in the first message to Claude Code. See [Instructions](#instructions) for the topics.
- **Tools** on the `t3-code` MCP server, named `mcp__t3-code__*`. Claude Code defers them behind `ToolSearch`.
- **Browser and device instructions for subagents**, when T3's browser or devices are on: the answer to a `SubagentStart` hook. T3's browser is on by default, and its text tells the agent not to use or install the project's own browser tool.

Claude Code reads your settings inside T3 too, so stage 1 carries over by itself. The wrapper only has to handle T3's part.

### Antigravity

ACP has no system prompt field T3 could fill, so T3 sends most of its text as part of your message ("ACP lacks system/developer fields" in [`orchestrationInstructions.ts`](https://github.com/pingdotgg/t3code/blob/main/packages/provider-core/src/server/orchestrationInstructions.ts)):

- **Instructions** in a `<t3_code_instructions>` block, before your message, which T3 wraps in `<user_request>`. It goes with the first message, and again only when the interaction mode, the T3 tools, the device tools or their exposure change; not with every message. Topics: the interaction mode, the shared browser, devices, the same orchestration text Claude Code gets, deferred tools, and a terminal fallback.
- **`<runtime_info>`** after your message: you run in T3 Code, on which model, and files can be embedded.
- **`<pull_request_linking>`** as `_meta.antigravity.systemPrompt.append`. It's the only T3 text in Antigravity's system prompt (`sessionSystemPromptAppend` in `AntigravityAdapterV2.ts`).
- **Tools** on the `t3-code` MCP server. Only the orchestration tools, `tool_search` and `tool_call` are offered directly; the rest are reached through those two.

So T3's part looks small in an Antigravity capture: it isn't in the system prompt, and the system prompt's one T3 piece, `<pull_request_linking>`, is removed by the deny list.

Stage 1 doesn't carry over by itself. T3 never passes `--agent` and runs `agy` with a private `GEMINI_HOME` that doesn't contain your agents, so a stock T3 thread uses the built-in agent. The wrapper adds the agent.

Captured with the prompt `Reply with just the word: ok`, with T3 Code 0.1.14 and the deny list of that time:

| | Stock T3 | Stage 2 |
| --- | --- | --- |
| Prompt tokens | 13,310 | 6,810 |
| T3 text in the system prompt | `<pull_request_linking>`, about 300 tokens | None |
| `t3-code` in `<mcp_servers>` | `tool_search`, `tool_call` under `Eager:` | `tool_search`, `tool_call` under `Lazy:` |
| Tools | 19: the built-in 15, `mcp_t3-code_tool_search`, `mcp_t3-code_tool_call`, `list_resources`, `read_resource` | 12: the agent's 9, `call_mcp_tool`, `list_resources`, `read_resource` |
| `<t3_code_instructions>` in the message | About 1,500 tokens | About 540 tokens |

`call_mcp_tool`, `list_resources` and `read_resource` aren't in the stage-1 captures because no MCP server is enabled there. In T3, the wrapper puts T3's server in the profile's `mcp_config.json`, which gives the agent those three tools, and a custom agent reaches MCP tools lazily, through `call_mcp_tool`. The built-in agent gets T3's server over ACP and declares `tool_search` and `tool_call` directly instead.

## What's kept

Everything from T3 is denied except a keep list, and so is every [third-party MCP server](#third-party-mcp-servers). Both harnesses use the same lists. For Claude Code:

```
--trim-deny t3,third-party --trim-keep orchestration,background-wait,html,send-to-user
```

For Antigravity: `"deny": "t3,third-party"`, `"keep": "orchestration,background-wait,html,send-to-user"`.

Of T3's 103 tools, 8 are kept: handing subtasks to other models, waiting for background commands, showing charts and pages in the thread, and showing a full message mid-turn. T3 explains the background wait to Claude Code only; for Antigravity it's just available.

| Group | Tools | Status |
| --- | --- | --- |
| `orchestration` | `delegate_task`, `orchestrator_capabilities`, `task_cancel`, `task_status` | Kept |
| `html` | `html_preview`, `html_render` | Kept |
| `send-to-user` | `send_to_user` | Kept |
| `background-wait` | `t3_background_wait` | Kept |
| `threads` | `create_threads`, `t3_attachment_discard`, `t3_attachment_prepare_upload`, `t3_pending_request`, `t3_queue`, `t3_submit_output`, `t3_thread_configure`, `t3_thread_force_stop`, `t3_thread_group`, `t3_thread_handoff`, `t3_thread_import`, `t3_thread_interrupt`, `t3_thread_launch`, `t3_thread_list`, `t3_thread_organize`, `t3_thread_read`, `t3_thread_search`, `t3_thread_send`, `t3_thread_send_attachments`, `t3_thread_transfer`, `t3_thread_update`, `t3_thread_wait` | Denied |
| `projects` | `t3_project_clone`, `t3_project_create`, `t3_project_delete`, `t3_project_list`, `t3_project_read`, `t3_project_update` | Denied |
| `worktrees` | `t3_worktree_handoff`, `t3_worktree_list`, `t3_worktree_status` | Denied |
| `workflows` | `t3_workflow`, `t3_workflow_stop` | Denied |
| `pull-requests` | `ci_logs`, `ci_rerun`, `link_pull_request`, `link_pull_requests`, `list_thread_pull_requests`, `pull_request_create`, `pull_request_list`, `pull_request_merge`, `pull_request_read`, `pull_request_respond`, `pull_request_review`, `pull_request_update`, `read_pull_request_guide`, `unlink_pull_request`, `unlink_pull_requests`, `unwatch_pull_request`, `watch_pull_request`, `write_pull_request_guides` | Denied |
| `issues` | `comment_on_issue`, `create_issue`, `link_issue`, `list_issues`, `list_thread_issues`, `read_issue`, `set_issue_state`, `unlink_issue` | Denied |
| `preview` | `preview_act`, `preview_dialog`, `preview_evaluate`, `preview_navigate`, `preview_open`, `preview_recording_start`, `preview_recording_stop`, `preview_resize`, `preview_set_appearance`, `preview_snapshot`, `preview_status`, `preview_wait_for`, `t3_preview_close`, `t3_preview_list` | Denied |
| `devices` | `device_close`, `device_list`, `device_open`, `device_screenshot` | Denied |
| `schedule` | `delete_scheduled_task`, `list_scheduled_tasks`, `run_scheduled_task_now`, `schedule_task` | Denied |
| `secrets` | `request_secret` | Denied |
| `environment` | `t3_environment_link`, `t3_environment_links`, `t3_environment_preferences_update`, `t3_environment_read`, `t3_environment_unlink` | Denied |
| `mcp-servers` | `t3_mcp_server_update`, `t3_mcp_servers_read` | Denied |
| `theme` | `t3_theme_read`, `t3_theme_set` | Denied |
| `widgets` | `t3_widget_delete`, `t3_widget_list`, `t3_widget_set` | Denied |
| `feedback` | `t3_feedback` | Denied |

**The browser.** `preview_*` isn't needed to work on a web app. In a benchmark of 14 threads, agents started the app from the terminal, checked it with HTTP requests and the project's own browser tests, and took screenshots with Playwright scripts. None used T3's browser. It's for a page you and the agent look at together. To get it back, add `preview` to the keep list.

**Android emulators.** `device_*` doesn't suit emulators that run in parallel (read from T3 0.1.18 and its `expo-device-hub` 0.26.1, not tried). `device_open` starts an AVD without `-read-only`, and if that AVD already runs, it attaches to the running one instead of starting another. It needs `ffmpeg` with libx264 on `PATH`, and `device_list` also lists phones connected through adb. Starting the emulator from the terminal with `-read-only` avoids all of that.

The group `t3` is every T3 tool. Each tool is in one other group, the feature it's used for.

A tool T3 adds in an update stays off for Antigravity, where the wrapper filters the list itself. In Claude Code it can show up until it's in the catalog in `src/t3.rs`, because Claude Code's deny list can't make exceptions, so the wrapper has to name what goes. After an update, run `node tools/t3-source.mjs tools`, which lists the tools the catalog is missing. The test `every_t3_tool_is_in_exactly_one_group` catches tools in the catalog without a group.

## Third-party MCP servers

MCP servers set up in the harness itself are for using it directly. Inside T3 they're off, whatever they are, because the deny lists contain `third-party`. A server added later is off in T3 without a change here.

| | How the wrapper turns servers off |
| --- | --- |
| Claude Code, all | Adds `--strict-mcp-config`: Claude Code then ignores every MCP configuration of its own, in your settings, the project's `.mcp.json`, plugins and connectors, and uses only what T3 passes. |
| Claude Code, all but the ones in `keep` | That flag has no exceptions, so the wrapper adds `allowedMcpServers`, with T3's server and the kept ones, to the `--settings` JSON T3 passes. |
| Claude Code, `mcp__<server>` | Adds the server to `deniedMcpServers` in the same JSON, which Claude Code combines with your own list. |
| Antigravity | Leaves the servers out of the `mcp_config.json` it writes to T3's profile, the only file `agy` reads servers from there. An entry with `disabled: true` would still show the server's name in the prompt. |

A single tool, `mcp__<server>__<tool>`, is hidden through `--disallowedTools` in Claude Code and `disabledTools` in that `mcp_config.json` in Antigravity.

Hiding all of a server's tools isn't enough to turn it off. In Claude Code 2.1.353, with only `--disallowedTools mcp__<server>`, the server still ran, its instructions stayed in the prompt, and three tools for reading MCP resources were added. With the settings above, all of that is gone.

**Servers set up in T3's own settings** reach Claude Code the way T3's server does, so `third-party` leaves them on. `mcp__<server>` in `deny` turns one off, and with a third-party server in `keep` they have to be kept by name too. Antigravity gets them over ACP, where a custom agent ignores them.

To use a third-party server in T3, add `mcp__<server>` to the keep list and start a new thread. Changing the launch arguments stops running Claude threads; the Antigravity file is read at the next start.

## Instructions

The filter drops whatever is about a denied tool. Neither wrapper writes instruction text: what reaches the model is T3's own text minus what the filter drops, so when T3 rewords something, the new wording comes through. A sentence about a denied tool goes as a whole. Where a denied tool is only one item of a list, or a closing "never …" part, only the name goes and the rule stays.

These are the topics in T3's instructions and what the lists above leave, from the samples in `tests/fixtures`. "Removed" names the group or reason.

### Claude Code: `appendSystemPrompt`

7,548 bytes become 3,207.

| Part | Topic | Status |
| --- | --- | --- |
| `<runtime_info>` | You run in T3 Code; files and media can be embedded with Markdown | Kept |
| `<workspace_folders>`, multi-folder projects only | The project's folders and repositories | Kept |
| `<pull_request_linking>` | Link each PR and issue you work on | Removed: `pull-requests`, `issues` |
| Feedback | Send `t3_feedback` | Removed: `feedback` |
| `## T3 Code orchestration` | Native subagents or `delegate_task`; call `orchestrator_capabilities` first; reviews; follow a delegate's `next`; as a subagent, do the work yourself | Kept |
| | Workflows only when asked, and `Workflow` and `ScheduleWakeup` as examples in two rules | Removed: denied in stage 1. The rules themselves stay |
| | New threads only when asked, and how to choose their worktree; continue a reviewer's thread; read a thread before answering about it; link threads by their `link` | Removed: `threads` |
| | Other machines and linked environments | Removed: `environment` |
| | Ask for logins, tokens and passwords with `request_secret` | Removed: `secrets` |
| | Change MCP servers with `t3_mcp_server_update` | Removed: `mcp-servers` |
| | Arrange the sidebar with `t3_theme_set` | Removed: `theme` |
| | Phone widgets with `t3_widget_set`, on some setups | Removed: `widgets` |
| | T3 tools may load late | Kept |
| `### Visuals and preview` | Show charts and visuals with `html_*` | Kept |
| | When to use `preview_*` | Removed: `preview` |
| `### Background work you wait on` | `t3_background_wait` | Kept |
| `### Text the user must read mid-turn` | `send_to_user` | Kept |
| `## T3 Code browser`, with T3's browser on | Use `preview_*`, not other browser tools; also sent to every subagent | Removed: `preview` |
| `## T3 Code devices`, with devices on | Simulators and emulators through `device_*`; also sent to every subagent | Removed: `devices` |

### Antigravity: `<t3_code_instructions>` and the system prompt append

6,601 bytes become 2,650, and the 1,208 of the system prompt append become none.

| Part | Topic | Status |
| --- | --- | --- |
| `## T3 Code interaction mode` | Make reasonable assumptions; ask only when a decision matters | Kept |
| `## T3 Code browser` | `preview_*` is the browser shared with the user | Removed: `preview` |
| `## T3 Code orchestration` | `delegate_task`, `orchestrator_capabilities`, reviews, following a delegate | Kept |
| | Use your native subagent tool for your own provider | Removed: it names Claude Code's and Codex's tools, which Antigravity doesn't have |
| | New threads, reading, linking and archiving threads, other machines, secrets, MCP servers, the sidebar | Removed: their tools are denied |
| `### Visuals and preview` | Show charts and visuals with `html_*` | Kept |
| | When to use `preview_*` | Removed: `preview` |
| Deferred T3 tools | Reach the other T3 tools with `tool_search` and `tool_call` | Kept, without the denied examples |
| ACP fallback | Call T3's tools from a terminal when they're missing | Removed: it would go around the deny list |
| `<runtime_info>`, after your message | You run in T3 Code, on which model; files can be embedded | Kept |
| `<pull_request_linking>` (system prompt append) | Link each PR and issue you work on | Removed: `pull-requests`, `issues` |

The MCP filter treats T3's tool descriptions the same way.

`task_cancel` isn't one of the tools T3 offers Antigravity directly; it's reached through `tool_call`. So `tool_search` and `tool_call` stay as long as any tool behind them is allowed.

## Claude Code in T3

In **Settings → Providers → Claude**:

- **Binary path:** `%LOCALAPPDATA%\Programs\t3code-trim\t3code-claude-trim\t3code-claude-trim.exe`
- **Launch arguments:** the line in [What's kept](#whats-kept)

T3 Code stops the provider's running threads when these change.

The wrapper rewrites `appendSystemPrompt` and the `SubagentStart` answers, and passes the list on as `--disallowedTools`, so the tools and their instructions go together. It also reads stage 1's `permissions.deny`, `disableWorkflows` and `disableArtifact`, so T3's lines about tools removed there, such as `Workflow` or `ScheduleWakeup`, go too.

## Antigravity in T3

In **Settings → Providers → Antigravity**:

- **Binary path:** `%LOCALAPPDATA%\Programs\t3code-trim\t3code-agy-trim\agy.exe`

with `t3code-agy-trim.json` next to it:

```json
{
  "agent": "antigravity",
  "deny": "t3,third-party",
  "keep": "orchestration,background-wait,html,send-to-user"
}
```

Threads started before the switch keep the agent they started with.

With this config the wrapper:

1. adds `--agent antigravity` and links T3's profile to `~/.gemini/config/agents`;
2. writes the profile's `mcp_config.json`: your own, without the third-party servers you deny, plus T3's MCP server, because custom agents ignore servers passed over ACP. The agent then reaches T3's tools through `call_mcp_tool`, which `inheritMcp: true` provides;
3. filters `<t3_code_instructions>` and removes `<pull_request_linking>`, as in [Instructions](#instructions);
4. filters the MCP server so denied tools are neither listed, found by `tool_search` nor callable through `tool_call`. A call to a denied tool gets the error "The T3 tool `<name>` is turned off here." That tool result is the only text the wrapper writes.

Checked with `agy` 1.6.1 and the current lists, started the way T3 starts it: the agent's 10 tools plus `call_mcp_tool`, `list_resources` and `read_resource`; from T3, `delegate_task`, `orchestrator_capabilities`, `task_status`, `tool_search` and `tool_call` under `Lazy:`, and no T3 text in the system prompt.

### Things to know

- **Updates:** T3 doesn't offer updates while a custom binary path is set. The wrapper runs `agy` from `PATH` when there is one, as T3 does, so `agy update` keeps it current. Only if it falls back to T3's managed runtime: clear the path, update in T3, then set it again.
- **Uninstalling:** clear the binary path and delete `config/mcp_config.json` in the T3 profile (`~/.t3/userdata/providers/antigravity/<hash>/`). Otherwise T3 keeps the wrapper's version of that file.
- **Third-party MCP servers** in `~/.gemini/config/mcp_config.json` reach the agent in T3 too, unless `deny` covers them.

### Why the executable is named `agy`

T3 Code accepts a custom Antigravity binary only if the path you give, or the file it links to, is named `agy` or `antigravity`, optionally with `.exe`, `.cmd` or `.bat` (`isAntigravityCli` in [`apps/server/src/provider/AntigravityInstallation.ts`](https://github.com/pingdotgg/t3code/blob/main/apps/server/src/provider/AntigravityInstallation.ts)). Any other name fails with "The custom Antigravity executable is missing or not executable, or it is not the agy CLI." The name is how T3 recognizes the `agy` CLI, which it starts as `<binary> acp`. [#32503](https://github.com/pingdotgg/t3code/pull/32503) added the check when T3 also accepted Google's standalone ACP server, which starts differently. The Claude Code provider has no such check: T3 hands its binary path to the Claude Agent SDK, which runs whatever is there.

Ways around it, checked against T3's source on 2026-12-07:

| Route | Result |
| --- | --- |
| A second Antigravity instance in **Settings → Providers** | Supported, one per Google account by T3's docs, but it uses the same driver and the same name check. It only lets a stock instance and a trimmed one exist side by side, each with its own sign-in. |
| An `agy.cmd` launcher that runs `t3code-agy-trim.exe` | Accepted, but T3 starts `.cmd` files through `cmd.exe`, which adds a process between T3 and the wrapper. Still a file named `agy`. |
| A symlink named `agy.exe` to `t3code-agy-trim.exe` | Accepted, since the link's own name passes. Windows needs Developer Mode or admin rights for symlinks. Still a file named `agy`. |
| A local agent in T3's generic ACP registry | Takes any command name, but it's a generic driver: no private profile, no `<pull_request_linking>` append, none of the Antigravity driver's skills and usage handling. Its few `agy`-specific settings also go by the name. |

None is simpler than naming the executable `agy` and keeping it in a folder named after the wrapper.
