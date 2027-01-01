// Run the versioned adapter with a private global package. Observe what
// the Query actually receives as well as what the supervisor would see.
import assert from "node:assert/strict";
import { spawn } from "node:child_process";
import { randomUUID } from "node:crypto";
import { once } from "node:events";
import { mkdir, mkdtemp, readFile, realpath, rm, symlink, writeFile } from "node:fs/promises";
import { tmpdir } from "node:os";
import { dirname, join } from "node:path";
import { createInterface } from "node:readline";
import { test } from "node:test";
import { fileURLToPath } from "node:url";

const adapter = fileURLToPath(new URL("./claude-v3.mjs", import.meta.url));
const builtin = { name: "compact", builtin: true };
const timeout = { timeout: 10000 };

/** The summary can finish after a later turn. Use an interrupt as a
 * deterministic release signal so the tests can choose which wins. */
const peer = `
import { appendFileSync } from "node:fs";
import { randomUUID } from "node:crypto";
export function getSessionInfo() {}
export function query({ prompt, options }) {
  const session_id = options.sessionId;
  const record = (data) => appendFileSync(settings.log ?? "calls", JSON.stringify(data) + "\\n");
  let reads = 0;
  let release;
  record("query");
  return {
    async initializationResult() {
      return { claude_code_version: settings.version ?? "2.1.358", models: [], commands: settings.commands };
    },
    getContextUsage: settings.missing ? undefined : async function (opts) {
      record(opts);
      const index = reads++;
      if (index === 1 && settings.hang) await new Promise(resolve => release = resolve);
      if (index === 1 && settings.reject) throw Error("private");
      return {
        model: "active", totalTokens: [40877,8743,8725][index], rawMaxTokens: 400000,
        maxTokens: 1, percentage: 99, categories: ["private"], apiUsage: { input_tokens: 100 }
      };
    },
    async interrupt() {
      record("interrupt");
      release?.();
      return {still_queued: []};
    },
    close() {},
    async *[Symbol.asyncIterator]() {
      const change = commands => ({ type: "system", subtype: "commands_changed", session_id, commands });
      const autonomous = () => ({
        type: "assistant", session_id, uuid: randomUUID(), message: { id: "unrelated", content: [] }
      });
      if (settings.early) yield change(settings.early);
      let result_index = 0;
      for await (const message of prompt) {
        record(message);
        const content = message.message.content;
        // The documented ending of a blocked prompt, or a variation on it.
        if (content === "block") {
          for (const change of settings.blocks) {
            const result = { type:"result", subtype:"success", is_error:false, num_turns:0, session_id,
              uuid:randomUUID(), result_index:result_index++, user_message_uuid:message.uuid, result:"private",
              ...change };
            for (const key in result) if (result[key] === "absent") delete result[key];
            yield result;
          }
          continue;
        }
        const replay = content === "replay" && autonomous();
        if (replay) yield replay;
        if (content === "ask") {
          await options.canUseTool("Write", {}, {
            signal: new AbortController().signal, toolUseID: "tool", requestId: "pending"
          });
        }
        if (content === "change") yield change(settings.changed);
        const compact = content === "/compact" && !("client_composed" in message);
        if (compact) {
          if (settings.beforeResult === "reset") {
            yield { type:"conversation_reset", session_id, new_conversation_id:randomUUID() };
            continue;
          }
          if (settings.beforeResult === "reply") {
            yield autonomous();
            continue;
          }
          yield { type:"system", subtype:"compact_boundary", session_id, uuid:randomUUID(),
            compact_metadata:{ trigger:"manual", pre_tokens:40877, post_tokens:1383 } };
          if (settings.beforeResult === "hold") continue;
          yield { type:"user", session_id, message:{content:"private summary"}, isSynthetic:true };
        }
        yield { type:"result", subtype:"success", is_error:false, session_id, uuid:randomUUID(),
          result_index:result_index++, user_message_uuid:message.uuid, result:"private",
          ...(compact ? {local_command:"compact", num_turns:0} : {}) };
        if (settings.autonomous) yield autonomous();
        if (replay) {
          yield replay;
          yield {type:"stream_event", session_id, uuid:randomUUID(), event:{type:"message_stop"}};
        }
      }
    }
  };
}`;

/** Keep one child and its exact SDK call log per test. A wrapper can
 * change HOME, so the fixture supplies its own outside the project. */
