# Stage 2: T3 Code

T3 Code runs Claude Code and Antigravity as providers and adds its own tools and instructions to both. Stage 2 keeps the stage-1 setup inside T3 and removes the T3 additions that aren't used, through the wrappers in this repository. Nothing in T3 Code or the harnesses is modified.

## What T3 adds

### Claude Code

- **Instructions**, sent as `appendSystemPrompt` in the first message to Claude Code: `<runtime_info>`, `<pull_request_linking>`, the orchestration section, visuals and previews, background waits, `send_to_user`, and in some sessions devices, feedback and the folders of a multi-folder project.
- **Tools** on the `t3-code` MCP server, named `mcp__t3-code__*`. Claude Code defers them behind `ToolSearch`.

Claude Code's own settings still apply inside T3, so stage 1 carries over by itself. The wrapper only has to handle T3's part.

### Antigravity

- **Instructions** in a `<t3_code_instructions>` block at the start of the first prompt, sent again when the mode or tools change: the interaction mode, the shared browser, devices, orchestration, visuals, a paragraph on deferred tools and a terminal fallback for calling T3 tools.
- **`<pull_request_linking>`** as `_meta.antigravity.systemPrompt.append`.
- **Tools** on the `t3-code` MCP server. Only the orchestration tools, `tool_search` and `tool_call` are declared directly; the rest are reached through those two.

Stage 1 doesn't carry over by itself. T3 never passes `--agent` and runs `agy` with a private `GEMINI_HOME` that doesn't contain your agents, so a stock T3 thread uses the built-in agent. The wrapper adds the agent.

## The deny list

The same list for both harnesses:

```
orchestration,threads,projects,theme,environment,worktrees,devices,schedule,secrets,pull-requests,issues,ci,attachments,pending,feedback
```

| Group | Status | Why |
| --- | --- | --- |
| `orchestration` | Denied | Delegating to other providers and models isn't used. Each harness's own subagents cover parallel work. |
| `threads` | Denied | Creating, reading and steering other T3 threads from the agent isn't used. |
| `projects`, `theme`, `environment`, `worktrees` | Denied | T3 settings and administration, done in T3's UI. |
| `devices` | Denied | No iOS or Android simulators. |
| `schedule` | Denied | Not used. |
| `secrets` | Denied | Not used. |
| `pull-requests`, `issues`, `ci` | Denied | T3's PR, issue and CI tools aren't used. |
| `attachments`, `pending` | Denied | Not used. |
| `feedback` | Denied | Feedback to T3 about its tools isn't wanted. |
| `preview` | Kept | The browser shared with the user in T3. |
| `html` | Kept | Charts and visuals shown in the thread. |
| `background-wait` | Kept | Keeps the thread marked as working while the agent waits for a background command. |
| `send-to-user` | Kept | Shows the user something in full mid-turn, such as a draft. |

A T3 tool added in an update belongs to no group until the catalog in `src/t3.rs` is updated, so it isn't removed. The test `every_t3_tool_is_in_a_group` catches tools in the catalog without a group; the catalog itself has to be checked against T3's source (`apps/server/src/mcp/toolkits`).

## Claude Code in T3

In use. In **Settings → Providers → Claude**:

- **Binary path:** `~/.local/bin/t3code-claude-trim.exe`
- **Launch arguments:** `--trim-deny` followed by the deny list

The wrapper rewrites `appendSystemPrompt` and passes the list on as `--disallowedTools`, so the tools and their instructions go together. It also reads stage 1's `permissions.deny`, so T3's lines about tools denied there, such as `Workflow` or `ScheduleWakeup`, are removed too.

## Antigravity in T3

Built and tested, but not switched on yet. The wrapper and its config are in `~/.local/share/t3code-agy-trim`:

```json
{
  "agent": "antigravity",
  "trimDeny": "orchestration,threads,projects,theme,environment,worktrees,devices,schedule,secrets,pull-requests,issues,ci,attachments,pending,feedback"
}
```

To switch it on, set **Settings → Providers → Antigravity → Binary path** to that folder's `agy.exe` and start a new thread.

With this config the wrapper:

1. adds `--agent antigravity` and links T3's profile to `~/.gemini/config/agents`;
2. moves T3's MCP server into the profile's `mcp_config.json`, because custom agents ignore servers passed over ACP. The agent then reaches T3's tools through `call_mcp_tool`, which `inheritMcp: true` provides;
3. filters `<t3_code_instructions>`, from 5,973 to about 2,040 bytes for a thread without devices. The lines about Claude Code's tools go too, since Antigravity doesn't have them, and the deferred-tools paragraph is rewritten to say how to reach the allowed tools through `call_mcp_tool`;
4. removes `<pull_request_linking>`, since pull requests and issues are denied;
5. filters the MCP server so denied tools are neither listed, found by `tool_search` nor callable through `tool_call`.

### Measurements so far

With an earlier, fully custom agent (`excludeDefaultComponents: true`), the first request of a T3 thread dropped from 14,395 to 4,085 prompt tokens. That run checked that the agent created a file at the right absolute path, found `html_preview` through `tool_search`, got nothing back for the denied `t3_thread_launch`, and ran a subagent.

The current `antigravity` agent keeps the stock sections, so expect more than 4,085. It hasn't been measured in T3 yet.

### Things to know

- **Updates:** while a custom binary path is set, T3 doesn't update its managed `agy`. To update, clear the path, update in T3, then set it again.
- **Uninstalling:** clear the binary path and delete `config/mcp_config.json` in the T3 profile (`~/.t3/userdata/providers/antigravity/<hash>/`). Otherwise T3 keeps the wrapper's version of that file.
- **Not checked:** whether `t3_background_wait` and `send_to_user` do anything for Antigravity. They're kept because they are for Claude.
