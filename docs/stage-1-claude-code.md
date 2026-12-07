# Stage 1: Claude Code

The goal is a Claude Code that carries only the tools and prompt text this workflow uses, whether it runs on its own or inside T3 Code. Some of what's removed is useful in general but never used here.

Everything is in `~/.claude/settings.json`, with no wrapper. Claude Code needs nothing more, because denying a tool removes the tool and the system prompt text about it, while the rest of the prompt stays as Anthropic wrote it. The approach follows [How to kill the bloat in Claude Code's system prompt](https://www.aihero.dev/how-to-kill-the-bloat-in-claude-codes-system-prompt).

Checked with Claude Code 2.1.334.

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
      "Agent(claude-code-guide)",
      "Agent(statusline-setup)",
      "Agent(Plan)",
      "mcp__claude_ai_Notion",
      "mcp__claude_ai_TickTick"
    ]
  },
  "env": {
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
    { "serverName": "claude.ai TickTick" }
  ],
  "enabledPlugins": { "plugin-authoring@builtin": false },
  "syncClaudeAiPlugins": false,
  "syncClaudeAiSkills": false,
  "autoMemoryEnabled": false,
  "attribution": { "commit": "", "pr": "", "sessionUrl": false }
}
```

| Setting | Removes | Why |
| --- | --- | --- |
| `CLAUDE_CODE_USE_POWERSHELL_TOOL=0` and deny `PowerShell` | The PowerShell tool on Windows | Bash (Git Bash) is the shell. Two shell tools means two sets of instructions and a choice the model doesn't need. |
| `CLAUDE_CODE_DISABLE_GIT_INSTRUCTIONS=1` | The built-in commit and pull request instructions and the git status snapshot | The built-in git workflow isn't wanted. |
| `ENABLE_CLAUDEAI_MCP_SERVERS=false` | The connectors from the claude.ai account (Notion, TickTick, Claude Docs) | Not used in Claude Code. `deniedMcpServers` and the two `mcp__claude_ai_*` denies block the same servers in case one setting stops working. |
| `disableWorkflows` | The `Workflow` tool | Multi-agent workflow scripts aren't used. Plain subagents cover parallel work. |
| `disableArtifact` | The `Artifact*` tools | Not used. |
| `disableBundledSkills` | Claude Code's bundled skills from the skill list | Only your own skills are wanted. `~/.claude/skills` links to `~/.agents/skills`, which Antigravity shares. |
| `plugin-authoring@builtin: false` | The built-in plugin for writing plugins | Not used. |
| `syncClaudeAiPlugins`, `syncClaudeAiSkills: false` | Plugins and skills synced from the claude.ai account | Only local ones are wanted. |
| `autoMemoryEnabled: false` | Automatic memory and its instructions | Not used. |
| `attribution` empty | The co-author trailer and the "Generated with Claude Code" line in commits and pull requests | Personal preference. This changes output more than prompt size. |

The other keys in the file (`model`, `theme`, permission mode, thinking summaries, notifications) are personal preferences, not trimming.

## Tools

Claude Code's deny list is a blocklist: a tool added in an update is available until you deny it. So every tool is in one of three lists below. Anything you see in a session that isn't listed here is new.

### Denied

| Tool | What it's for | Why it's denied |
| --- | --- | --- |
| `PowerShell` | A second shell on Windows | Bash covers it. |
| `AskUserQuestion` | Multiple-choice questions in the UI | Questions in plain text are enough. |
| `EnterPlanMode`, `ExitPlanMode` | Plan mode | Not used. |
| `NotebookEdit` | Editing Jupyter notebooks | No notebooks. |
| `CronCreate`, `CronDelete`, `CronList` (`Cron*`) | Recurring prompts inside a session | Not used. |
| `ScheduleWakeup` | The model scheduling its own next turn | Not used. |
| `RemoteTrigger` | Triggering remote agents | Not used. |
| `PushNotification` | Push notifications to your phone | Not used. |
| `SendFeedback` | Sending feedback to Anthropic | Not a working tool. |
| `ReportFindings` | Structured findings for review commands | Not used. |
| `ListAgents` | Listing agents | Not used. |
| `DesignSync` | Claude Design | Not used. |
| `Agent(claude-code-guide)` | Subagent that answers questions about Claude Code | Not used. |
| `Agent(statusline-setup)` | Subagent that configures the status line | Not used. |
| `Agent(Plan)` | Planning subagent | Goes with plan mode. |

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
| `WebSearch`, `WebFetch` | Research. |
| `EnterWorktree`, `ExitWorktree` | Worktree sessions, when asked for. |

### Not reviewed yet

Seen in 2.1.334 and not yet decided:

| Tool | What it's for |
| --- | --- |
| `SendToProject`, `SendToProjectContext` | Used only by the `/send-to-project` command, which posts the session to a Claude Project on claude.ai. |
| Subagent types `claude` and `web-fetch` | A catch-all agent and a page-fetching agent. |

Move each one to Denied or Kept after deciding.

## After an update

1. Start a session and ask Claude to list the names of its tools and subagent types.
2. Compare them with the three lists above.
3. Decide on each new one, deny it in `settings.json` if it goes, and add it to the matching list here.

The T3 wrapper also reads `permissions.deny`, so a tool you deny here loses its mentions in T3's instructions too.
