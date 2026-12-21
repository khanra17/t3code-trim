# Every tool

This page lists every tool Claude Code and Antigravity can have inside T3 Code: what it does, whether it comes from T3 Code or from the agent itself, which group it belongs to, and whether the [recommended setup](../README.md#install) leaves it on.

Checked on 2026-12-21 with T3 Code 0.1.18, Claude Code 2.1.353 and Antigravity 1.6.1.

- [What's on](#whats-on)
- [T3 Code's tools](#t3-codes-tools)
- [Claude Code's own tools](#claude-codes-own-tools)
- [Antigravity's own tools](#antigravitys-own-tools)
- [Third-party MCP servers](#third-party-mcp-servers)

## What's on

| From | Claude Code | Antigravity |
| --- | --- | --- |
| T3 Code | `delegate_task`, `orchestrator_capabilities`, `task_cancel`, `task_status`, `html_preview`, `html_render`, `send_to_user`, `t3_background_wait` | The same eight, plus `tool_search` and `tool_call`, which it needs to reach some of them |
| The agent itself | `Read`, `Edit`, `Write`, `Glob`, `Grep`, `Bash`, `Monitor`, `TaskStop`, `WebSearch`, `WebFetch` (in the `web-fetch` subagent only), `Agent`, `SendMessage`, `Skill`, `ToolSearch` | `read_file`, `edit_file`, `write_file`, `run_command`, `manage_task`, `search_web`, `generate_image`, `invoke_subagent`, `manage_subagents`, `send_message`, `call_mcp_tool`, `list_resources`, `read_resource` |
| Third-party MCP servers | None | None |

Claude Code's subagents are `general-purpose`, `Explore` and `web-fetch`. Antigravity's only subagent is a copy of the agent itself. Both see only your own skills, not the built-in ones.

## T3 Code's tools

T3 Code offers the same 103 tools to both agents. The group names work in the deny and keep lists, and so does a single tool's name. The status is the same for both agents.

| Tool | Group | What it does | Status |
| --- | --- | --- | --- |
| `delegate_task` | `orchestration` | Starts a child agent on a subtask, with any provider or model. It can get its own copy of the code. | On |
| `orchestrator_capabilities` | `orchestration` | Lists the providers, models and options a subtask can use. | On |
| `task_cancel` | `orchestration` | Stops a delegated task and everything it started. | On |
| `task_status` | `orchestration` | Reads a delegated task's state and result. | On |
| `create_threads` | `threads` | Creates new threads in the same checkout. | Off |
| `t3_attachment_discard` | `threads` | Cancels an upload that hasn't been sent. | Off |
| `t3_attachment_prepare_upload` | `threads` | Gets an upload address for a file to send to a thread. | Off |
| `t3_pending_request` | `threads` | Lists, reads and answers the questions waiting in a thread. | Off |
| `t3_queue` | `threads` | Reads, edits, reorders or cancels a thread's queued messages. | Off |
| `t3_submit_output` | `threads` | Returns a turn's result as structured data, when the message asked for that. | Off |
| `t3_thread_configure` | `threads` | Reads or changes a thread's model and options. | Off |
| `t3_thread_force_stop` | `threads` | Kills a run that ignores the normal stop. | Off |
| `t3_thread_group` | `threads` | Puts a thread in a named group, or takes it out. | Off |
| `t3_thread_handoff` | `threads` | Moves the current thread and its code to another machine. | Off |
| `t3_thread_import` | `threads` | Continues a conversation from another T3 machine. | Off |
| `t3_thread_interrupt` | `threads` | Stops a thread's current turn. | Off |
| `t3_thread_launch` | `threads` | Starts a new thread, optionally in its own worktree. | Off |
| `t3_thread_list` | `threads` | Lists threads with their status. | Off |
| `t3_thread_organize` | `threads` | Pins, snoozes, settles or archives a thread, or marks it unread. | Off |
| `t3_thread_read` | `threads` | Reads a thread's messages or full activity. | Off |
| `t3_thread_search` | `threads` | Searches threads by title, branch, pull request, project or message. | Off |
| `t3_thread_send` | `threads` | Sends a message to a thread. | Off |
| `t3_thread_send_attachments` | `threads` | Sends uploaded files to a thread. | Off |
| `t3_thread_transfer` | `threads` | Copies a conversation into a new thread, or merges one back. | Off |
| `t3_thread_update` | `threads` | Renames a thread. | Off |
| `t3_thread_wait` | `threads` | Waits for a thread's run to finish. | Off |
| `t3_project_clone` | `projects` | Clones a Git repository to a folder. | Off |
| `t3_project_create` | `projects` | Adds a folder to T3 as a project, or makes a new one. | Off |
| `t3_project_delete` | `projects` | Removes a project from T3. The folder stays on disk. | Off |
| `t3_project_list` | `projects` | Lists projects. | Off |
| `t3_project_read` | `projects` | Reads one project's folder and saved scripts. | Off |
| `t3_project_update` | `projects` | Changes a project's settings. | Off |
| `t3_worktree_handoff` | `worktrees` | Moves the current thread to a new Git worktree and branch. | Off |
| `t3_worktree_list` | `worktrees` | Lists branches and their folders. | Off |
| `t3_worktree_status` | `worktrees` | Shows which worktree the thread uses. | Off |
| `t3_workflow` | `workflows` | Starts and tracks workflow runs on T3's server. | Off |
| `t3_workflow_stop` | `workflows` | Stops a Claude workflow running in a thread. | Off |
| `ci_logs` | `pull-requests` | Reads the end of the logs of a pull request's failing checks. | Off |
| `ci_rerun` | `pull-requests` | Runs a pull request's failing checks again. | Off |
| `link_pull_request` | `pull-requests` | Shows a pull request and its status beside the thread. | Off |
| `link_pull_requests` | `pull-requests` | Does the same for several at once. | Off |
| `list_thread_pull_requests` | `pull-requests` | Lists the pull requests linked to a thread. | Off |
| `pull_request_create` | `pull-requests` | Pushes the branch and opens a pull request. | Off |
| `pull_request_list` | `pull-requests` | Lists the repository's pull requests. | Off |
| `pull_request_merge` | `pull-requests` | Merges a pull request. | Off |
| `pull_request_read` | `pull-requests` | Reads a pull request's state and check results. | Off |
| `pull_request_respond` | `pull-requests` | Replies to a review comment, or resolves or reopens it. | Off |
| `pull_request_review` | `pull-requests` | Submits a review: approve, request changes or comment. | Off |
| `pull_request_update` | `pull-requests` | Edits a pull request's title, text, labels or reviewers, or closes or reopens it. | Off |
| `read_pull_request_guide` | `pull-requests` | Reads the saved guided tour of a pull request. | Off |
| `unlink_pull_request` | `pull-requests` | Removes one pull request from beside the thread. | Off |
| `unlink_pull_requests` | `pull-requests` | Removes all linked pull requests in a given state. | Off |
| `unwatch_pull_request` | `pull-requests` | Stops watching a pull request. | Off |
| `watch_pull_request` | `pull-requests` | Wakes the agent when a pull request gets comments, failed checks, conflicts or a merge. | Off |
| `write_pull_request_guides` | `pull-requests` | Writes guided tours of pull requests. | Off |
| `comment_on_issue` | `issues` | Posts a comment on an issue. | Off |
| `create_issue` | `issues` | Files an issue in the project's tracker. | Off |
| `link_issue` | `issues` | Shows an issue beside the thread. | Off |
| `list_issues` | `issues` | Lists the issues in a project's tracker. | Off |
| `list_thread_issues` | `issues` | Lists the issues linked to a thread. | Off |
| `read_issue` | `issues` | Reads an issue with its comments and linked pull requests. | Off |
| `set_issue_state` | `issues` | Moves an issue to another state, such as closed. | Off |
| `unlink_issue` | `issues` | Removes an issue from beside the thread. | Off |
| `preview_act` | `preview` | Clicks, types, hovers, drags, selects or uploads in T3's browser. | Off |
| `preview_dialog` | `preview` | Answers a dialog on the page. | Off |
| `preview_evaluate` | `preview` | Runs JavaScript in the page. | Off |
| `preview_navigate` | `preview` | Sends the tab to a website or your dev server. | Off |
| `preview_open` | `preview` | Opens a browser tab in the thread. | Off |
| `preview_recording_start` | `preview` | Starts recording the tab. | Off |
| `preview_recording_stop` | `preview` | Stops the recording and returns the file. | Off |
| `preview_resize` | `preview` | Changes the page size, for example to a phone's. | Off |
| `preview_set_appearance` | `preview` | Switches the page between dark and light mode. | Off |
| `preview_snapshot` | `preview` | Reads the page's contents. | Off |
| `preview_status` | `preview` | Reports which tabs are open and their state. | Off |
| `preview_wait_for` | `preview` | Waits until some text, element or address appears. | Off |
| `t3_preview_close` | `preview` | Closes a T3 browser tab. | Off |
| `t3_preview_list` | `preview` | Lists the thread's browser tabs. | Off |
| `device_close` | `devices` | Removes a device from the thread's Device panel. It can also shut it down. | Off |
| `device_list` | `devices` | Lists the iOS simulators and Android emulators you can use. | Off |
| `device_open` | `devices` | Starts a simulator or emulator and shows it in the Device panel. | Off |
| `device_screenshot` | `devices` | Takes a picture of the device's screen. | Off |
| `html_preview` | `html` | Renders HTML privately and returns a picture and any errors, so the agent can check it. | On |
| `html_render` | `html` | Shows that HTML in the thread, for example a chart. | On |
| `send_to_user` | `send-to-user` | Shows you a full message while the agent is still working. | On |
| `t3_background_wait` | `background-wait` | Keeps the thread marked as working while a background command runs. | On |
| `delete_scheduled_task` | `schedule` | Deletes a scheduled task. | Off |
| `list_scheduled_tasks` | `schedule` | Lists scheduled tasks. | Off |
| `run_scheduled_task_now` | `schedule` | Runs a scheduled task immediately. | Off |
| `schedule_task` | `schedule` | Creates, changes or pauses a task that runs on a schedule. | Off |
| `request_secret` | `secrets` | Asks you for a password or token in a private card, so it stays out of the chat. | Off |
| `t3_environment_link` | `environment` | Asks you to link another of your machines. | Off |
| `t3_environment_links` | `environment` | Lists linked machines and whether they respond. | Off |
| `t3_environment_preferences_update` | `environment` | Changes a machine's T3 preferences. | Off |
| `t3_environment_read` | `environment` | Reads a machine's identity, preferences and load. | Off |
| `t3_environment_unlink` | `environment` | Removes a linked machine. | Off |
| `t3_mcp_server_update` | `mcp-servers` | Adds, changes or removes an MCP server that T3 gives agents. | Off |
| `t3_mcp_servers_read` | `mcp-servers` | Lists those servers. | Off |
| `t3_theme_read` | `theme` | Reads T3's themes and sidebar layout. | Off |
| `t3_theme_set` | `theme` | Changes how T3 itself looks. | Off |
| `t3_widget_delete` | `widgets` | Deletes a widget on your phone's Home Screen. | Off |
| `t3_widget_list` | `widgets` | Lists those widgets. | Off |
| `t3_widget_set` | `widgets` | Creates or updates one. | Off |
| `t3_feedback` | `feedback` | Sends feedback to the T3 team. | Off |

Antigravity gets two more from T3 Code. They're in no group, and stay on as long as there's a tool to reach through them.

| Tool | What it does | Status |
| --- | --- | --- |
| `tool_search` | Finds the T3 tools that Antigravity isn't given directly. | On |
| `tool_call` | Runs one of those tools. | On |

## Claude Code's own tools

These come from Claude Code, with or without T3 Code, so they aren't in any of T3's groups. The kind only sorts them. [Stage 1](stage-1-claude-code.md) turns off the unused ones in `~/.claude/settings.json`. To turn one off in T3 Code only, add its name to the deny list.

| Tool | Kind | What it does | Status |
| --- | --- | --- | --- |
| `Read` | Files | Reads files, images and PDFs. | On |
| `Edit` | Files | Replaces exact text in a file. | On |
| `Write` | Files | Creates or overwrites a file. | On |
| `Glob` | Files | Finds files by name. | On |
| `Grep` | Files | Searches inside files. | On |
| `NotebookEdit` | Files | Edits Jupyter notebook cells. | Off: `permissions.deny` |
| `Bash` | Shell | Runs shell commands. | On |
| `Monitor` | Shell | Watches a running script and reports new output. | On |
| `TaskStop` | Shell | Stops a background command or subagent. | On |
| `PowerShell` | Shell | Runs PowerShell commands. | Off: `permissions.deny` and `CLAUDE_CODE_USE_POWERSHELL_TOOL=0` |
| `WebSearch` | Web | Searches the web. | On |
| `WebFetch` | Web | Reads a web page. Only the `web-fetch` subagent has it. | On |
| `Agent` | Subagents | Starts a Claude subagent: `general-purpose`, `Explore` or `web-fetch`. | On |
| `SendMessage` | Subagents | Continues a subagent that already ran. | On |
| `ListAgents` | Subagents | Lists agents and sessions Claude can message. | Off: `permissions.deny` |
| `Workflow` | Subagents | Runs scripts that coordinate many agents. | Off: `disableWorkflows` |
| `advisor` | Subagents | Asks a second model for advice. | Off: `CLAUDE_CODE_DISABLE_ADVISOR_TOOL=1` |
| `Skill` | Tools and skills | Loads one of your skills. | On |
| `ToolSearch` | Tools and skills | Loads tools that are listed by name only, including most of T3's. | On |
| `ListMcpResourcesTool` | MCP | Lists the data MCP servers offer. | Absent: only comes with a server that offers resources |
| `ReadMcpResourceTool` | MCP | Reads one such resource. | Absent: only comes with a server that offers resources |
| `ReadMcpResourceDirTool` | MCP | Lists a folder of resources. | Absent: only comes with a server that offers resources |
| `AskUserQuestion` | Questions and plans | Asks you multiple-choice questions. | Off: `permissions.deny` |
| `EnterPlanMode` | Questions and plans | Switches to planning before coding. | Off: `permissions.deny` |
| `ExitPlanMode` | Questions and plans | Presents the plan for your approval. | Off: `permissions.deny` |
| `EnterWorktree` | Worktrees | Moves the session into a separate Git worktree. | Off: `permissions.deny` |
| `ExitWorktree` | Worktrees | Returns from that worktree. | Off: `permissions.deny` |
| `CronCreate` | Scheduling | Schedules a prompt within the session. | Off: `permissions.deny` |
| `CronDelete` | Scheduling | Cancels a scheduled prompt. | Off: `permissions.deny` |
| `CronList` | Scheduling | Lists scheduled prompts. | Off: `permissions.deny` |
| `ScheduleWakeup` | Scheduling | Lets Claude schedule its own next turn. | Off: `permissions.deny` |
| `RemoteTrigger` | Scheduling | Manages scheduled tasks in Claude's cloud. | Off: `permissions.deny` |
| `PushNotification` | claude.ai | Sends a notification to your desktop or phone. | Off: `permissions.deny` |
| `list_events` | claude.ai | Reads your Claude cloud sessions. | Off: `permissions.deny` |
| `DesignSync` | claude.ai | Works with Claude Design. | Off: `permissions.deny` |
| `SavePlugin` | claude.ai | Saves a plugin to your claude.ai account. | Off: `permissions.deny` |
| `SendToProject` | claude.ai | Posts the session to a claude.ai project. | Off: `permissions.deny` |
| `SendToProjectContext` | claude.ai | Supports that command. | Off: `permissions.deny` |
| `SendFeedback` | claude.ai | Sends feedback to Anthropic. | Off: `permissions.deny` |
| `ReportFindings` | claude.ai | Returns code review findings as a structured list. | Off: `permissions.deny` |

Claude Code also sends `DeferredToolPlaceholder`, an internal entry of about 50 tokens that does nothing by itself. No setting removes it.

### Artifact tools

An artifact is a page published on claude.ai. Claude Code has a built-in MCP server, `claude-artifacts`, with 42 tools for them. `disableArtifact` turns off all of them.

| Tool | What it does |
| --- | --- |
| `copy_asset` | Copies images or other assets between artifacts. |
| `copy_file` | Copies published files between artifacts. |
| `create_from_type` | Creates an artifact from a template. |
| `db_get` | Reads one document from an artifact's database. |
| `db_list` | Lists the documents in a collection. |
| `db_profiles` | Shows the names behind user ids. |
| `db_query` | Finds documents by filter. |
| `db_rules_get` | Reads the database's access rules. |
| `db_str_replace` | Replaces text inside a document. |
| `db_usage` | Shows how full the database is. |
| `db_whoami` | Shows your id and role in the database. |
| `db_write` | Writes documents. |
| `db_write_files` | Writes documents from local files. |
| `declare_capabilities` | Sets what the page may use, such as uploads. |
| `delete_artifact` | Permanently deletes an artifact. |
| `delete_asset` | Deletes one asset. |
| `describe_capabilities` | Explains what a page can do beyond static HTML. |
| `describe_type` | Describes one template. |
| `edit_version` | Publishes an edited version. |
| `get_artifact` | Reads an artifact's details without its content. |
| `guide` | Gives instructions before Claude makes a deck, document or design. |
| `list_artifacts` | Lists artifacts you can open. |
| `list_assets` | Lists an artifact's assets. |
| `list_files` | Lists an artifact's files. |
| `list_types` | Lists templates. |
| `pin_artifact` | Pins an artifact to your sidebar. |
| `publish_files` | Publishes from files on disk. |
| `publish_version` | Publishes a new artifact or version. |
| `read_all_comments` | Reads comments that were held back, after asking you. |
| `read_artifact` | Reads an artifact's content. |
| `read_asset` | Reads one asset. |
| `read_comments` | Reads comment threads. |
| `read_declaration` | Reads what a page is allowed to use. |
| `read_file` | Reads a published file. |
| `read_shared_artifact` | Reads a restricted shared artifact, after asking you. |
| `reply_comment` | Replies to a comment. |
| `reply_shared_comment` | Replies to a comment thread that was sent to Claude. |
| `resolve_comment` | Marks a comment thread as resolved. |
| `unpin_artifact` | Removes a pin. |
| `unwatch` | Stops watching for comments. |
| `upload_asset` | Uploads local files as assets. |
| `watch` | Wakes Claude when you send it a comment. |

## Antigravity's own tools

These come from Antigravity, so they aren't in any of T3's groups either. The [custom agent](stage-1-antigravity.md#the-agent) has a list of the tools it may use, and the ones that are off aren't on that list.

| Tool | Kind | What it does | Status |
| --- | --- | --- | --- |
| `read_file` | Files | Reads text, images, documents, audio and video. | On |
| `edit_file` | Files | Replaces text in a file. | On |
| `write_file` | Files | Creates or adds to a file. | On |
| `run_command` | Shell | Runs shell commands. | On |
| `manage_task` | Shell | Checks, answers or stops background commands. | On |
| `search_web` | Web | Searches the web. | On |
| `generate_image` | Images | Creates images. | On |
| `invoke_subagent` | Subagents | Starts a copy of the agent in the background. | On |
| `manage_subagents` | Subagents | Lists or stops subagents. | On |
| `send_message` | Subagents | Messages another agent. | On |
| `call_mcp_tool` | MCP | Runs a tool from an MCP server. Every T3 tool is called through it. | On |
| `list_resources` | MCP | Lists the data an MCP server offers. | On |
| `read_resource` | MCP | Reads that data. | On |
| `define_subagent` | Subagents | Creates a new kind of subagent mid-conversation. | Off |
| `run_workflow` | Subagents | Runs a Python script that coordinates many agents. | Off |
| `swarm` | Subagents | Runs a team of agents on a shared board. | Off |
| `schedule` | Scheduling | Sets timers and recurring jobs. | Off |
| `ask_question` | Questions and status | Asks you multiple-choice questions. | Off |
| `update_steps` | Questions and status | Shows a live checklist. | Off |
| `update_focus` | Questions and status | Sets the one-line status text. Desktop app only. | Off |
| `search_marketplace` | Plugins | Searches for plugins. Desktop app only. | Off |
| `list_plugin_accounts` | Plugins | Shows which plugin accounts are signed in. Desktop app only. | Off |

`call_mcp_tool`, `list_resources` and `read_resource` aren't on the agent's list. Antigravity adds them whenever an MCP server is on, and in T3 Code that is T3's own.

## Third-party MCP servers

These are the servers you set up in Claude Code or Antigravity yourself. They and their tools have one group, `third-party`, which is off. [Stage 2](stage-2-t3-code.md#third-party-mcp-servers) explains how a server is kept from starting, and how to keep one on.
