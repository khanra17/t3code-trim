#!/usr/bin/env node
// Captures and summarizes what Claude Code and Antigravity send to their model
// APIs. No dependencies. See docs/inspecting.md.
//
//   node tools/inspect.mjs proxy <port> <upstream URL> <dir>
//   node tools/inspect.mjs acp <agy> <workdir> <prompt> [agy acp arguments...]
//   node tools/inspect.mjs show <request.json> [--system | --tools | --messages]
//   node tools/inspect.mjs diff <before.req.json> <after.req.json>

import fs from "node:fs";
import http from "node:http";
import https from "node:https";
import path from "node:path";
import readline from "node:readline";
import { spawn } from "node:child_process";

/** Forwards every request to <upstream> and saves each POST body and its response in <dir>. Headers, which hold your credentials, are not saved. */
function proxy(port, upstream, dir) {
  const up = new URL(upstream);
  fs.mkdirSync(dir, { recursive: true });
  let n = fs.readdirSync(dir).filter((f) => f.endsWith(".req.json")).length;
  http
    .createServer((req, res) => {
      const chunks = [];
      req.on("data", (c) => chunks.push(c));
      req.on("end", () => {
        const body = Buffer.concat(chunks);
        const name = req.url.split("?")[0].replace(/[^A-Za-z0-9]+/g, "_");
        const base = req.method === "POST" && body.length ? path.join(dir, `${String(++n).padStart(4, "0")}${name}`) : null;
        if (base) fs.mkdirSync(dir, { recursive: true }), fs.writeFileSync(`${base}.req.json`, body);
        const saved = base && fs.createWriteStream(`${base}.res.txt`);
        const headers = { ...req.headers, host: up.host };
        delete headers["accept-encoding"]; // keep responses readable
        const forward = https.request({ host: up.hostname, port: up.port || 443, path: req.url, method: req.method, headers }, (r) => {
          res.writeHead(r.statusCode, r.headers);
          r.on("data", (c) => (res.write(c), saved && saved.write(c)));
          r.on("end", () => {
            res.end();
            if (saved) saved.end(() => console.log(`${path.basename(base)}  ${r.statusCode}  ${oneLine(`${base}.req.json`)}`));
          });
        });
        forward.on("error", (e) => (res.writeHead(502), res.end(String(e)), console.error(e.message)));
        forward.end(body);
      });
    })
    .listen(Number(port), "127.0.0.1", () => console.log(`http://127.0.0.1:${port} -> ${upstream}, saving to ${dir}`));
}

/** Sends one prompt to `agy acp` as an ACP client, prints the reply, and exits. */
async function acp(agy, workdir, prompt, ...extra) {
  const child = spawn(agy, ["acp", ...extra], { stdio: ["pipe", "pipe", "inherit"] });
  const waiting = new Map();
  let next = 0;
  const write = (msg) => child.stdin.write(`${JSON.stringify({ jsonrpc: "2.0", ...msg })}\n`);
  const call = (method, params) =>
    new Promise((resolve, reject) => {
      waiting.set(++next, { resolve, reject });
      write({ id: next, method, params });
    });
  readline.createInterface({ input: child.stdout }).on("line", (line) => {
    let m;
    try {
      m = JSON.parse(line);
    } catch {
      return;
    }
    if (!m.method && waiting.has(m.id)) {
      const w = waiting.get(m.id);
      waiting.delete(m.id);
      return m.error ? w.reject(new Error(JSON.stringify(m.error))) : w.resolve(m.result);
    }
    const update = m.params?.update;
    if (update?.sessionUpdate === "agent_message_chunk") process.stdout.write(update.content?.text ?? "");
    // Refuse tool permissions and client-side calls: a capture needs neither.
    if (m.method === "session/request_permission") write({ id: m.id, result: { outcome: { outcome: "cancelled" } } });
    else if (m.method && m.id !== undefined) write({ id: m.id, error: { code: -32601, message: "not supported" } });
  });
  child.on("exit", (code) => code && process.exit(code));
  await call("initialize", { protocolVersion: 1, clientCapabilities: {} });
  const { sessionId } = await call("session/new", { cwd: path.resolve(workdir), mcpServers: [] });
  const result = await call("session/prompt", { sessionId, prompt: [{ type: "text", text: prompt }] });
  console.log(`\n[${result.stopReason}] conversation ${sessionId}`);
  // Closing stdin lets agy exit cleanly; killing it leaves a crash log.
  child.removeAllListeners("exit");
  child.on("exit", () => process.exit(0));
  child.stdin.end();
  setTimeout(() => (child.kill(), process.exit(0)), 10000).unref();
}

