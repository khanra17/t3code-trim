# Stage 1: Claude Code

The goal is a Claude Code that carries only the tools and prompt text this workflow uses, whether it runs on its own or inside T3 Code. Some of what's removed is useful in general but never used here.

Everything is in `~/.claude/settings.json`, with no wrapper. Claude Code needs nothing more: denying a tool removes the tool and the prompt text about it, and the rest of the prompt stays as Anthropic wrote it. The approach follows [How to kill the bloat in Claude Code's system prompt](https://www.aihero.dev/how-to-kill-the-bloat-in-claude-codes-system-prompt).

The tool lists were last checked with Claude Code 2.1.353 (2026-12-21). The token counts are from 2.1.334 on Windows, measured as in [Inspecting](inspecting.md): print mode, Sonnet 5.5, a small git repository, the prompt `Reply with just the word: ok`.

| | Vanilla | Stage 1 |
| --- | --- | --- |
| Prompt tokens, counted by the API | 30,611 | 9,768 |

## Settings

The parts of `settings.json` that trim:

```json
{
  "permissions": {
    "deny": [
      "PowerShell",
      "SendFeedback",
      "ScheduleWakeup",
      "ReportFindings",
      "ListAgents",
      "NotebookEdit",
      "Cron*",
      "RemoteTrigger",
      "PushNotification",
      "DesignSync",
      "EnterPlanMode",
      "ExitPlanMode",
      "AskUserQuestion",
      "EnterWorktree",
      "ExitWorktree",
      "SavePlugin",
      "SendToProject",
      "SendToProjectContext",
      "Agent(claude-code-guide)",
      "Agent(statusline-setup)",
      "Agent(Plan)",
      "Agent(claude)",
      "mcp__claude-code-remote",
      "mcp__claude_ai_Notion",
      "mcp__claude_ai_TickTick"
    ]
  },
  "env": {
    "CLAUDE_CODE_DISABLE_ADVISOR_TOOL": "1",
    "CLAUDE_CODE_USE_POWERSHELL_TOOL": "0",
    "CLAUDE_CODE_DISABLE_GIT_INSTRUCTIONS": "1",
    "ENABLE_CLAUDEAI_MCP_SERVERS": "false"
  },
  "disableWorkflows": true,
  "disableArtifact": true,
  "disableBundledSkills": true,
  "deniedMcpServers": [
    { "serverName": "claude.ai Claude Docs" },
    { "serverName": "claude.ai Notion" },
    { "serverName": "claude.ai TickTick" },
    { "serverName": "windows" },
    { "serverName": "user-browser" }
  ],
  "enabledPlugins": { "plugin-authoring@builtin": false },
  "syncClaudeAiPlugins": false,
  "syncClaudeAiSkills": false,
  "autoMemoryEnabled": false,
  "attribution": { "commit": "", "pr": "", "sessionUrl": false }
}
```

The other keys in the file (`model`, `theme`, permission mode, thinking summaries, notifications) are preferences, not trimming.

## What each setting removes

"Seen" means the capture showed it go. A setting whose effect a print-mode capture can't show is kept on the strength of its documentation.

| Setting | Removes | Seen | Why |
| --- | --- | --- | --- |
| `permissions.deny` | The tools and subagent types in [Denied](#denied) | Yes, except the ones that don't appear in print mode | See each tool's reason. |
| `disableArtifact` | The built-in `claude-artifacts` MCP server (42 tools in 2.1.353). In 2.1.334, `Artifact` (about 9,600 tokens), `ArtifactComments`, `ArtifactData`, the `Scratchpad directory` line in the environment message (about 210 tokens), and the paragraph on editing published artifacts in `# Context management` (about 240 tokens) | Yes | Artifacts aren't used. |
| `disableBundledSkills` | 16 of the 17 bundled skills in the skills list, about 2,100 tokens together | Yes, in a run with only this setting | Only your own skills are wanted. `~/.claude/skills` links to `~/.agents/skills`, which Antigravity shares. |
| `enabledPlugins`: `plugin-authoring@builtin: false` | The `plugin-authoring` skill | Yes | Plugins aren't written here. |
| `autoMemoryEnabled: false` | The `# Memory` section, about 630 tokens | Yes | Automatic memory isn't used. |
| `disableWorkflows` | The `Workflow` tool | No; not in a print-mode capture | Multi-agent workflow scripts aren't used. Plain subagents cover parallel work. |
| `CLAUDE_CODE_USE_POWERSHELL_TOOL=0` | The `PowerShell` tool on Windows | No; not in a print-mode capture | Bash (Git Bash) is the shell. Two shell tools mean two sets of instructions and a choice the model doesn't need. Also denied, in case the variable stops working. |
| `CLAUDE_CODE_DISABLE_GIT_INSTRUCTIONS=1` | The built-in commit and pull request instructions and the git status snapshot | No; vanilla had none of these either, even in a git repository | The built-in git workflow isn't wanted. |
| `ENABLE_CLAUDEAI_MCP_SERVERS=false`, `deniedMcpServers`, `mcp__claude_ai_*` denies | The claude.ai connectors (Notion, TickTick, Claude Docs) | No; no connector appeared in print mode | Not used in Claude Code. Three settings block the same servers in case one stops working. |
| `deniedMcpServers`: `windows`, `user-browser` | Two user MCP servers, about 48 tools: control of the Windows desktop, and of the user's own browser | Yes | Only needed now and then. Their entries stay in `~/.claude.json`, but Claude Code doesn't start them, so neither the prompt nor the tool list mentions them. To use one, delete its line from `deniedMcpServers` and start a new session. |
| `syncClaudeAiPlugins`, `syncClaudeAiSkills: false` | Plugins and skills synced from the claude.ai account | No | Only local ones are wanted. |
| `attribution` empty | The co-author trailer and the "Generated with Claude Code" line | Output, not prompt | Preference. |

## Vanilla and stage 1, item by item

Every name below is copied from the captures. Sizes are estimated at 4 characters per token.

### Tools sent with their full definitions

| Status | Tools |
| --- | --- |
| Removed | `Artifact` (9,585), `ScheduleWakeup` (1,158), `ReportFindings` (605), `ListAgents` (491) |
| Kept | `Agent`, `Bash`, `Edit`, `Glob`, `Grep`, `Read`, `Skill`, `ToolSearch`, `Write`, `DeferredToolPlaceholder` |

### Deferred tools, listed by name until loaded with `ToolSearch`

| Status | Tools |
| --- | --- |
| Removed | `ArtifactComments`, `ArtifactData`, `CronCreate`, `CronDelete`, `CronList`, `DesignSync`, `EnterWorktree`, `ExitWorktree`, `NotebookEdit`, `PushNotification`, `RemoteTrigger` |
| Kept | `Monitor`, `SendMessage`, `TaskStop`, `WebFetch`, `WebSearch` |

MCP tools, T3's among them, are deferred too and join this list when a server is connected.

### Subagent types

| Status | Types |
| --- | --- |
| Removed | `claude`, `claude-code-guide`, `Plan`, `statusline-setup` |
| Kept | `Explore`, `general-purpose` |

### Skills

| Status | Skills |
| --- | --- |
| Removed by `disableBundledSkills` | `dataviz`, `artifact-design`, `artifact-diagramming`, `artifact-capabilities`, `update-config`, `keybindings-help`, `code-review`, `simplify`, `fewer-permission-prompts`, `claude-approvals`, `loop`, `schedule`, `claude-api`, `run`, `init`, `security-review` |
| Removed by `enabledPlugins` | `plugin-authoring` |
| Added | Your own, from `~/.claude/skills`; at the time `unslop` |

### System prompt

| Section | Topics | Status |
| --- | --- | --- |
| Opening | Who the agent is; security testing policy | Kept |
| `# Harness` | Output is markdown; permission mode and denied calls; system reminders; pasted content; prefer dedicated tools; `file:line` references; they/them pronouns; confirm risky actions; privacy | Kept |
| `# Session-specific guidance` | `/<skill-name>` invokes a skill | Kept |
| `# Memory` | Saving and recalling file-based memories | Removed |
| `# Environment` | Current Claude model ids; where Claude Code runs; fast mode | Kept |
| `# Context management` | Long conversations are summarized; act when you have enough information | Kept |
| `# Context management` | Editing a published artifact with `edits` | Removed |

### Messages

Claude Code sends the rest as messages before your prompt:

| Message | Topics | Status |
| --- | --- | --- |
| Environment | Working directory, git repository, platform, shell, OS version; downloads are untrusted; `curl --form-string` | Kept |
| Environment | `Scratchpad directory` | Removed |
| Context | Your account's email address, as a system reminder | Kept; no setting found |
| Model | The model's name and id | Kept |
| Deferred tools, subagent types, skills | The lists above | Shortened |
| Date | Today's date | Kept |

## Tools

Claude Code's deny list is a blocklist: a tool added in an update is available until you deny it. So every known tool is in one of the three lists below, and anything a capture shows that isn't listed here is new.

### Denied

| Tool | What it's for | Why it's denied |
| --- | --- | --- |
| `PowerShell` | A second shell on Windows | Bash covers it. |
| `AskUserQuestion` | Multiple-choice questions in the UI | Questions in plain text are enough. |
| `EnterPlanMode`, `ExitPlanMode` | Plan mode | Not used. |
| `Workflow` | Multi-agent workflow scripts | Removed by `disableWorkflows`. Subagents cover parallel work. |
| `Artifact`, `ArtifactComments`, `ArtifactData` | Publishing pages to claude.ai | Removed by `disableArtifact`. Not used. |
| `NotebookEdit` | Editing Jupyter notebooks | No notebooks. |
| `CronCreate`, `CronDelete`, `CronList` (`Cron*`) | Recurring prompts inside a session | Not used. |
| `ScheduleWakeup` | The model scheduling its own next turn | Not used. |
| `RemoteTrigger` | Triggering remote agents | Not used. |
| `PushNotification` | Push notifications to your phone | Not used. |
| `SendFeedback` | Sending feedback to Anthropic | Not a working tool. |
| `ReportFindings` | Structured findings for review commands | Not used. |
| `ListAgents` | Listing agents | Not used. |
| `DesignSync` | Claude Design | Not used. |
| `EnterWorktree`, `ExitWorktree` | Moving the session into its own git worktree and back | Not used. A subagent can still get its own worktree. |
| `advisor` | Asking a second model for advice | Not used. Removed by `CLAUDE_CODE_DISABLE_ADVISOR_TOOL=1`; the deny list doesn't reach it. |
| `SavePlugin` | Saving a plugin to the claude.ai account | Plugins aren't used. |
| `SendToProject`, `SendToProjectContext` | The `/send-to-project` command, which posts the session to a Claude Project on claude.ai | Not used. |
| `mcp__claude-code-remote` | Reading your cloud sessions (`list_events`). A server built into Claude Code, so `deniedMcpServers` isn't needed | Cloud sessions aren't used. Its line in the deferred tools list goes too. |
| `Agent(claude-code-guide)` | Subagent that answers questions about Claude Code | Not used. |
| `Agent(statusline-setup)` | Subagent that configures the status line | Not used. |
| `Agent(Plan)` | Planning subagent | Goes with plan mode. |
| `Agent(claude)` | Catch-all subagent | `general-purpose` does the same. |

`Agent(...)` rules remove one subagent type and keep the `Agent` tool.

### Kept on purpose

| Tool | Why it's kept |
| --- | --- |
| `Read`, `Edit`, `Write`, `Glob`, `Grep`, `Bash` | Core file and shell work. |
| `Agent` with `general-purpose` and `Explore` | Subagents for parallel or isolated work. |
| `SendMessage` | Continues a subagent that already ran. |
| `Monitor`, `TaskStop` | Watch and stop background commands. |
| `Skill` | Your skills. |
| `ToolSearch` | Loads deferred tools, which include every MCP tool, T3's among them. Without it those tools are unreachable. |
| `WebSearch`, `WebFetch` | Research. In 2.1.353 both use Haiku: a `WebSearch` call is one Haiku request with Anthropic's own search tool, and pages are fetched by the `web-fetch` subagent, which runs on Haiku. |

### Not reviewed yet

Present in 2.1.353 and not yet decided:

| Item | What it's for |
| --- | --- |
| Subagent type `web-fetch` | Fetches pages for a session that has no `WebFetch` tool of its own. Seen only in interactive sessions. |
| `DeferredToolPlaceholder` | About 50 tokens, in both captures. No setting found for it. |
| The paragraph on `/code-review ultra` in `# Session-specific guidance` | About 165 tokens. Anthropic switches it on from its servers. `Skill(code-review)` denies, `skillOverrides`, `disableRemoteControl` and `disableClaudeAiConnectors` don't remove it. |

Move each one to Denied or Kept after deciding.

## After an update

1. Capture vanilla and stage 1 as in [Inspecting](inspecting.md), and `diff` them.
2. Compare every list with this page. Anything not on it is new.
3. Decide on each new item, deny it in `settings.json` if it goes, and add it to the matching list here.

The T3 wrapper also reads `permissions.deny`, so a tool you deny here loses its mentions in T3's instructions too.
