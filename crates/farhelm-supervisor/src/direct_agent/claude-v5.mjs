// One process owns one streaming Query for the lifetime of the agent host.
// Only the supervisor knows which turn owns a result or whether a tool may
// run. Keep the SDK objects (in particular live callbacks) here.
import { randomUUID } from "node:crypto";
import { accessSync, constants, readFileSync, realpathSync, statSync } from "node:fs";
import { delimiter, dirname, isAbsolute, join } from "node:path";
import { execFileSync } from "node:child_process";
import { pathToFileURL } from "node:url";
import { once } from "node:events";
import { isDeepStrictEqual } from "node:util";

const limit = 1024 * 1024;
const callbacks = new Map();
let live;
let opening = false;
let stopping = false;
let clear;
let compact;
// Query.interrupt has no target argument. A Stop still in the host's
// input queue can outlive the command, even across supervisor adoption.
let compactTarget;
// Count possible root turn starts, including SDK duplicates. Rust
// decides which actually start a turn. The count only tests whether
// it has seen the same prefix of this Query's stream as the adapter.
let replySequence = 0;
let session;
let previousSession;
let summary;

// SDK warnings can quote the command, settings or account. Only the
// adapter writes diagnostics. This process runs no other application.
process.removeAllListeners("warning");
for (const method of ["log", "info", "debug", "warn", "error"]) console[method] = () => {};

/** Once shutdown starts even buffered commands have lost their authority. */
function stop(code) {
  if (stopping) return;
  stopping = true;
  process.exitCode = code;
  process.stdin.destroy();
  for (const { finish } of callbacks.values()) finish("deny");
  live?.close();
}

function fail() {
  if (stopping) return;
  // The event stream and initialization can fail together. Whichever
  // reports first owns the single failure reply and closes the Query.
  if (opening && process.stdout.writable) {
    try {
      write({ type: "open_failed" });
    } catch {
      // A full or broken pipe leaves only the exit as evidence.
    }
  }
  process.stderr.write("Claude adapter failed.\n");
  stop(1);
}
process.stdout.on("error", fail);
process.on("uncaughtException", fail);
process.on("unhandledRejection", fail);
process.on("SIGTERM", () => stop(0));
process.on("SIGHUP", () => stop(0));

/** Rust cannot decode unpaired surrogates, even escaped in JSON. Never
 * silently change a key or value on its way to an approval dialog. */
function encode(frame) {
  const parents = [];
  return JSON.stringify({ v: 5, ...frame }, function (key, value) {
    if (!key.isWellFormed() || (typeof value === "string" && !value.isWellFormed())) throw Error();
    // The replacer's receiver is the containing object. Track just the
    // current path so even a wide input costs little to check. Refuse
    // locally before serde_json's 128th container would end the Query.
    if (value !== null && typeof value === "object") {
      while (parents.length && parents.at(-1) !== this) parents.pop();
      if (parents.length >= 127) throw Error();
      parents.push(value);
    }
    return value;
  }) + "\n";
}

/** Bound the backlog even when an SDK callback fires outside the message loop. */
function writeLine(line) {
  if (Buffer.byteLength(line) > limit || process.stdout.writableLength > limit) {
    throw Error();
  }
  return process.stdout.write(line);
}

function write(frame) {
  return writeLine(encode(frame));
}

/** A split UTF-8 sequence is valid. A truncated command is never actionable. */
async function* commands() {
  const buffer = Buffer.alloc(limit);
  const decoder = new TextDecoder("utf-8", { fatal: true });
  let length = 0;
  for await (const chunk of process.stdin) {
    let start = 0;
    while (start < chunk.length) {
      const end = chunk.indexOf(10, start);
      const part = chunk.subarray(start, end < 0 ? chunk.length : end);
      if (length + part.length >= limit) throw Error();
      length += part.copy(buffer, length);
      if (end < 0) break;
      const command = JSON.parse(decoder.decode(buffer.subarray(0, length)));
      if (command.v !== 5) throw Error();
      yield command;
      length = 0;
      start = end + 1;
    }
  }
  if (length) throw Error();
}

/** Treat an undecodable path differently from a missing executable.
 * Trying the next PATH entry could launch a different program. */
class InvalidPath extends Error {
  constructor(reason) {
    super();
    this.reason = reason;
  }
}

/** A symlink can introduce arbitrary bytes even when its name came
 * from Rust. Decode only after the OS has followed the entire chain. */
function canonical(path, reason) {
  const bytes = realpathSync.native(path, { encoding: "buffer" });
  return pathText(bytes, reason);
}

function pathText(bytes, reason) {
  try {
    return new TextDecoder("utf-8", { fatal: true, ignoreBOM: true }).decode(bytes);
  } catch {
    throw new InvalidPath(reason);
  }
}

/** Node has already decoded environment values. A replacement character
 * here could stand for a different byte sequence in the login shell. */
function environmentPath(value, reason) {
  if (value?.includes("\uFFFD")) throw new InvalidPath(reason);
  return value;
}

/** Never resolve a bare import relative to the project or the adapter.
 * The supervisor passes back the canonical global npm root found during
 * readiness, after the wrapper has set up the environment. */
async function load(root) {
  if (!isAbsolute(root) || canonical(root, "npm_path") !== root) throw Error();
  const name = "@anthropic-ai/claude-agent-sdk";
  const dir = join(root, name);
  const metadata = join(dir, "package.json");
  if (canonical(metadata, "sdk_path") !== metadata) throw Error();
  // Invalid JSON bytes mean a broken package, even when every path is valid.
  const manifest = JSON.parse(new TextDecoder("utf-8", { fatal: true }).decode(readFileSync(metadata)));
  if (manifest.name !== name) throw Error();
  const entry = join(dir, manifest.exports["."].default);
  if (!entry.isWellFormed() || !entry.startsWith(dir + "/") || canonical(entry, "sdk_path") !== entry) throw Error();
  const sdk = await import(pathToFileURL(entry).href);
  if (typeof sdk.query !== "function" || typeof sdk.getSessionInfo !== "function") throw Error();
  return { sdk, version: manifest.version };
}

/** Whether path is dir or something below it. Root already ends in the
 * separator, so appending another would match nothing. */