async function open(t, settings = {}) {
  const base = await realpath(await mkdtemp(join(tmpdir(), "claude-v3-")));
  let child, closed;
  t.after(async () => {
    try {
      if (child?.exitCode === null && child.signalCode === null) child.kill("SIGKILL");
      await closed;
    } finally {
      await rm(base, { recursive: true, force: true });
    }
  });
  const cwd = join(base, "project");
  const root = join(base, "global");
  const name = "@anthropic-ai/claude-agent-sdk";
  const dir = join(root, name);
  await mkdir(cwd);
  await mkdir(dir, { recursive: true });
  const version = settings.sdk ?? "0.3.358";
  const metadata = { name, version, exports: { ".": { default: "./sdk.mjs" } } };
  await writeFile(join(dir, "package.json"), JSON.stringify(metadata));
  const config = JSON.stringify({ commands: [builtin], ...settings });
  await writeFile(join(dir, "sdk.mjs"), `const settings = ${config};\n${peer}`);
  child = spawn(process.execPath, [adapter], { cwd, env: { HOME: base } });
  closed = once(child, "close");
  const lines = createInterface({ input: child.stdout })[Symbol.asyncIterator]();
  const session = randomUUID();
  const send = (op, fields = {}) => {
    assert.equal(child.exitCode, null);
    assert.equal(child.signalCode, null);
    child.stdin.write(JSON.stringify({ v: 3, op, ...fields }) + "\n");
  };
  const next = async (type) => {
    const line = await lines.next();
    assert.equal(line.done, false, `adapter ended before ${type}`);
    const frame = JSON.parse(line.value);
    assert.equal(frame.v, 3);
    assert.equal(frame.type, type);
    return frame;
  };
  send("load", { cwd, root });
  assert.deepEqual(await next("loaded"), { v: 3, type: "loaded", version });
  send("open", { session, cwd, cli: process.execPath, mode: "auto" });
  if (settings.early) assert.equal((await next("event")).event.subtype, "commands_changed");
  const catalog = await next("catalog");
  const calls = async () => (await readFile(join(cwd, "calls"), "utf8")).trim().split("\n").map(line => JSON.parse(line));
  return { send, next, session, catalog, calls };
}

/** The launcher falls back to home, where most people also keep npm's
 * global packages and Claude itself. v1 took both the folder and those
 * tools for the project's and refused. A session there must run the
 * installed tools, yet still pass over a copy in the folder's own
 * node_modules even when PATH lists it first. Go on to open the Query
 * with what readiness returned, since the live process checks again.
 *
 * Every case runs with a wrapper's HOME that isn't the user's. It must not
 * hide the user's tools at home, and a project that holds the wrapper's
 * HOME must not get to supply its own Claude. A home can also be a link
 * that leads out of the folder above it. */
