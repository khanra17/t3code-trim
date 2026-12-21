#!/usr/bin/env node
// Reads T3 Code's tools and instructions from the installed app, to check this
// repository against a T3 update. No dependencies; nothing in T3 is changed.
// See docs/inspecting.md.
//
//   node tools/t3-source.mjs tools [server.asar]      compare T3's tools with src/t3.rs
//   node tools/t3-source.mjs fixtures [server.asar]   rewrite tests/fixtures from T3's text

import fs from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";

const repo = path.dirname(path.dirname(fileURLToPath(import.meta.url)));
const die = (message) => (console.error(message), process.exit(2));

/** The .mjs files in an asar archive, by file name. */
function readModules(file) {
  if (!file || !fs.existsSync(file)) die(`T3 Code's server.asar not found${file ? ` at ${file}` : ""}; give its path as the last argument`);
  const archive = fs.readFileSync(file);
  // An asar starts with two length-prefixed blocks: the header's size, then the header as JSON.
  const header = JSON.parse(archive.subarray(16, 16 + archive.readUInt32LE(12)));
  const base = 8 + archive.readUInt32LE(4);
  const modules = new Map();
  (function walk(dir) {
    for (const [name, entry] of Object.entries(dir.files)) {
      if (name === "node_modules") continue;
      if (entry.files) walk(entry);
      else if (name.endsWith(".mjs") && !entry.unpacked && !entry.link) {
        const start = base + Number(entry.offset);
        modules.set(name, archive.toString("utf8", start, start + entry.size));
      }
    }
  })(header);
  return modules;
}

function find(modules, what, test) {
  for (const [name, source] of modules) if (test(name, source)) return source;
  return die(`T3's ${what} not found; T3 has changed how it's built, so update tools/t3-source.mjs`);
}

/** T3's tools: the names in the table of titles T3 shows for its own tool calls, minus the retired ones it keeps there for old threads. */
function toolNames(modules) {
  const table = find(modules, "tool table", (_, s) => s.includes("t3-code-direct") && s.includes("orchestrator_capabilities:"));
  const names = [...table.matchAll(/([a-z0-9]+_[a-z0-9_]+):tool\(/g)].map((m) => m[1]);
  // A tool T3 still offers is also named, as a whole string, by the code that registers it.
  const code = [...modules.values()].filter((source) => source !== table);
  // tool_search and tool_call are the proxies ACP harnesses get, not tools of their own.
  return new Set(names.filter((name) => !/^tool_(search|call)$/.test(name) && code.some((source) => source.includes(`\`${name}\``))));
}

function tools(modules) {
  const source = fs.readFileSync(path.join(repo, "src", "t3.rs"), "utf8");
  const list = source.split("pub const TOOLS")[1].split("];")[0];
  const catalog = new Set([...list.matchAll(/"([a-z0-9_]+)"/g)].map((m) => m[1]));
  const current = toolNames(modules);
  const added = [...current].filter((name) => !catalog.has(name)).sort();
  const gone = [...catalog].filter((name) => !current.has(name)).sort();
  console.log(`T3 Code has ${current.size} tools, src/t3.rs lists ${catalog.size}.`);
  console.log(`New, add to TOOLS and a group: ${added.join(", ") || "none"}`);
  console.log(`Gone from T3: ${gone.join(", ") || "none"}`);
  if (added.length) process.exitCode = 1;
}

/** Imports one of T3's modules, and the modules it takes names from, without writing files. */
function load(modules, source) {
  const inline = (text) =>
    text
      .replace(/import\s*(["'])\.\/[^"']+\1;?/g, "") // imported only to run; nothing here needs them
      .replace(/(from\s*)(["'])\.\/([^"']+)\2/g, (_, from, quote, name) => `${from}${quote}${url(modules.get(name))}${quote}`);
  const url = (text) => `data:text/javascript,${encodeURIComponent(inline(text))}`;
  return import(url(source));
}

async function fixtures(modules) {
  const source = find(modules, "instructions", (name) => name.startsWith("orchestrationInstructions"));
  const adapter = find(modules, "Claude adapter", (name) => name.startsWith("ClaudeAdapter-"));
  // Export names are minified and change with every build, so go by content.
  const exported = Object.values(await load(modules, source));
  const pick = (what, test) => exported.find(test) ?? die(`T3's ${what} not found in its instructions; update tools/t3-source.mjs`);
  const text = (start, part = "") => pick(start, (e) => typeof e === "string" && e.trimStart().startsWith(start) && e.includes(part)).trim();
  const named = (name) => pick(name, (e) => typeof e === "function" && e.name === name);
  const orchestration = pick("orchestration text", (e) => {
    if (typeof e !== "function") return false;
    try {
      const result = e();
      return typeof result === "string" && result.trimStart().startsWith("## T3 Code orchestration");
    } catch {
      return false;
    }
  });
  const inAdapter = (what, pattern) => adapter.match(pattern)?.[1].replace(/\\`/g, "`") ?? die(`T3's ${what} not found in its Claude adapter; update tools/t3-source.mjs`);

  // The two parts T3 adds only for Claude Code.
  const claudeOnly = inAdapter("background work text", /\+`(\n\n### Background work you wait on[\s\S]*?)`\+\(\w+\?/);
  const browser = `${text("## T3 Code browser")} ${inAdapter("browser text", /\.trim\(\)\} (A browser tool[^`]*)`/)}`;
  const claude = ({ widgetRouting, agentFeedback, sections, runtimePolicy }) =>
    named("buildRuntimeInstructions")({ harness: "Claude Code", agentFeedback, runtimePolicy }) +
    orchestration({ widgetRouting }) +
    claudeOnly +
    sections.map((section) => `\n${section}\n`).join("");
  const workspace = {
    folders: [
      { name: "app", path: "/work/app", isGitRepository: true },
      { name: "docs", path: "/work/docs", isGitRepository: false },
    ],
    extraRoots: [],
  };

  const state = { interactionMode: "default", hasT3Mcp: true, hasDeviceTools: false, hasBrowserTools: true, toolExposure: "deferred-proxy" };
  const end = "</t3_code_instructions>";
  const acp = named("t3AcpPromptWithInstructions")({ state, prompt: "x" });

  const files = {
    "t3-append.txt": claude({ widgetRouting: false, agentFeedback: "on-request", sections: [browser] }),
    "t3-append-optional.txt": claude({
      widgetRouting: true,
      agentFeedback: "auto",
      // Claude Code gets the version that says how to load the deferred tools.
      sections: [browser, text("## T3 Code devices", "ToolSearch")],
      runtimePolicy: { cwd: "/work/app", workspace },
    }),
    "t3-acp-instructions.txt": `${acp.slice(0, acp.indexOf(end) + end.length)}\n`,
    "t3-acp-append.txt": `${text("<pull_request_linking>")}\n`,
  };
  for (const [name, content] of Object.entries(files)) {
    const file = path.join(repo, "tests", "fixtures", name);
    const same = fs.existsSync(file) && fs.readFileSync(file, "utf8") === content;
    if (!same) fs.writeFileSync(file, content);
    console.log(`${same ? "unchanged" : "rewritten"}  ${name}`);
  }
}

const [command, file] = process.argv.slice(2);
const installed = process.env.LOCALAPPDATA && path.join(process.env.LOCALAPPDATA, "Programs", "t3code", "resources", "server.asar");
const run = { tools, fixtures }[command];
if (!run) die("usage: node tools/t3-source.mjs tools|fixtures [server.asar]");
await run(readModules(file ?? installed));