function within(path, dir) {
  return path === dir || path.startsWith(dir === "/" ? dir : dir + "/");
}

/** Whether a tool belongs to the project and so must not run. A session
 * in a subfolder can see dependencies installed at the repository root.
 * Neither spelling of a symlink may select one.
 *
 * Home and the folders above it also hold the user's own tools, often in
 * ~/.local/bin or a version manager. Being below such a session's folder
 * says nothing about where a tool came from. Only node_modules does.
 * Without a known home every folder counts as a project. */
function local(path, cwd, homes) {
  if (!homes.some((home) => within(home, cwd)) && within(path, cwd)) return true;
  for (let dir = cwd; ; dir = dirname(dir)) {
    if (within(path, join(dir, "node_modules"))) return true;
    if (dir === "/") return false;
  }
}

/** Resolve only installed programs. A relative PATH entry can mean
 * something entirely different in the session's working directory. */
function installed(name, cwd, homes) {
  for (const [index, dir] of (process.env.PATH ?? "").split(delimiter).entries()) {
    const source = "path_entry:" + (index + 1);
    if (!isAbsolute(dir)) continue;
    try {
      const path = join(canonical(dir, source), name);
      const real = canonical(path, source);
      if ([join(dir, name), path, real].some((spelling) => local(spelling, cwd, homes))) continue;
      if (!statSync(real).isFile()) continue;
      accessSync(real, constants.X_OK);
      // A multicall shim chooses its tool from the invoked name.
      return path;
    } catch (error) {
      if (error instanceof InvalidPath) throw error;
      continue;
    }
  }
  throw Error();
}

/** Neither command needs project settings or stdin. Don't forward a
 * diagnostic or let a child inherit the adapter's protocol descriptors. */
function inspect(program, args) {
  const bytes = execFileSync(program, args, {
    cwd: "/",
    timeout: 10000,
    killSignal: "SIGKILL",
    maxBuffer: 8192,
    stdio: ["ignore", "pipe", "ignore"],
  });
  return bytes;
}

/** The CLI reference documents --version as the version number. It
 * doesn't promise a product label. Require a single stable version on
 * one line and keep the independent SDK initialization check at Open. */
function installedVersion(cli) {
  const bytes = inspect(cli, ["--version"]);
  const line = new TextDecoder("utf-8", { fatal: true }).decode(bytes).replace(/\r?\n$/, "");
  if (/[\x00-\x1f\x7f]/.test(line)) throw Error();
  const numbers = line.split(/\s+/).filter((word) => /\d/.test(word));
  if (numbers.length !== 1 || !/^\d+\.\d+\.\d+$/.test(numbers[0])) throw Error();
  return numbers[0];
}

/** The SDK can find a chat in a sibling worktree. Both readiness and
 * the live handshake return the reported directory for Rust to check. */
async function lookup(sdk, c) {
  if (!c.resume) return;
  try {
    const info = await sdk.getSessionInfo(c.resume, { dir: c.cwd });
    return { session: info?.sessionId, cwd: info?.cwd };
  } catch {
    // An unreadable session supplies no evidence for resume.
  }
}

/** Only the wrapped process can check which folder and home the SDK
 * will see. Verify the supervisor's binding before importing anything
 * and again before query, without reporting the user's home. */
function boundFolder(cwd) {
  try {
    const home = environmentPath(process.env.HOME, "home_path");
    // Check the entire list, even entries after a usable program.
    // The SDK can later launch other tools with this same environment.
    for (const [index, dir] of (process.env.PATH ?? "").split(delimiter).entries()) {
      environmentPath(dir, "path_entry:" + (index + 1));
    }
    if (
      !home || !isAbsolute(home) || canonical(".", "cwd_path") !== cwd ||
      canonical(cwd, "cwd_path") !== cwd
    ) return false;
    // Node caches cwd(). A rename followed by a new folder at the
    // approved path would leave the process in the old one.
    const actual = statSync(".", { bigint: true });
    const approved = statSync(cwd, { bigint: true });
    if (actual.dev !== approved.dev || actual.ino !== approved.ino) return false;
    const resolved = canonical(home, "home_path");
    return statSync(resolved).isDirectory();
  } catch (error) {
    if (error instanceof InvalidPath) throw error;
    return false;
  }
}

/** Keep path failures distinct from a changed folder, without sending
 * any path or exception text over the live protocol. */
function checkFolder(cwd, type) {
  try {
    if (boundFolder(cwd)) return true;
    write({ type, reason: "folder" });
  } catch (error) {
    if (!(error instanceof InvalidPath)) throw error;
    write({ type, reason: error.reason });
  }
  return false;
}

/** The user's own home comes from the supervisor. A launch wrapper can
 * set HOME to a folder inside the project, which must not let the project
 * supply Claude, or to one far from where the user's tools are.
 *
 * Return both spellings when home is a link, such as /home/me to a network
 * mount. PATH usually names the link, so a session in /home would otherwise
 * take the user's tools for the project's. */
function userHomes(path) {
  try {
    return [path, canonical(path, "home_path")];
  } catch {
    // Unknown. The stricter rule for projects then applies everywhere.
    return [];
  }
}

/** Readiness ends before opening a Query. No prompt or launch policy
 * travels on this pipe, even for a Restart of a running conversation. */
async function probe(c) {
  let reason = "folder";
  try {
    const cwd = c.cwd;
    if (!boundFolder(cwd)) throw Error();
    const homes = userHomes(c.home);
    reason = "npm";
    const path = pathText(inspect(installed("npm", cwd, homes), ["root", "-g"]), "npm_path").replace(/\r?\n$/, "");
    if (!isAbsolute(path) || /[\x00-\x1f]/.test(path)) throw Error();
    reason = "sdk";
    const root = canonical(path, "npm_path");
    if (local(path, cwd, homes) || local(root, cwd, homes)) throw Error();
    const { sdk, version } = await load(root);
    reason = "claude";
    const cli = installed("claude", cwd, homes);
    const cliVersion = installedVersion(cli);
    return { type: "ready", root, cli, cliVersion, node: process.versions.node, version, ...await lookup(sdk, c) };
  } catch (error) {
    return { type: "unavailable", reason: error instanceof InvalidPath ? error.reason : reason };
  }
}