for (const place of ["home", "the folder above home", "the folder above a linked home", "the root folder", "a project holding HOME"]) {
  test(`in ${place} only installed tools run`, timeout, async (t) => {
    const base = await realpath(await mkdtemp(join(tmpdir(), "claude-v3-home-")));
    const children = [];
    t.after(async () => {
      for (const { child, closed } of children) {
        if (child.exitCode === null && child.signalCode === null) child.kill("SIGKILL");
        await closed;
      }
      await rm(base, { recursive: true, force: true });
    });
    const home = join(base, "user");
    const project = join(base, "project");
    const links = join(base, "links");
    const cwd = {
      home,
      "the folder above home": base,
      "the folder above a linked home": links,
      "the root folder": "/",
    }[place] ?? project;
    const userHome = cwd === links ? join(links, "user") : home;
    const wrapperHome = join(cwd === project ? project : base, "wrapper");
    await mkdir(wrapperHome, { recursive: true });
    const global = join(home, ".npm-global/lib/node_modules");
    const sdk = join(global, "@anthropic-ai/claude-agent-sdk");
    await mkdir(sdk, { recursive: true });
    await writeFile(join(sdk, "package.json"),
      JSON.stringify({ name: "@anthropic-ai/claude-agent-sdk", version: "0.3.358", exports: { ".": { default: "./sdk.mjs" } } }));
    // The fake logs to its working folder by default, which can't be written here for "/".
    const config = JSON.stringify({ commands: [builtin], log: join(base, "calls") });
    await writeFile(join(sdk, "sdk.mjs"), `const settings = ${config};\n${peer}`);
    // ~/.local/bin/claude is normally a link into a folder of versions.
    const bin = join(home, ".local/bin");
    const installed = join(home, ".local/share/claude/2.1.354");
    await mkdir(bin, { recursive: true });
    await mkdir(links);
    await symlink(home, join(links, "user"));
    await mkdir(dirname(installed), { recursive: true });
    await writeFile(installed, "#!/bin/sh\necho 2.1.354\n", { mode: 0o700 });
    await symlink(installed, join(bin, "claude"));
    await writeFile(join(bin, "npm"), '#!/bin/sh\necho "$GLOBAL"\n', { mode: 0o700 });
    // Nothing may be written to the real root, so only the other places
    // get a project copy to pass over.
    const copies = join(cwd, "node_modules");
    const decoys = [join(copies, ".bin"), ...(cwd === project ? [join(project, "bin")] : [])];
    if (cwd !== "/") {
      for (const dir of decoys) {
        await mkdir(dir, { recursive: true });
        for (const name of ["npm", "claude"]) {
          await writeFile(join(dir, name), "#!/bin/sh\nexit 44\n", { mode: 0o700 });
        }
      }
    }
    const start = (root = global) => {
      const env = { HOME: wrapperHome, PATH: [...decoys, join(userHome, ".local/bin")].join(":"), GLOBAL: root };
      const child = spawn(process.execPath, [adapter], { cwd, env });
      children.push({ child, closed: once(child, "close") });
      const lines = createInterface({ input: child.stdout })[Symbol.asyncIterator]();
      return async (op, fields) => {
        child.stdin.write(JSON.stringify({ v: 3, op, cwd, ...fields }) + "\n");
        return JSON.parse((await lines.next()).value);
      };
    };
    const ready = await start()("probe", { home: userHome });
    assert.deepEqual(ready, {
      v: 3, type: "ready", root: global, cli: join(bin, "claude"), cliVersion: "2.1.354",
      node: process.versions.node, version: "0.3.358",
    });
    const live = start();
    assert.deepEqual(await live("load", { root: ready.root }), { v: 3, type: "loaded", version: "0.3.358" });
    assert.equal((await live("open", { session: randomUUID(), cli: ready.cli, mode: "auto" })).type, "catalog");
    if (cwd !== "/") {
      assert.deepEqual(await start(copies)("probe", { home: userHome }), { v: 3, type: "unavailable", reason: "sdk" });
    }
  });
}

const summary = { detail: "summary" };

// The first request was admitted before the supervisor saw this reply.
// A replay after the result and a trailing stop must not keep the Query
// busy once the supervisor catches up and makes a fresh choice.
test("compact refuses unseen replies without blocking later choices", timeout, async (t) => {
  const { send, next, session, calls, catalog } = await open(t);
  assert.equal(catalog.compact, true);
  send("send", { session, id: randomUUID(), text: "replay" });
  const first = (await next("event")).event;
  assert.equal(first.type, "assistant");
  assert.equal((await next("event")).event.type, "result");
  assert.deepEqual((await next("event")).event, first);
  assert.equal((await next("event")).event.kind, "message_stop");
  const stale = randomUUID();
  send("compact", { session, id: stale, reply_sequence: 0 });
  assert.equal((await next("compact_refused")).id, stale);
  assert.equal((await calls()).length, 3);
  const id = randomUUID();
  send("compact", { session, id, reply_sequence: 2 });
  assert.equal((await next("compact_started")).id, id);
  assert.equal((await next("event")).event.trigger, "manual");
  assert.equal((await calls()).length, 4);
});

// The host may have journaled a terminal result or a refusal before
// Farhelm receives it. A delayed Stop must leave autonomous work alone.
test("late compact interrupts never reach another turn", timeout, async (t) => {
  for (const beforeResult of ["complete", "refused", "reset", "reply"]) {
    const { send, next, session, calls, catalog } = await open(t, {
      beforeResult, autonomous: true, changed: [],
    });
    assert.equal(catalog.compact, true);
    const id = randomUUID();
    if (beforeResult === "refused") {
      send("send", { session, id: randomUUID(), text: "change" });
      assert.equal((await next("event")).event.compact, false);
      assert.equal((await next("event")).event.type, "result");
      assert.equal((await next("event")).event.message_id, "unrelated");
      send("compact", { session, id, reply_sequence: 0 });
      assert.equal((await next("compact_refused")).id, id);
    } else {
      send("compact", { session, id, reply_sequence: 0 });
      assert.equal((await next("compact_started")).id, id);
      if (beforeResult === "complete") {
        assert.equal((await next("event")).event.trigger, "manual");
        assert.equal((await next("event")).event.synthetic, true);
        assert.equal((await next("event")).event.user_message_uuid, id);
        assert.equal((await next("event")).event.message_id, "unrelated");
      } else if (beforeResult === "reset") {
        assert.equal((await next("event")).event.type, "conversation_reset");
      } else {
        assert.equal((await next("event")).event.message_id, "unrelated");
      }
    }
    send("compact_interrupt", { id });
    assert.deepEqual(await next("interrupt"), { v: 3, type: "interrupt", failed: true });
    assert.equal((await calls()).includes("interrupt"), false);
  }
});