/** Names listed under a line starting with `header`, up to the next blank line. */
function namesAfter(texts, header, re) {
  for (const text of texts) {
    const at = text.indexOf(header);
    if (at < 0) continue;
    const names = [];
    for (const line of text.slice(at).split("\n").slice(1)) {
      if (!line.trim()) {
        if (names.length) break;
        continue;
      }
      const m = line.match(re);
      if (m) names.push({ name: m[1], size: line.length });
    }
    return names;
  }
  return [];
}

/** Reads a saved request of either API into one shape. */
function load(file) {
  const j = JSON.parse(fs.readFileSync(file, "utf8"));
  const size = (v) => JSON.stringify(v).length;
  if (j.messages) {
    const parts = j.messages.flatMap((m) =>
      (typeof m.content === "string" ? [{ text: m.content }] : m.content).map((b) => ({
        role: m.role,
        text: b.text ?? `[${b.type}, ${size(b)} bytes]`,
      })),
    );
    const texts = parts.map((p) => p.text);
    return {
      label: `${j.model} (Anthropic)`,
      system: Array.isArray(j.system) ? j.system.map((b) => b.text).join("\n\n") : (j.system ?? ""),
      tools: (j.tools ?? []).map((t) => ({ name: t.name, size: size(t), def: t })),
      // Claude Code lists these in a message instead of the system prompt.
      lists: {
        "Deferred tools (loaded with ToolSearch)": namesAfter(texts, "The following deferred tools", /^(\S+)$/),
        "Subagent types": namesAfter(texts, "Available agent types", /^- ([^:]+):/),
        Skills: namesAfter(texts, "The following skills are available", /^- ([^:]+):/),
      },
      parts,
    };
  }
  const r = j.request ?? j;
  return {
    label: `${j.model} ${j.requestType} (Gemini)`,
    system: (r.systemInstruction?.parts ?? []).map((p) => p.text).join("\n"),
    tools: (r.tools ?? []).flatMap((t) => t.functionDeclarations ?? []).map((t) => ({ name: t.name, size: size(t), def: t })),
    lists: {},
    parts: (r.contents ?? []).flatMap((c) => (c.parts ?? []).map((p) => ({ role: c.role, text: p.text ?? `[${size(p)} bytes]` }))),
  };
}

/** Prompt tokens the API counted, from the saved response. */
function promptTokens(reqFile) {
  let text;
  try {
    text = fs.readFileSync(reqFile.replace(/\.req\.json$/, ".res.txt"), "utf8");
  } catch {
    return null;
  }
  let tokens = null;
  for (const line of text.split("\n")) {
    let d;
    try {
      d = JSON.parse(line.replace(/^data: /, ""));
    } catch {
      continue;
    }
    const gemini = (d.response ?? d).usageMetadata;
    const claude = d.message?.usage;
    if (gemini?.promptTokenCount) tokens = gemini.promptTokenCount;
    else if (claude?.input_tokens !== undefined && tokens === null)
      tokens = claude.input_tokens + (claude.cache_creation_input_tokens ?? 0) + (claude.cache_read_input_tokens ?? 0);
  }
  return tokens;
}