// Leave the iterator open between turns. A message can come while Claude
// works, right behind another that the SDK hasn't taken yet. This isn't a
// second queue: the SDK takes each one as soon as it has written the last,
// and Claude Code holds them until it can read them. The supervisor has its
// own limit on what it hands over. More than this means it has lost count.
const maxOutbox = 128;
const outbox = [];
// Set while the SDK waits for a message and there is none to give it.
let wake;
const drained = [];

function deliver(message) {
  if (outbox.length >= maxOutbox) throw Error();
  outbox.push(message);
  const resume = wake;
  wake = undefined;
  resume?.();
}

async function* prompts() {
  while (!stopping) {
    if (outbox.length) {
      yield outbox.shift();
      continue;
    }
    const asleep = new Promise((resolve) => {
      wake = resolve;
    });
    for (const resolve of drained.splice(0)) resolve();
    await asleep;
  }
}

/** Have Claude go on without waiting for these tools. They keep running,
 * as after Ctrl+B in Claude Code, and report when they finish. Claude then
 * reads what was sent in the meantime. So the messages have to go out
 * first: a tool that moves earlier would send Claude on without them.
 *
 * Claude answers false for a tool it can't move, such as an MCP call or a
 * command that only just started, and refuses altogether if the user turned
 * background tasks off. The message then waits for the tool, as it would
 * have without this, so neither answer matters to the supervisor. */
async function background(ids) {
  if (!wake) await new Promise((resolve) => drained.push(resolve));
  if (stopping) return;
  await Promise.all(ids.map(async (id) => {
    try {
      await live.backgroundTasks(id);
    } catch {
      // See above.
    }
  }));
}

/** JSON can silently drop a property, turn negative zero into zero or
 * replace a non-finite number with null. Only absent optional fields may disappear.
 * Check again on reply since the SDK still owns the objects it passed. */
function matchesRequest(request, sent) {
  return Object.entries(request).every(([key, value]) => {
    // A whole-tool rule can have an explicit undefined pattern. Check
    // the live rule again on reply, without relaxing input comparisons.
    if (key === "matchedAskRule" && value && Object.hasOwn(value, "ruleContent") && value.ruleContent === undefined) {
      const { ruleContent, ...rule } = value;
      return isDeepStrictEqual(rule, sent[key]);
    }
    return isDeepStrictEqual(value, sent[key]);
  });
}

/** Bind each one-shot reply to the exact invocation, even if the SDK
 * reuses a tool ID. An abort and an answer race on the same map entry. */
function canUseTool(
  name,
  input,
  {
    signal, toolUseID, agentID, blockedPath, mcpServer, autoModeUnchecked, defaultToNo, requestId, decisionReason,
    title, displayName, description, matchedAskRule,
  },
) {
  const denied = { behavior: "deny", message: "Farhelm denied this request." };
  if (stopping) return Promise.resolve(denied);
  // Don't depend on the SDK filtering duplicate deliveries. Invalidate
  // an in-flight Allow here, even if the second ask is too big to send.
  for (const pending of callbacks.values()) {
    if (pending.requestId === requestId) {
      try {
        // An exit code alone doesn't tell the supervisor the protocol broke.
        write({ type: "refused", reason: "collision" });
      } finally {
        fail();
      }
      return Promise.resolve(denied);
    }
  }
  if (signal.aborted) return Promise.resolve(denied);
  // A root tool can be waiting for an answer before the assistant
  // message reaches the event iterator.
  if (agentID == null) compactTarget = undefined;
  const id = randomUUID();
  const request = {
    type: "request",
    id,
    name,
    input,
    toolUseID,
    agentID,
    blockedPath,
    mcpServer,
    autoModeUnchecked,
    defaultToNo,
    requestId,
    decisionReason,
    // An ask rule can name an alias. Keep it alongside the actual
    // invocation. Keep suggestions for persistent grants off the wire.
    title,
    displayName,
    description,
    matchedAskRule,
  };
  let line;
  let reason;
  if (typeof requestId !== "string" || !requestId.length) reason = "encoding";
  else if (callbacks.size >= 16) reason = "count";
  else {
    try {
      line = encode(request);
      if (Buffer.byteLength(line) > limit) reason = "size";
      else if (!matchesRequest(request, JSON.parse(line))) reason = "encoding";
    } catch {
      reason = "encoding";
    }
  }
  try {
    if (reason) {
      write({ type: "refused", reason, toolUseID, agentID });
      return Promise.resolve(denied);
    }
    writeLine(line);
  } catch {
    fail();
    return Promise.resolve(denied);
  }
  return new Promise((resolve) => {
    function abort() {
      finish("deny");
      write({ type: "withdraw", id });
    }
    function finish(action, answers) {
      callbacks.delete(id);
      signal.removeEventListener("abort", abort);
      // Return a private copy of what was shown. A later SDK mutation
      // mustn't change what the approval covers, even after resolve().
      const sent = action === "deny" ? undefined : JSON.parse(line);
      if (!sent || !matchesRequest(request, sent)) {
        resolve(denied);
        return "deny";
      }
      if (action === "allow" && name !== "AskUserQuestion") {
        resolve({ behavior: "allow", updatedInput: sent.input });
      } else if (
        action === "answer" && name === "AskUserQuestion" && agentID === undefined && !mcpServer &&
        answers && typeof answers === "object" && !Array.isArray(answers) && Object.keys(answers).length
      ) {
        resolve({ behavior: "allow", updatedInput: { ...sent.input, answers } });
      } else {
        resolve(denied);
        return "deny";
      }
      return "allow";
    }
    callbacks.set(id, { requestId, finish });
    signal.addEventListener("abort", abort, { once: true });
  });
}

/** Results are display data. Keep omissions explicit and reserve headroom
 * for JSON escaping. Never use this for a decision's input. */