// A boundary is not terminal. A stale target must leave the right
// command interruptible until Claude emits its own result.
test("compact interrupts require the active SDK input ID", timeout, async (t) => {
  const { send, next, session, calls } = await open(t, { beforeResult: "hold" });
  const id = randomUUID();
  send("compact", { session, id, reply_sequence: 0 });
  assert.equal((await next("compact_started")).id, id);
  const { event } = await next("event");
  assert.equal(event.trigger, "manual");
  assert.notEqual(event.uuid, id);
  send("compact_interrupt", { id: event.uuid });
  assert.equal((await next("interrupt")).failed, true);
  assert.equal((await calls()).includes("interrupt"), false);
  send("compact_interrupt", { id });
  assert.deepEqual(await next("interrupt"), { v: 3, type: "interrupt", failed: false, queued: [] });
  assert.deepEqual((await calls()).slice(3), ["interrupt"]);
});

// An explicit command ends without a normal assistant turn. Its boundary
// has an independent UUID, and neither it nor result text supplies usage.
test("manual compact uses one Query and summary detail", timeout, async (t) => {
  const { catalog, session, send, next, calls } = await open(t);
  assert.deepEqual(catalog, {
    v: 3, type: "catalog", version: "2.1.358", models: [], active: "active", hooks: false,
    clear: false, compact: true, summary: true, totalTokens: 40877, rawMaxTokens: 400000,
  });
  const id = randomUUID();
  send("compact", { session, id, reply_sequence: 0, text: "ignored" });
  assert.equal((await next("compact_started")).id, id);
  const boundary = (await next("event")).event;
  assert.ok(boundary.uuid);
  assert.notEqual(boundary.uuid, id);
  assert.deepEqual(boundary, {
    type: "system", subtype: "compact_boundary", trigger: "manual", session_id: session, uuid: boundary.uuid,
  });
  assert.deepEqual((await next("event")).event, { type: "user", session_id: session, synthetic: true, blocks: [] });
  const result = (await next("event")).event;
  assert.deepEqual(result, {
    type: "result", subtype: "success", is_error: false, local_command: "compact", result_index: 0,
    session_id: session, user_message_uuid: id, uuid: result.uuid,
  });
  // No competing work yet. The result alone retires the target.
  send("compact_interrupt", { id });
  assert.equal((await next("interrupt")).failed, true);
  send("summary", { id: "after" });
  assert.deepEqual(await next("summary"), {
    v: 3, type: "summary", id: "after", model: "active", totalTokens: 8743, rawMaxTokens: 400000,
  });
  const literal = randomUUID();
  send("send", { session, id: literal, text: "/compact" });
  const reply = (await next("event")).event;
  assert.equal(reply.user_message_uuid, literal);
  assert.equal(reply.result_index, 1);
  assert.equal(reply.local_command, undefined);
  send("summary", { id: "later" });
  assert.equal((await next("summary")).totalTokens, 8725);
  const command = {
    type: "user", uuid: id, session_id: session, parent_tool_use_id: null, priority: "next",
    message: { role: "user", content: "/compact" }, origin: { kind: "human" },
  };
  assert.deepEqual(await calls(), [
    "query", summary, command, summary, { ...command, uuid: literal, client_composed: true }, summary,
  ]);
});

// Ensure both startup and dispatch check the latest unambiguous built-in.
// Refusing must leave the iterator ready for the next literal message.
test("compact requires a unique live built-in", timeout, async (t) => {
  for (const changed of [
    [], [{ name: "compact" }], [builtin, builtin], [builtin, { name: "compact" }],
    [{ name: "other", builtin: true, aliases: ["compact"] }], [builtin, { name: "other", aliases: ["compact"] }],
  ]) {
    const { catalog, send, next, session, calls } = await open(t, { changed });
    assert.equal(catalog.compact, true);
    send("send", { session, id: randomUUID(), text: "change" });
    assert.equal((await next("event")).event.compact, false);
    assert.equal((await next("event")).event.result_index, 0);
    send("compact", { session, id: "removed", reply_sequence: 0 });
    assert.deepEqual(await next("compact_refused"), { v: 3, type: "compact_refused", id: "removed" });
    send("send", { session, id: "literal", text: "/compact", synthetic: true });
    assert.equal((await next("event")).event.user_message_uuid, "literal");
    const log = await calls();
    assert.equal(log.length, 4);
    assert.equal(log[3].client_composed, true);
    assert.equal(log[3].isSynthetic, true);
    assert.equal(log[3].origin, undefined);
  }
});

