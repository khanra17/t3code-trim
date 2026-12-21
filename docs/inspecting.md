# Inspecting what a harness sends

How the numbers and lists in the stage docs were measured, so you can measure them again after an update. You need Node 18 or later; [`tools/inspect.mjs`](../tools/inspect.mjs) has no dependencies.

The method: point the harness at a local proxy, send one short prompt, and read the saved request. The proxy saves each request body and response, never the headers, so your credentials aren't saved. The bodies still hold your system prompt, paths, username and project, so keep captures out of git and delete them when you're done.

| Command | Does |
| --- | --- |
| `proxy <port> <upstream> <dir>` | Forwards to `<upstream>` and saves each POST as `NNNN_<path>.req.json` and `.res.txt` in `<dir>`. It prints one line per request; the main request is the one with tools. |
| `acp <agy> <workdir> <prompt> [args]` | A minimal ACP client, as T3 Code uses: one session, one prompt, tool permissions refused. Prints the conversation id. |
| `show <req.json>` | Prompt tokens counted by the API, system prompt sections, tools by size, Claude Code's deferred tools, subagent types and skills, message paragraphs. Sizes are estimated at 4 characters per token. |
| `show <req.json> --system`, `--tools`, `--messages` | Prints that part in full. |
| `diff <before> <after>` | What was removed, kept, changed in size or added, for each of the above. |

Use the same model and prompt for every capture, for example `Reply with just the word: ok` in a small git repository.

## Claude Code

```sh
node tools/inspect.mjs proxy 8788 https://api.anthropic.com cap/claude
```

In another terminal, from the test folder:

```sh
# Vanilla: --setting-sources "" ignores user, project and local settings, including ~/.claude.
ANTHROPIC_BASE_URL=http://127.0.0.1:8788 claude -p --setting-sources "" --no-session-persistence --model sonnet "Reply with just the word: ok"

# Stage 1: your settings.
ANTHROPIC_BASE_URL=http://127.0.0.1:8788 claude -p --no-session-persistence --model sonnet "Reply with just the word: ok"

node tools/inspect.mjs diff cap/claude/<vanilla>.req.json cap/claude/<stage-1>.req.json
```

- `--no-session-persistence` leaves no session behind.
- To see what one setting removes, put only that setting in a file and add `--settings <file>` to the vanilla command.
- `AskUserQuestion`, `EnterPlanMode`, `ExitPlanMode`, `PowerShell`, `SendFeedback` and `SendToProject` never appeared in a `-p` (print mode) capture, vanilla included. To look for them, run `claude` with the same variable and send the prompt by hand.
- Claude Code puts the deferred tools, subagent types and skills in a message, not in the system prompt or tool list. `show` and `diff` read them from there.

## Antigravity

`agy acp` takes the API address as `--cloud_code_endpoint`. The interactive CLI and the desktop app don't, so captures go through ACP.

```sh
node tools/inspect.mjs proxy 8789 https://daily-cloudcode-pa.googleapis.com cap/agy
```

In another terminal:

```sh
# Built-in agent
node tools/inspect.mjs acp agy . "Reply with just the word: ok" --cloud_code_endpoint http://127.0.0.1:8789

# Stage 1
node tools/inspect.mjs acp agy . "Reply with just the word: ok" --cloud_code_endpoint http://127.0.0.1:8789 --agent antigravity

node tools/inspect.mjs diff cap/agy/<built-in>.req.json cap/agy/<stage-1>.req.json
```

- The main request is a `streamGenerateContent` whose `requestType` is `agent` (built-in) or `custom_agent`. The small `checkpoint` request after it is a summary by a smaller model.
- Each run is saved as a real conversation. To delete it, run `agy conversations clean --yes <id>` with the id the client printed, then delete what that leaves in `~/.gemini/antigravity-cli`: `brain/<id>`, and the `implicit/*.pb` and `log/acp-server-*.log` files the run created.
- The desktop app builds its prompt from the same agent file and sections, plus the desktop-only tools and sections listed in [stage 1](stage-1-antigravity.md). The tool can't capture it.

## Stage 2: what T3 Code sends

Run the same proxies, then let T3 Code start the harness through its wrapper with one extra setting. Start a new thread and send the test prompt. To capture stock T3 Code for comparison, also turn the wrapper's trimming off; the capture setting still applies.

| Harness | Capture setting | Stock T3 Code |
| --- | --- | --- |
| Claude Code | Add `--settings C:/path/capture.json` to the launch arguments, with `{"env": {"ANTHROPIC_BASE_URL": "http://127.0.0.1:8788"}}` in that file | Also add `--trim-disable` |
| Antigravity | Add `"acpArgs": ["--cloud_code_endpoint", "http://127.0.0.1:8789"]` to `t3code-agy-trim.json` | Also add `"disable": true` |

Compare the captures with `diff`:

- stock T3 Code against stage 1 shows what T3 adds. Claude Code reads your settings inside T3 too, so its stock capture is stage 1 plus T3. Stock T3 runs Antigravity's built-in agent, so compare that one with the built-in capture;
- stock against trimmed shows what the wrapper removes.

If the wrapper has run with `agent` before, T3's profile keeps the wrapper's `mcp_config.json`, and a stock capture would include its `t3-code` entry. Delete `config/mcp_config.json` in the profile (`~/.t3/userdata/providers/antigravity/<hash>/`) before the stock capture.

Remove the capture setting afterwards, and delete the test threads in T3 Code.

The wrappers also log what they remove without a proxy: `--trim-log <file>` for Claude Code and `"log": "<file>"` for Antigravity. `--trim-preview <file>` shows how a saved block of T3's instructions would be filtered.

Both capture settings were checked by running the wrappers by hand the way T3 Code starts them, not yet from T3 Code itself.

## After a T3 Code update

[`tools/t3-source.mjs`](../tools/t3-source.mjs) reads the installed app's own code. It changes nothing in T3 and needs no capture.

| Command | Does |
| --- | --- |
| `tools [server.asar]` | Lists T3 tools missing from `src/t3.rs`, and ones T3 no longer has. Exits with 1 when any are missing. |
| `fixtures [server.asar]` | Rewrites `tests/fixtures` with the text T3 now sends, for both harnesses, with and without the optional sections. |

On Windows it finds T3 by itself; elsewhere, give the path to `server.asar` in the app's resources folder.

1. Run `tools`. Add new tools to `TOOLS` in `src/t3.rs`, to the group of its feature, and to [Every tool](tools.md). Tests fail for a tool that is in no group or in two, or isn't in that list.
2. Run `fixtures` and read `git diff tests/fixtures`: that is what T3 changed in its instructions.
3. Push. The tests in `src/filter.rs`, `src/bin/t3code-claude-trim/main.rs` and `src/bin/t3code-agy-trim/acp.rs` run the filter on the new text.
4. Compare the result with [stage 2](stage-2-t3-code.md): `t3code-claude-trim --trim-deny … --trim-preview tests/fixtures/t3-append.txt`, and `agy --trim-preview tests/fixtures/t3-acp-instructions.txt` for Antigravity.