function resultText(content, budget) {
  const blocks = typeof content === "string" ? [{ type: "text", text: content }] : content ?? [];
  const parts = [];
  let omitted = false;
  for (const block of blocks) {
    if (block.type !== "text") {
      omitted = true;
      continue;
    }
    if (!block.text) continue;
    const piece = (parts.length ? "\n" : "") + block.text;
    const kept = piece.slice(0, budget.left);
    parts.push(kept);
    budget.left -= kept.length;
    if (piece !== kept) return { content: parts.join("").toWellFormed(), truncated: true, omitted };
  }
  return { content: parts.join("").toWellFormed(), omitted };
}

/** These keys may reappear on a later task notification. Dropping
 * an unusable key leaves an unresolved call. Shortening or repairing
 * it could instead close the wrong one. */
function resultId(id) {
  return typeof id === "string" && id.length > 0 && id.length <= 256 && id.isWellFormed() &&
    Buffer.byteLength(id) <= 256 && !/\p{Cc}/u.test(id) ? id : undefined;
}

/** A plugin can rewrite the result and leave only the completion
 * status and ID. The ordinary block can include a model-facing
 * trailer, so it can't supply missing report text. */
function agentReport(output) {
  const id = resultId(output.agentId);
  if (output.status !== "completed" || !id) return undefined;
  const blocks = output.content;
  if (!Array.isArray(blocks) || !blocks.every((b) => b?.type === "text" && typeof b.text === "string")) {
    return { agent_id: id, omitted: true };
  }
  // One per envelope. Even a long trailer can't crowd out the report.
  return { agent_id: id, ...resultText(blocks, { left: 48 * 1024 }) };
}

/** Only the edit's own hunks describe this operation. A git diff can
 * include earlier changes. Count before cutting, even if a single
 * line exhausts the frame's remaining display allowance. */
function fileChange(output) {
  const { filePath: path, structuredPatch: hunks } = output;
  if (!Array.isArray(hunks)) return undefined;
  const omitted = { omitted: true };
  if (typeof path !== "string" || !path || !path.isWellFormed() ||
    path.includes("\0") || Buffer.byteLength(path) > 4096) return omitted;

  // Alongside 96 Ki of output and 48 Ki of report, even six bytes
  // per code unit leaves room for the path and envelope.
  const room = 16 * 1024;
  let patch = "";
  let truncated = false;
  let added = 0;
  let removed = 0;
  function append(text) {
    if (text.length > room - patch.length) truncated = true;
    patch += text.slice(0, room - patch.length);
  }

  const create = output.type === "create";
  if (create) {
    // A plugin can leave rebuilt text on a partial result. Require
    // the new file's explicit absence of a previous version too.
    if (output.originalFile !== null || typeof output.content !== "string" || !output.content.isWellFormed()) return omitted;
    append(output.content);
    for (let i = 0; i < output.content.length; i++) {
      if (output.content[i] === "\n") added++;
    }
    if (output.content && !output.content.endsWith("\n")) added++;
  } else {
    // An empty list can mean Claude timed out computing the diff.
    if (!hunks.length) return omitted;
    for (const h of hunks) {
      if (!Array.isArray(h?.lines)) return omitted;
      const { oldStart, oldLines, newStart, newLines } = h;
      if (![oldStart, oldLines, newStart, newLines].every((n) => Number.isSafeInteger(n) && n >= 0)) return omitted;
      append("@@ -" + oldStart + "," + oldLines + " +" + newStart + "," + newLines + " @@\n");
      for (const line of h.lines) {
        if (typeof line !== "string" || !line.isWellFormed() || line.includes("\n")) return omitted;
        if (line.startsWith("+")) added++;
        else if (line.startsWith("-")) removed++;
        append(line);
        append("\n");
      }
    }
  }
  // A cut between surrogate halves mustn't invent a character.
  if (!patch.isWellFormed()) patch = patch.slice(0, -1);
  return { path, create, patch, truncated, added, removed };
}

/** The SDK puts one structured output on the envelope. There's no
 * join key for it when the message answers several calls. Even on
 * a single result the supervisor needs the matching tool name to
 * interpret these fields. MCP tools can return arbitrary objects. */
function resultFlags(output) {
  if (!output || typeof output !== "object") return {};
  return {
    agent_report: agentReport(output),
    file_change: fileChange(output),
    interrupted: typeof output.interrupted === "boolean" ? output.interrupted : undefined,
    background: typeof output.backgroundTaskId === "string" && output.backgroundTaskId.length > 0 ? true : undefined,
    background_task_id: resultId(output.backgroundTaskId),
    async_agent_id: output.status === "async_launched" ? resultId(output.agentId) : undefined,
    task_id: resultId(output.taskId),
    detached: output.detachedToolCall === true ? true : undefined,
    staged: output.staged === true ? true : undefined,
    async_launched: output.status === "async_launched" ? true : undefined,
  };
}

/** A project command with the same spelling must never receive a reset. */
function hasClear(commands) {
  return Array.isArray(commands) && commands.some((x) => x?.name === "clear" && x.builtin === true);
}

/** A custom command can replace a built-in. Refuse an ambiguous list
 * even if one of its rows still describes the built-in. */
function hasCompact(commands) {
  if (!Array.isArray(commands)) return false;
  let found = false;
  for (const row of commands) {
    if (typeof row?.name !== "string") return false;
    if (row.aliases !== undefined && (!Array.isArray(row.aliases) || row.aliases.includes("compact"))) return false;
    if (row.name !== "compact") continue;
    if (found || row.builtin !== true) return false;
    found = true;
  }
  return found;
}

/** The Query can start a different CLI from the one probed. Check
 * both live versions before using summary detail. An older SDK could
 * ignore that option and count categories over the network. */
function supportsSummary(version, majorFloor, minorFloor) {
  const parts = typeof version === "string" && /^(\d+)\.(\d+)\.(\d+)(?:\+[\w.-]+)?$/.exec(version);
  if (!parts) return false;
  const [, major, minor, patch] = parts.map(Number);
  if (major !== majorFloor) return major > majorFloor;
  if (minor !== minorFloor) return minor > minorFloor;
  return patch >= 354;
}

/** Keep only the model and a whole pair. The catalog needs the model
 * even if this SDK response has no usable counts. */