// The stream can outrun initialization. A stale init list must not
// overwrite a command removal that is already in the host's journal.
test("early removal wins over initialization", timeout, async (t) => {
  const { catalog, send, next, session } = await open(t, { early: [] });
  assert.equal(catalog.compact, false);
  send("compact", { session, id: "removed", reply_sequence: 0 });
  assert.equal((await next("compact_refused")).id, "removed");
});

// Without summary support a default read could send counting requests.
test("unsupported summary never falls back to full", timeout, async (t) => {
  for (const settings of [{ missing: true }, { version: "2.1.200" }, { sdk: "0.3.256" }]) {
    const { catalog, calls } = await open(t, settings);
    assert.equal(catalog.compact, false);
    assert.equal(catalog.summary, false);
    assert.deepEqual(await calls(), ["query"]);
  }
});

// While awaiting a passive read the adapter still owes the SDK a tool
// decision. A late reply must never appear under the next request's ID.
test("a hung summary cannot block prompts or approvals", timeout, async (t) => {
  const { send, next, session, calls } = await open(t, { hang: true });
  send("summary", { id: "hung" });
  send("send", { session, id: "later", text: "ask" });
  const { id } = await next("request");
  send("reply", { id, action: "deny" });
  assert.equal((await next("reply")).behavior, "deny");
  assert.equal((await next("event")).event.user_message_uuid, "later");
  assert.deepEqual(await next("summary"), { v: 3, type: "summary", id: "hung" });
  send("summary", { id: "new" });
  send("interrupt");
  await next("interrupt");
  assert.deepEqual(await next("summary"), {
    v: 3, type: "summary", id: "new", model: "active", totalTokens: 8725, rawMaxTokens: 400000,
  });
  assert.deepEqual((await calls()).slice(4), ["interrupt", summary]);
});

// Provider failures can contain account data. Return only the request ID
// and let the next successful result refresh the meter.
test("a rejected read loses only its own sample", timeout, async (t) => {
  const { send, next } = await open(t, { reject: true });
  send("summary", { id: "failed" });
  assert.deepEqual(await next("summary"), { v: 3, type: "summary", id: "failed" });
  send("summary", { id: "new" });
  assert.equal((await next("summary")).totalTokens, 8725);
});

// Ordinary result text repeats the reply, so it must stay in the adapter.
// Only a block's message may leave. Each variation differs from the
// documented shape in one way, as would a local command or a real turn.
test("only a blocked prompt's message is forwarded", timeout, async (t) => {
  const heading = "UserPromptSubmit operation blocked by hook:\n";
  const long = heading + "\u{1F600}".repeat(20000);
  const blocks = [
    { result: heading + "No copy please." }, { result: "" }, { result: long }, { terminal_reason: null },
    { subtype: "error_during_execution", errors: ["private"] }, { is_error: true, errors: ["private"] }, { is_error: "absent" }, { num_turns: 1 },
    { num_turns: "absent" }, { terminal_reason: "completed" }, { local_command: "compact" },
    { user_message_uuid: "absent" }, { result: "absent" }, { result: ["private"] },
  ];
  const { send, next, session } = await open(t, { blocks });
  send("send", { session, id: randomUUID(), text: "block" });
  const events = [];
  for (const _ of blocks) events.push((await next("event")).event);
  assert.deepEqual(events.slice(0, 2).map(e => e.hook_message), [heading + "No copy please.", ""]);
  // An odd heading length puts the limit inside an emoji. The half left
  // over has to become a character that Rust can decode.
  const cut = events[2].hook_message;
  assert.equal(cut.length, 16 * 1024);
  assert.ok(cut.isWellFormed() && long.startsWith(cut.slice(0, -1)));
  assert.equal(events[3].hook_message, "private");
  for (const e of events.slice(4)) {
    assert.equal(e.type, "result");
    assert.equal("hook_message" in e, false);
    assert.equal(JSON.stringify(e).includes("private"), false);
  }
});
