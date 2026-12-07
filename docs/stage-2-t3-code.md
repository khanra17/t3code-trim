# Stage 2: T3 Code

T3 Code runs Claude Code and Antigravity as providers and adds its own tools and instructions to both. Stage 2 keeps the stage-1 setup inside T3 and removes the T3 additions that aren't used, through the wrappers in this repository. Nothing in T3 Code or the harnesses is modified.

The T3 tool catalog was checked against T3's main branch on 2026-12-06 (T3 Code 0.1.14). To see what T3 sends in your setup, and what the wrappers remove from it, see [Inspecting](inspecting.md#stage-2-what-t3-code-sends).

## What T3 adds

### Claude Code

- **Instructions**, sent as `appendSystemPrompt` in the first message to Claude Code. See [Instructions](#instructions) for the topics.
- **Tools** on the `t3-code` MCP server, named `mcp__t3-code__*`. Claude Code defers them behind `ToolSearch`.

Claude Code reads your settings inside T3 too, so stage 1 carries over by itself. The wrapper only has to handle T3's part.

### Antigravity

ACP has no system prompt field T3 could fill, so T3 sends most of its text as part of your message ("ACP lacks system/developer fields" in [`orchestrationInstructions.ts`](https://github.com/pingdotgg/t3code/blob/main/packages/provider-core/src/server/orchestrationInstructions.ts)):

- **Instructions** in a `<t3_code_instructions>` block, before your message, which T3 wraps in `<user_request>`. It goes with the first message, and again only when the interaction mode, the T3 tools, the device tools or their exposure change; not with every message. Topics: the interaction mode, the shared browser, devices, the same orchestration text Claude Code gets, deferred tools, and a terminal fallback.
- **`<runtime_info>`** after your message: you run in T3 Code, on which model, and files can be embedded.
- **`<pull_request_linking>`** as `_meta.antigravity.systemPrompt.append`. It's the only T3 text in Antigravity's system prompt (`sessionSystemPromptAppend` in `AntigravityAdapterV2.ts`).
- **Tools** on the `t3-code` MCP server. Only the orchestration tools, `tool_search` and `tool_call` are offered directly; the rest are reached through those two.

So T3's part looks small in an Antigravity capture: it isn't in the system prompt, and the system prompt's one T3 piece, `<pull_request_linking>`, is removed by the deny list.

Stage 1 doesn't carry over by itself. T3 never passes `--agent` and runs `agy` with a private `GEMINI_HOME` that doesn't contain your agents, so a stock T3 thread uses the built-in agent. The wrapper adds the agent.

Captured with the prompt `Reply with just the word: ok`:

| | Stock T3 | Stage 2 |
| --- | --- | --- |
| Prompt tokens | 13,310 | 6,810 |
| T3 text in the system prompt | `<pull_request_linking>`, about 300 tokens | None |
| `t3-code` in `<mcp_servers>` | `tool_search`, `tool_call` under `Eager:` | `tool_search`, `tool_call` under `Lazy:` |
| Tools | 19: the built-in 15, `mcp_t3-code_tool_search`, `mcp_t3-code_tool_call`, `list_resources`, `read_resource` | 12: the agent's 9, `call_mcp_tool`, `list_resources`, `read_resource` |
| `<t3_code_instructions>` in the message | About 1,500 tokens | About 540 tokens |

`call_mcp_tool`, `list_resources` and `read_resource` aren't in the stage-1 captures because no MCP server is enabled there. In T3, the wrapper puts T3's server in the profile's `mcp_config.json`, which gives the agent those three tools, and a custom agent reaches MCP tools lazily, through `call_mcp_tool`. The built-in agent gets T3's server over ACP and declares `tool_search` and `tool_call` directly instead.

## The deny list

The same list for both harnesses:

```
orchestration,threads,projects,theme,environment,worktrees,devices,schedule,secrets,pull-requests,issues,ci,attachments,pending,feedback
```

It removes 80 of T3's 98 tools and keeps 18.

| Group | Tools | Status | Why |
| --- | --- | --- | --- |
| `orchestration` | `delegate_task`, `orchestrator_capabilities`, `task_cancel`, `task_status` | Denied | Delegating to other providers and models isn't used. Each harness's own subagents cover parallel work. |
| `threads` | `create_threads`, `t3_queue`, `t3_submit_output`, `t3_thread_configure`, `t3_thread_handoff`, `t3_thread_import`, `t3_thread_interrupt`, `t3_thread_launch`, `t3_thread_list`, `t3_thread_organize`, `t3_thread_read`, `t3_thread_search`, `t3_thread_send`, `t3_thread_send_attachments`, `t3_thread_transfer`, `t3_thread_update`, `t3_thread_wait`, `t3_workflow`, `t3_workflow_stop` | Denied | Creating, reading and steering other T3 threads from the agent isn't used. |
| `projects` | `t3_project_clone`, `t3_project_create`, `t3_project_delete`, `t3_project_list`, `t3_project_read`, `t3_project_update` | Denied | T3 administration, done in T3's UI. |
| `theme` | `t3_theme_read`, `t3_theme_set` | Denied | Same. |
| `environment` | `t3_environment_link`, `t3_environment_links`, `t3_environment_preferences_update`, `t3_environment_read`, `t3_environment_unlink`, `t3_mcp_server_update`, `t3_mcp_servers_read` | Denied | Same. The MCP server tools are here because T3 ships them in its environment toolkit. |
| `worktrees` | `t3_worktree_handoff`, `t3_worktree_list`, `t3_worktree_status` | Denied | Same. |
| `devices` | `device_close`, `device_list`, `device_open`, `device_screenshot` | Denied | No iOS or Android simulators. |
| `schedule` | `delete_scheduled_task`, `list_scheduled_tasks`, `run_scheduled_task_now`, `schedule_task` | Denied | Not used. |
| `secrets` | `request_secret` | Denied | Not used. |
| `pull-requests` | `link_pull_request`, `link_pull_requests`, `list_thread_pull_requests`, `pull_request_create`, `pull_request_list`, `pull_request_merge`, `pull_request_read`, `pull_request_respond`, `pull_request_review`, `pull_request_update`, `read_pull_request_guide`, `unlink_pull_request`, `unlink_pull_requests`, `unwatch_pull_request`, `watch_pull_request`, `write_pull_request_guides` | Denied | T3's PR tools aren't used. |
| `issues` | `comment_on_issue`, `create_issue`, `link_issue`, `list_issues`, `list_thread_issues`, `read_issue`, `set_issue_state`, `unlink_issue` | Denied | T3's issue tools aren't used. |
| `ci` | `ci_logs`, `ci_rerun` | Denied | T3's CI tools aren't used. |
| `attachments` | `t3_attachment_discard`, `t3_attachment_prepare_upload`, `t3_thread_send_attachments` | Denied | Not used. |
| `pending` | `t3_pending_request` | Denied | Not used. |
| `feedback` | `t3_feedback` | Denied | Feedback to T3 about its tools isn't wanted. |
| `preview` | `preview_act`, `preview_dialog`, `preview_evaluate`, `preview_navigate`, `preview_open`, `preview_recording_start`, `preview_recording_stop`, `preview_resize`, `preview_set_appearance`, `preview_snapshot`, `preview_status`, `preview_wait_for`, `t3_preview_close`, `t3_preview_list` | Kept | The browser shared with the user in T3. |
| `html` | `html_preview`, `html_render` | Kept | Charts and visuals shown in the thread. |
| `background-wait` | `t3_background_wait` | Kept | Keeps the thread marked as working while the agent waits for a background command. |
| `send-to-user` | `send_to_user` | Kept | Shows the user something in full mid-turn, such as a draft. |

`t3_thread_send_attachments` is in both `threads` and `attachments`. The group `t3` removes every T3 tool.

A T3 tool added in an update belongs to no group until the catalog in `src/t3.rs` is updated, so it isn't removed. The test `every_t3_tool_is_in_a_group` catches tools in the catalog without a group; the catalog itself has to be checked against T3's source (`apps/server/src/mcp/toolkits`).

## Instructions

The filter drops whatever is about a denied tool. Neither wrapper writes instruction text: what reaches the model is T3's own text minus what the filter drops, so when T3 rewords something, the new wording comes through. A sentence naming a denied tool goes as a whole, even if it also says something useful about allowed tools.

These are the topics in T3's instructions and what the deny list above leaves, from the samples in `tests/fixtures`. "Removed" names the group or reason.

### Claude Code: `appendSystemPrompt`

6,414 bytes become 2,320. With devices and feedback present, 8,945 become 2,633.

| Part | Topic | Status |
| --- | --- | --- |
| `<runtime_info>` | You run in T3 Code; files and media can be embedded with Markdown | Kept |
| `<workspace_folders>`, multi-folder projects only | The project's folders and repositories | Kept |
| `<pull_request_linking>` | Link each PR and issue you work on | Removed: `pull-requests`, `issues` |
| `## T3 Code orchestration` | Ordinary coding tasks need no T3 tools | Kept |
| | Use your native subagent tool for your own provider | Kept |
| | `delegate_task` for other providers; background agents and workflows through `delegate_task` | Removed: `orchestration`, and `Workflow` denied in stage 1 |
| | Call `orchestrator_capabilities` before delegating; delegate reviews; follow a delegate's `next` instead of polling | Removed: `orchestration` |
| | As a subagent, do the work yourself | Kept |
| | New threads only when asked; read a thread before answering about it; link threads by their `link` | Removed: `threads` |
| | Other machines and linked environments | Removed: `environment` |
| | Ask for logins, tokens and passwords with `request_secret` | Removed: `secrets` |
| | Change MCP servers with `t3_mcp_server_update` | Removed: `environment` |
| | T3 tools may load late | Kept |
| `### Visuals and preview` | Show charts and visuals with `html_*`; use `preview_*` only for browser work that was asked for | Kept |
| `### Background work you wait on` | `t3_background_wait` | Kept |
| `### Text the user must read mid-turn` | `send_to_user` | Kept |
| `## T3 Code devices`, when a device is available | Simulators and emulators through `device_*` | Removed: `devices` |
| Feedback, in some sessions | Send `t3_feedback` reports | Removed: `feedback` |

### Antigravity: `<t3_code_instructions>` and the system prompt append

5,973 bytes become 1,936.

| Part | Topic | Status |
| --- | --- | --- |
| `## T3 Code interaction mode` | Make reasonable assumptions; ask only when a decision matters | Kept |
| `## T3 Code browser` | `preview_*` is the browser shared with the user | Kept |
| `## T3 Code orchestration` | The same lines as for Claude Code, with the same results | As above |
| | Use your native subagent tool for your own provider | Removed: it names Claude Code's and Codex's tools, which Antigravity doesn't have |
| `### Visuals and preview` | As for Claude Code | Kept |
| Deferred T3 tools | Only the orchestration tools, `tool_search` and `tool_call` are declared directly | Kept |
| | Reach the other T3 tools with `tool_search` and `tool_call` | Removed: its examples name denied tools (`delegate_task`, `t3_thread_*`, …) |
| ACP fallback | Call the orchestration tools from a terminal when T3's tools are missing | Removed: `orchestration` |
| `<runtime_info>`, after your message | You run in T3 Code, on which model; files can be embedded | Kept |
| `<pull_request_linking>` (system prompt append) | Link each PR and issue you work on | Removed: `pull-requests`, `issues` |

Without the how-to sentence, the agent still finds T3's tools: `<mcp_servers>` lists `tool_search` and `tool_call`, and their schemas, with T3's descriptions, say how to use them. Checked in a T3 thread asked for a chart: the agent read both schemas, found `html_preview` with `tool_search`, and drew the chart with `html_preview` and `html_render`, all through `call_mcp_tool`.

The MCP filter treats T3's tool descriptions the same way. `tool_search`'s description loses its sentence listing T3's tool families, which names denied ones, and keeps the rest.

## Claude Code in T3

In **Settings → Providers → Claude**:

- **Binary path:** `%LOCALAPPDATA%\Programs\t3code-trim\t3code-claude-trim\t3code-claude-trim.exe`
- **Launch arguments:** `--trim-deny` followed by the deny list

The wrapper rewrites `appendSystemPrompt` and passes the list on as `--disallowedTools`, so the tools and their instructions go together. It also reads stage 1's `permissions.deny`, `disableWorkflows` and `disableArtifact`, so T3's lines about tools removed there, such as `Workflow` or `ScheduleWakeup`, go too.

## Antigravity in T3

In **Settings → Providers → Antigravity**:

- **Binary path:** `%LOCALAPPDATA%\Programs\t3code-trim\t3code-agy-trim\agy.exe`

with `t3code-agy-trim.json` next to it:

```json
{
  "agent": "antigravity",
  "deny": "orchestration,threads,projects,theme,environment,worktrees,devices,schedule,secrets,pull-requests,issues,ci,attachments,pending,feedback"
}
```

Threads started before the switch keep the agent they started with.

With this config the wrapper:

1. adds `--agent antigravity` and links T3's profile to `~/.gemini/config/agents`;
2. moves T3's MCP server into the profile's `mcp_config.json`, because custom agents ignore servers passed over ACP. The agent then reaches T3's tools through `call_mcp_tool`, which `inheritMcp: true` provides;
3. filters `<t3_code_instructions>` and removes `<pull_request_linking>`, as in [Instructions](#instructions);
4. filters the MCP server so denied tools are neither listed, found by `tool_search` nor callable through `tool_call`. A call to a denied tool gets the error "The T3 tool `<name>` is turned off here." That tool result is the only text the wrapper writes.

The [capture](#antigravity) above, 13,310 prompt tokens for stock T3 and 6,810 for stage 2, was taken before the wrapper stopped writing text. Back then it replaced T3's deferred-tools paragraph with its own sentence, about 75 tokens. Now T3's first sentence of that paragraph stays, about 26 tokens, and the block is about 490 tokens.

### Things to know

- **Updates:** T3 doesn't offer updates while a custom binary path is set. The wrapper runs `agy` from `PATH` when there is one, as T3 does, so `agy update` keeps it current. Only if it falls back to T3's managed runtime: clear the path, update in T3, then set it again.
- **Uninstalling:** clear the binary path and delete `config/mcp_config.json` in the T3 profile (`~/.t3/userdata/providers/antigravity/<hash>/`). Otherwise T3 keeps the wrapper's version of that file.
- **Not checked:** whether `t3_background_wait` and `send_to_user` do anything for Antigravity. They're kept because they are for Claude Code.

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