async function readSummary() {
  if (!summary) return {};
  const result = await live.getContextUsage({ detail: "summary" });
  const model = resultId(result?.model);
  if (!model) return {};
  const { totalTokens, rawMaxTokens } = result;
  if (!Number.isSafeInteger(totalTokens) || !Number.isSafeInteger(rawMaxTokens)) return { model };
  return { model, totalTokens, rawMaxTokens };
}

// The SDK has no cancellation handle for a read. Keep one in flight
// even after its deadline and at most one newer request waiting. Only
// the supervisor knows which result the request belongs to.
let reading = false;
let waiting;

/** A new turn can finish before the previous read. Never share the
 * earlier answer with a later turn, or hold up the command loop. */
function requestSummary(id) {
  if (waiting) waiting.finish({});
  const request = {
    finish(fields) {
      if (!request.timer) return;
      clearTimeout(request.timer);
      request.timer = undefined;
      if (waiting === request) waiting = undefined;
      if (!stopping) write({ type: "summary", id, ...fields });
    },
  };
  request.timer = setTimeout(() => request.finish({}), 2000);
  waiting = request;
  if (!reading) drainSummaries().catch(fail);
}

/** A rejected or late read loses only that reading. */
async function drainSummaries() {
  reading = true;
  while (waiting && !stopping) {
    const request = waiting;
    waiting = undefined;
    request.finish(await readSummary().catch(() => ({})));
  }
  reading = false;
}

// The user has to be able to trust the effort next to the prompt. What the
// launch asked for doesn't decide it: CLAUDE_CODE_EFFORT_LEVEL outranks that,
// maxEffortLevel caps it, a model can lack the level, and a skill can set its
// own until the turn ends. So report only what Claude says itself.
//
// Two sources do. A tool or Stop hook carries the level of the request it
// belongs to. getSettings has the level for the next message, which is the
// right one between turns but knows nothing of a skill's. Once a hook has
// spoken in a turn, only hooks can change the answer until its result.
//
// Each level belongs to a model, and Claude can move a turn to another one
// when the first is overloaded. So always report the two together.
let effortRead = 0;
let hooked = false;
let inTurn = false;
// CLAUDE_CODE_EXTRA_BODY is merged into the request after Claude picked the
// level. Its own reports don't see that, so with one of these we don't know.
const replacesEffort = (env) => `${env?.CLAUDE_CODE_EXTRA_BODY ?? ""}`.includes("output_config");
let replaced = replacesEffort(process.env);

/** An answer that is already on its way is older than this report. Claude
 * leaves the level out when it sends none. Report that and anything we
 * can't read the same way, so the supervisor shows nothing. */
function reportEffort(named, level) {
  effortRead++;
  const model = resultId(named);
  const known = model && !replaced && typeof level === "string" && /^[a-z]{1,16}$/.test(level);
  write({ type: "effort", model, level: known ? level : undefined });
}

/** Ask what the session's next message will use. Never delay a command for
 * this. getSettings isn't in the SDK's public types, though the types of
 * the init event describe the same value. If it's gone, or doesn't answer
 * in time, the effort is unknown until a hook names it. */
async function readEffort() {
  if (hooked || stopping || !session) return;
  const read = ++effortRead;
  let timer;
  const settings = await Promise.race([
    Promise.resolve().then(() => live.getSettings()),
    new Promise((resolve) => {
      timer = setTimeout(resolve, 2000);
      timer.unref();
    }),
  ]).catch(() => undefined);
  clearTimeout(timer);
  // A hook may have outrun this answer. It still needs to know about the body.
  if (settings) replaced = replacesEffort(process.env) || replacesEffort(settings.effective?.env);
  if (read !== effortRead || stopping) return;
  reportEffort(settings?.applied?.model, settings?.applied?.effort);
}

/** A subagent can run at a level of its own. Only the current root speaks
 * for the session. Always return an empty answer, which leaves the tool
 * call and the end of the turn exactly as they were without this hook. */
async function observeEffort({ session_id, agent_id, model, effort }) {
  if (stopping || agent_id != null || session_id !== session) return {};
  hooked = true;
  try {
    reportEffort(model, effort?.level);
  } catch {
    fail();
  }
  return {};
}

/** An edited settings file applies to a session that is already running,
 * even to an idle one. Claude applies it only once every ConfigChange hook
 * has answered, including the user's own, so a read from in here returns
 * the old level. If a slow hook outlasts the delay, the next turn's start
 * corrects the effort. A request that is already running keeps its level, so
 * in a turn leave it to the hooks. */
async function observeConfig() {
  setTimeout(() => {
    if (!inTurn) readEffort().catch(fail);
  }, 1000).unref();
  return {};
}

/** Task labels are display text only. Share a budget across a membership
 * snapshot so long descriptions can't crowd out later task identities. */
function taskLabel(text, budget) {
  if (typeof text !== "string") return undefined;
  const n = Math.min(1024, budget.left);
  if (!n) return undefined;
  const kept = text.length > n ? text.slice(0, n - 1).replace(/[\uD800-\uDBFF]$/, "") + "…" : text;
  budget.left -= kept.length;
  return kept.toWellFormed();
}

/** Keep patches sparse. In particular an absent description doesn't
 * clear the assignment that came with the start of this run. */
function taskFields(e) {
  const budget = { left: 64 * 1024 };
  switch (e.subtype) {
    case "background_tasks_changed":
      return {
        tasks: e.tasks.map(({ task_id, run_id, parent_task_id, ambient, task_type, subagent_type, description }) => ({
          task_id, run_id, parent_task_id, ambient, task_type,
          subagent_type: taskLabel(subagent_type, budget),
          description: taskLabel(description, budget),
        })),
      };
    case "task_updated":
      return { description: taskLabel(e.patch?.description, budget) };
    case "task_started":
    case "task_progress":
    case "task_notification":
      return {
        description: taskLabel(e.description, budget),
        subagent_type: taskLabel(e.subagent_type, budget),
        spawn_depth: e.spawn_depth,
        last_tool_name: taskLabel(e.last_tool_name, budget),
        // A failed task's summary may repeat the provider error.
        summary: e.status === "failed" ? undefined : taskLabel(e.summary, budget),
        tool_uses: e.usage?.tool_uses,
        duration_ms: e.usage?.duration_ms ?? e.duration_ms,
        reason: e.subtype === "task_notification" ? e.reason : undefined,
      };
    default:
      return {};
  }
}