/** Splits text at top-level `<tag>` lines and `#`/`##` headings. */
function sections(text) {
  const out = [{ name: "(before the first section)", size: 0 }];
  let open = null;
  for (const line of text.split("\n")) {
    const tag = !open && line.match(/^<([A-Za-z][\w-]*)>\s*$/);
    const heading = !open && line.match(/^#{1,2} (.+)/);
    if (tag || heading) out.push({ name: tag ? `<${tag[1]}>` : heading[0], size: 0 });
    if (tag) open = tag[1];
    else if (open && line.trim() === `</${open}>`) open = null;
    out.at(-1).size += line.length + 1;
  }
  return out.filter((s) => s.size > 1);
}

/** Splits message text into blank-line-separated paragraphs, named by their first line. */
function paragraphs(parts) {
  return parts.flatMap((p) =>
    p.text
      .split(/\n\s*\n/)
      .filter((t) => t.trim())
      .map((t) => ({ name: `${p.role}: ${t.trim().split("\n")[0].slice(0, 90)}`, size: t.length })),
  );
}

const tok = (chars) => String(Math.round(chars / 4)).padStart(6);
const total = (items) => items.reduce((a, b) => a + b.size, 0);

function oneLine(file) {
  const r = load(file);
  if (!r.system && !r.tools.length) return "";
  return `${r.label}  system ~${Math.round(r.system.length / 4)} tok, ${r.tools.length} tools`;
}

function show(file, flag) {
  const r = load(file);
  if (flag === "--system") return console.log(r.system);
  if (flag === "--tools") return console.log(JSON.stringify(r.tools.map((t) => t.def), null, 2));
  if (flag === "--messages") return r.parts.forEach((p) => console.log(`===== ${p.role}\n${p.text}`));
  console.log(`${r.label}\nprompt tokens (counted by the API): ${promptTokens(file) ?? "no response saved"}`);
  console.log(`\nSystem prompt, ~${Math.round(r.system.length / 4)} tokens (4 characters per token):`);
  for (const s of sections(r.system)) console.log(`${tok(s.size)}  ${s.name}`);
  console.log(`\nTools, ${r.tools.length}, ~${Math.round(total(r.tools) / 4)} tokens:`);
  for (const t of [...r.tools].sort((a, b) => b.size - a.size)) console.log(`${tok(t.size)}  ${t.name}`);
  for (const [title, items] of Object.entries(r.lists)) console.log(`\n${title}, ${items.length}: ${items.map((i) => i.name).join(", ")}`);
  console.log("\nMessages:");
  for (const p of paragraphs(r.parts)) console.log(`${tok(p.size)}  ${p.name}`);
}

function diff(a, b) {
  const [x, y] = [load(a), load(b)];
  const compare = (title, before, after) => {
    const now = new Map(after.map((i) => [i.name, i]));
    const gone = before.filter((i) => !now.has(i.name));
    const kept = before.filter((i) => now.has(i.name));
    const added = after.filter((i) => !before.some((j) => j.name === i.name));
    console.log(`\n${title}: ${gone.length} removed, ${kept.length} kept, ${added.length} added`);
    for (const i of gone) console.log(`  - ${tok(i.size)}  ${i.name}`);
    for (const i of kept) {
      const changed = now.get(i.name).size === i.size ? "" : `  (was ~${Math.round(i.size / 4)})`;
      console.log(`    ${tok(now.get(i.name).size)}  ${i.name}${changed}`);
    }
    for (const i of added) console.log(`  + ${tok(i.size)}  ${i.name}`);
  };
  console.log(`before: ${x.label}, ${promptTokens(a) ?? "?"} prompt tokens`);
  console.log(`after:  ${y.label}, ${promptTokens(b) ?? "?"} prompt tokens`);
  compare("Tools", x.tools, y.tools);
  for (const title of new Set([...Object.keys(x.lists), ...Object.keys(y.lists)])) compare(title, x.lists[title] ?? [], y.lists[title] ?? []);
  compare("System prompt sections", sections(x.system), sections(y.system));
  compare("Message paragraphs", paragraphs(x.parts), paragraphs(y.parts));
}

const [command, ...args] = process.argv.slice(2);
const commands = { proxy, acp, show, diff };
if (!commands[command]) {
  console.error(fs.readFileSync(new URL(import.meta.url), "utf8").split("\n").slice(1, 9).join("\n"));
  process.exit(2);
}
await commands[command](...args);