/** A hook can deny a tool without a live permission event. Keep an
 * explicit empty list distinct from missing evidence. Bound the frame
 * by keeping recent calls, but preserve whether an earlier refusal
 * lacked a safety check. Omit private inputs and call IDs. Without an
 * agent ID, a child's call can be mistaken for the root's. */
function denialFields(denials) {
  if (!Array.isArray(denials)) return {};
  const cut = Math.max(0, denials.length - 256);
  let unchecked_omitted = false;
  for (let i = 0; i < cut; i++) {
    if (denials[i]?.auto_mode_unchecked !== undefined) {
      unchecked_omitted = true;
      break;
    }
  }
  const permission_denials = denials.slice(cut).map((denial) => {
    const reason = denial?.auto_mode_unchecked;
    return {
      auto_mode_unchecked: reason === undefined || ["no_check_in_session", "no_verdict", "nobody_to_ask"].includes(reason)
        ? reason
        : "unknown",
    };
  });
  return { permission_denials, denials_omitted: cut, unchecked_omitted };
}

/** What a UserPromptSubmit hook said when it kept a prompt from starting
 * a turn. Claude puts that in the result's text, which normally repeats
 * the reply and stays here. Forward it only for the documented shape, so
 * its presence also says that no turn ran. Rust checks the rest again,
 * and that the result names the open turn's prompt.
 *
 * The message can end with a copy of the prompt. Only its start is ever
 * shown, so cut it well past that rather than let a long one end the
 * Query by exceeding the frame limit. */
function blockFields(e) {
  if (e.subtype !== "success" || e.is_error !== false || e.num_turns !== 0 || e.terminal_reason != null ||
      e.local_command != null || typeof e.user_message_uuid !== "string" || typeof e.result !== "string") {
    return {};
  }
  return { hook_message: e.result.slice(0, 16 * 1024).toWellFormed() };
}

// The SDK forwards this event but leaves it out of its message types. The
// notice that a hook blocked a message follows the end of that message's
// own life and doesn't name it.
let lastCompleted;

/** The same for a message that came during a turn. The turn goes on, so
 * there is no result to say it. A message that started a turn gets both. */
function blockedFields(e) {
  if (e.subtype !== "informational" || e.prompt_submit_outcome?.kind !== "blocked_by_hook" ||
      typeof e.content !== "string" || lastCompleted === undefined) {
    return {};
  }
  return { user_message_uuid: lastCompleted, hook_message: e.content.slice(0, 16 * 1024).toWellFormed() };
}

/** Select fields rather than forwarding SDK messages. Even initialization
 * includes account data, and errors may quote provider responses. */
function project(e) {
  const { type, subtype, session_id, uuid, parent_tool_use_id, agent_id, user_message_uuid, user_message_uuids } = e;
  const ids = { session_id, uuid, parent_tool_use_id, agent_id, user_message_uuid, user_message_uuids };
  switch (type) {
    case "conversation_reset":
      return { type, ...ids, new_conversation_id: e.new_conversation_id };
    case "result":
      return {
        type,
        ...ids,
        subtype,
        is_error: e.is_error,
        startup_failure_reason: e.startup_failure_reason,
        stop_reason: e.stop_reason,
        terminal_reason: e.terminal_reason,
        queued_turn_count: e.queued_turn_count,
        origin: e.origin?.kind,
        local_command: e.local_command,
        resume_reason: e.resume_reason,
        isReplay: e.isReplay,
        origin_run_id: e.origin?.kind === "task-notification" ? e.origin.runId : undefined,
        result_index: e.result_index,
        ...denialFields(e.permission_denials),
        ...blockFields(e),
      };
    case "system":
      return {
        type,
        ...ids,
        subtype,
        permissionMode: e.permissionMode,
        model: e.model,
        cwd: e.cwd,
        status: subtype === "task_updated" ? e.patch?.status : e.status,
        state: e.state,
        effort: e.effort,
        scope: e.scope,
        original_model: e.original_model,
        // Explain a long retry without forwarding account details.
        waiting_for_limit: subtype === "api_retry" && e.usage_limit != null ? true : undefined,
        fallback_model: e.fallback_model,
        retracted_message_uuids: subtype === "model_refusal_fallback" ? e.retracted_message_uuids : undefined,
        clear: subtype === "commands_changed" ? clear : undefined,
        compact: subtype === "commands_changed" ? compact : undefined,
        trigger: subtype === "compact_boundary" ? e.compact_metadata?.trigger : undefined,
        isReplay: subtype === "compact_boundary" ? e.isReplay : undefined,
        task_id: e.task_id,
        run_id: e.run_id,
        parent_task_id: e.parent_task_id,
        ambient: e.ambient,
        is_backgrounded: subtype === "task_updated" ? e.patch?.is_backgrounded : e.is_backgrounded,
        task_type: e.task_type,
        tool_use_id: e.tool_use_id,
        ...taskFields(e),
        ...blockedFields(e),
      };
    case "tool_progress": {
      // Progress can be a heartbeat or a child's retry. Neither
      // is a command result. Keep provider error details private.
      const retry = e.subagent_retry;
      return {
        type,
        ...ids,
        tool_use_id: e.tool_use_id,
        elapsed_time_seconds: e.elapsed_time_seconds,
        heartbeat: e.heartbeat,
        task_id: e.task_id,
        subagent_retry: retry && { agent_id: retry.agent_id, attempt: retry.attempt, max_retries: retry.max_retries },
      };
    }
    case "stream_event": {
      const { type: kind, index, message, content_block, delta } = e.event;
      // Completed assistant blocks share a message ID and carry no
      // stream index. Preserve the opening of even an empty text block
      // so Rust can match the completion without counting hidden blocks.
      // Neither thinking nor a tool's partial JSON is reply text.
      let text;
      if (kind === "content_block_start" && content_block?.type === "text") {
        text = content_block.text.toWellFormed();
      } else if (kind === "content_block_delta" && delta?.type === "text_delta") {
        text = delta.text.toWellFormed();
      }
      return {
        type,
        ...ids,
        kind,
        index,
        message_id: message?.id,
        text,
      };
    }
    case "assistant":
    case "user": {
      const blocks = Array.isArray(e.message.content) ? e.message.content : [];
      const singleResult = type === "user" && blocks.filter((b) => b.type === "tool_result").length === 1;
      const budget = { left: 96 * 1024 };
      return {
        type,
        ...ids,
        message_id: e.message.id,
        origin: type === "user" ? e.origin?.kind : undefined,
        origin_run_id: type === "user" && e.origin?.kind === "task-notification" ? e.origin.runId : undefined,
        error: e.error,
        synthetic: e.isSynthetic,
        isReplay: type === "user" ? e.isReplay : undefined,
        supersedes: e.supersedes,
        aborted: e.aborted,
        blocks: blocks.flatMap((b) => {
          switch (b.type) {
            case "text":
              return type === "assistant" && !e.error ? [{ type: b.type, text: b.text.toWellFormed() }] : [];
            case "tool_use":
              return [{ type: b.type, id: b.id, name: b.name, input: b.input }];
            case "tool_result":
              return [{
                type: b.type,
                tool_use_id: b.tool_use_id,
                is_error: b.is_error,
                ...resultText(b.content, budget),
                ...resultFlags(singleResult ? e.tool_use_result : undefined),
              }];
            default:
              return [];
          }
        }),
      };
    }
    default:
      return { type: "unknown", name: /^[a-z_]{1,64}$/.test(type) ? type : undefined, ...ids };
  }
}

/** A display copy can precede the actual permission request. Keep the
 * identities even if the combined payload won't fit in one frame. */
function eventLine(event) {
  const frame = { type: "event", event };
  if (event.type !== "assistant" && event.type !== "stream_event") return encode(frame);
  try {
    const line = encode(frame);
    if (Buffer.byteLength(line) <= limit) return line;
  } catch {
    // A tool input can be too deeply nested or contain invalid Unicode.
  }
  for (const block of event.blocks ?? []) {
    if (block.type === "tool_use") {
      delete block.input;
      block.omitted = true;
    }
  }
  const line = encode(frame);
  if (Buffer.byteLength(line) <= limit) return line;
  for (const part of event.blocks ?? [event]) {
    if (part.text !== undefined) {
      delete part.text;
      part.omitted = true;
    }
  }
  return encode(frame);
}

/** Retire the interrupt target before publishing the event, even if
 * stdout then stalls. Any root result ends our exclusive claim. Rust
 * decides whether it actually proves success. An autonomous reply can
 * start even before the adapter receives the compact command. */
function observeRoot(event) {
  if (event.parent_tool_use_id != null || event.agent_id != null) return;
  if (event.type === "result" || event.type === "conversation_reset") {
    compactTarget = undefined;
  } else if (event.type === "assistant" || event.type === "stream_event") {
    compactTarget = undefined;
    if (event.type === "assistant" || event.event.type === "message_start") replySequence++;
  } else if (
    event.type === "tool_progress" ||
    (event.type === "user" && (event.origin?.kind === "task-notification" ||
      (!event.isSynthetic && event.uuid !== compactTarget))) ||
    (event.type === "system" && event.subtype === "compact_boundary" &&
      (event.compact_metadata?.trigger !== "manual" || event.isReplay || event.session_id !== session))
  ) {
    compactTarget = undefined;
  }
}

/** Drain events during initialization too. A startup refusal can be the
 * only useful reply the CLI sends. */
async function events() {
  for await (const event of live) {
    if (stopping) return;
    observeRoot(event);
    if (event.type === "command_lifecycle" && event.state === "completed") lastCompleted = resultId(event.command_uuid);
    if (event.type === "system" && event.parent_tool_use_id == null && event.agent_id == null) {
      if (session === undefined && event.subtype === "init" && event.session_id !== previousSession) {
        session = event.session_id;
      }
      if (event.subtype === "commands_changed" && event.session_id === session) {
        clear = hasClear(event.commands);
        compact = hasCompact(event.commands);
      }
    }
    // A user can click a stale button while the reset is still on its
    // way through the host journal. Retire its authority at the source.
    if (event.type === "conversation_reset") {
      // The reset names a conversation. Only init names the next session.
      previousSession = session;
      session = undefined;
      // The supervisor forgets the effort with the conversation. An
      // answer about the old one mustn't bring it back.
      effortRead++;
      hooked = false;
      for (const { finish } of callbacks.values()) finish("deny");
    }
    if (!writeLine(eventLine(project(event)))) await once(process.stdout, "drain");
    // Ask at both ends of a turn. A skill's own level ends with the turn,
    // and the next one can run on another model. Ask only after writing
    // the event, since the supervisor drops the effort on a new model.
    const root = event.parent_tool_use_id == null && event.agent_id == null && event.session_id === session;
    if (root && (event.type === "result" || (event.type === "system" && event.subtype === "init"))) {
      inTurn = event.type !== "result";
      // Hooks don't wait for this stream. A slow reader can see the start
      // of a turn after its first hook, which then still has the last word.
      if (!inTurn) hooked = false;
      readEffort().catch(fail);
    } else if (root && event.type === "system" && event.fallback_model != null && event.scope !== "local") {
      // An answer on its way is about the model this turn just left.
      effortRead++;
    }
  }
  if (!stopping) fail();
}

async function run() {
  let sdk;
  let sdkVersion;
  let folder;
  for await (const c of commands()) {
    if (stopping) break;
    if (!sdk) {
      if (c.op === "probe") {
        write(await probe(c));
        return stop(0);
      }
      if (c.op !== "load") throw Error();
      if (!checkFolder(c.cwd, "load_failed")) return stop(1);
      folder = c.cwd;
      let loaded;
      try {
        loaded = await load(c.root);
      } catch (error) {
        const reason = error instanceof InvalidPath ? error.reason : error?.code === "ENOENT" ? "missing" : "invalid";
        write({ type: "load_failed", reason });
        return stop(1);
      }
      if (stopping) break;
      sdk = loaded.sdk;
      sdkVersion = loaded.version;
      write({ type: "loaded", version: loaded.version, ...await lookup(sdk, c) });
    } else if (!live) {
      if (c.op !== "open" || !isAbsolute(c.cli) || !["auto", "bypassPermissions"].includes(c.mode)) throw Error();
      if (c.cwd !== folder) {
        write({ type: "open_failed", reason: "folder" });
        return stop(1);
      }
      if (!checkFolder(folder, "open_failed")) return stop(1);
      opening = true;
      session = c.resume ?? c.session;
      const observer = { hooks: [observeEffort] };
      live = sdk.query({
        prompt: prompts(),
        options: {
          cwd: c.cwd,
          pathToClaudeCodeExecutable: c.cli,
          ...(c.resume ? { resume: c.resume } : { sessionId: c.session }),
          env: {
            ...process.env,
            CLAUDE_CODE_STARTUP_FAILURE_RESULTS: "1",
            CLAUDE_CODE_BG_TASKS_REPORT_RUNNING: "0",
            CLAUDE_CODE_EMIT_SESSION_STATE_EVENTS: "1",
          },
          settingSources: ["user", "project", "local"],
          systemPrompt: { type: "preset", preset: "claude_code", append: c.append, snapshot: false },
          model: c.model,
          effort: c.effort,
          permissionMode: c.mode,
          allowDangerouslySkipPermissions: c.mode === "bypassPermissions",
          disallowedTools: c.exclude,
          hooks: {
            // A tool call names the level of the request that made it. The
            // finished batch names the next request's, which a skill can have
            // changed. Stop covers a turn without tools.
            PreToolUse: [observer],
            PostToolBatch: [observer],
            Stop: [observer],
            ConfigChange: [{ hooks: [observeConfig] }],
            // canUseTool only sees calls that would ask for permission.
            // Apply the host's exclusion even when Claude needs no answer.
            ...(c.exclude_isolation ? {
              // An agent definition can request a worktree without putting
              // isolation in the tool input. Fail creation at the SDK boundary.
              WorktreeCreate: [{
                onFailure: "block",
                hooks: [async () => {
                  throw Error("Farhelm doesn't support worktree isolation.");
                }],
              }],
              PreToolUse: [{
                matcher: "^Agent$",
                onFailure: "block",
                hooks: [async ({ tool_input }) => {
                  if (tool_input.isolation === undefined) return {};
                  return {
                    hookSpecificOutput: {
                      hookEventName: "PreToolUse",
                      permissionDecision: "deny",
                      permissionDecisionReason: "Farhelm doesn't support isolated child agents.",
                    },
                  };
                }],
              }, observer],
            } : {}),
          },
          includePartialMessages: true,
          // Claude repeats each message when it reads it. For one that came
          // during a turn nothing else says so before the turn's result.
          extraArgs: { "replay-user-messages": null },
          canUseTool,
          stderr: () => {},
        },
      });
      events().catch(fail);
      const init = await live.initializationResult();
      if (stopping) return;
      const models = init.models.map(
        ({ value, resolvedModel, supportsAutoMode, supportedEffortLevels }) => ({
          value,
          resolvedModel,
          supportsAutoMode,
          supportedEffortLevels,
        }),
      );
      // The default catalog entry can differ from the current context's
      // model. Summary needs no per-category token counting requests.
      summary = typeof live.getContextUsage === "function" &&
        supportsSummary(sdkVersion, 0, 3) && supportsSummary(init.claude_code_version, 2, 1);
      const { model: active, totalTokens, rawMaxTokens } = await readSummary();
      if (stopping) return;
      clear ??= hasClear(init.commands);
      compact ??= hasCompact(init.commands);
      const hooks = init.hooks_applied === true && init.hook_on_failure_supported === true;
      write({
        type: "catalog", version: init.claude_code_version, models, active, hooks, clear,
        summary, totalTokens, rawMaxTokens, compact: summary && compact,
      });
      opening = false;
      readEffort().catch(fail);
    } else if (c.op === "auto") {
      const response = await live.setPermissionMode("auto").catch(() => null);
      write({ type: "mode", mode: response?.mode, refused: response === null });
    } else if (c.op === "summary") {
      requestSummary(c.id);
    } else if (c.op === "send" || c.op === "clear" || c.op === "compact") {
      // commands_changed replaces the SDK's full list. A removal can be
      // in the journal while the supervisor still sees the previous list.
      compactTarget = undefined;
      if (c.op === "compact" && (!summary || !compact || !session || c.session !== session ||
        !wake || callbacks.size || c.reply_sequence !== replySequence)) {
        write({ type: "compact_refused", id: c.id });
        continue;
      }
      if (c.op === "clear" && !clear) {
        write({ type: "clear_refused", id: c.id });
        continue;
      }
      if (c.op === "compact") {
        // No await between checking the stream position, ordering
        // this marker after prior output, and handing off to the SDK.
        compactTarget = c.id;
        write({ type: "compact_started", id: c.id });
      }
      deliver({
        type: "user",
        uuid: c.id,
        session_id: c.session,
        parent_tool_use_id: null,
        message: { role: "user", content: c.op === "send" ? c.text : c.op === "clear" ? "/clear" : "/compact" },
        // Approving an agent's launch doesn't make its first prompt human.
        ...(c.op === "send" && c.synthetic === true ? { isSynthetic: true } : { origin: { kind: "human" } }),
        priority: "next",
        ...(c.op === "send" ? { client_composed: true } : {}),
      });
    } else if (c.op === "background") {
      if (!Array.isArray(c.ids)) throw Error();
      // Claude answers once the tool has moved. Keep reading commands.
      background(c.ids).catch(fail);
    } else if (c.op === "reply") {
      const pending = callbacks.get(c.id);
      const behavior = pending?.finish(c.action, c.answers);
      write({ type: "reply", id: c.id, found: !!pending, behavior });
    } else if (c.op === "interrupt" || c.op === "compact_interrupt") {
      if (c.op === "compact_interrupt" && (!compactTarget || c.id !== compactTarget)) {
        write({ type: "interrupt", failed: true });
        continue;
      }
      const receipt = await live.interrupt().catch(() => null);
      write({ type: "interrupt", queued: receipt?.still_queued, failed: receipt === null });
    } else {
      throw Error();
    }
  }
  stop(0);
}

run().catch(fail);
