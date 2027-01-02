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

const adapter = fileURLToPath(new URL("./claude-v5.mjs", import.meta.url));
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
  let asks = 0;
  let unhold;
  record("query");
  if (settings.options) record({ extraArgs: options.extraArgs });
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
    getSettings: settings.efforts && async function () {
      record({ asked: Date.now() });
      const answer = settings.efforts[asks++];
      if (answer === "hang") await new Promise(() => {});
      if (answer === "held") await new Promise(resolve => unhold = resolve);
      if (answer === "fail") throw Error("private");
      return {
        applied: { model: "active", effort: answer === "held" ? "stale" : answer },
        effective: { env: settings.settingsEnv }, private: "account"
      };
    },
    async backgroundTasks(id) {
      record({ background: id });
      if (settings.background === "fail") throw Error("private");
      if (settings.background === "hang") await new Promise(() => {});
      return settings.background !== "no";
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
        // Keep the next message from being taken until an interrupt.
        if (content === "gate") await new Promise(resolve => release = resolve);
        if (content === "repeat") {
          yield { ...message, session_id, isReplay: true };
        }
        for (const life of content.startsWith('{"lives"') ? JSON.parse(content).lives : []) {
          yield life.id
            ? { type: "command_lifecycle", session_id, uuid: randomUUID(), command_uuid: life.id, state: life.state }
            : { type: "system", subtype: "informational", session_id, uuid: randomUUID(), content: life.content,
              prompt_submit_outcome: life.outcome };
        }
        // Hooks run on the SDK's own reader, independent of this stream.
        if (content === "steps") {
          for (const step of settings.steps.shift()) {
            if (step.unhold) unhold();
            else if (step.hook) {
              const answers = [];
              for (const { matcher, hooks } of options.hooks[step.hook]) {
                if (!matcher) for (const hook of hooks) answers.push(await hook({ session_id, ...step }));
              }
              record({ answers, at: Date.now() });
            } else if (step.reset) {
              yield { type: "conversation_reset", session_id, new_conversation_id: randomUUID() };
            } else if (step.fallback) {
              yield { type: "system", subtype: "model_fallback", session_id, uuid: randomUUID(),
                original_model: "active", fallback_model: step.fallback, scope: step.scope };
            } else if (step.init) {
              yield { type: "system", subtype: "init", session_id, uuid: randomUUID(), model: "active", ...step };
            } else if (step.result) {
              yield { type: "result", subtype: "success", is_error: false, session_id, uuid: randomUUID(),
                result_index: result_index++, user_message_uuid: message.uuid, ...step };
            }
          }
          yield { type: "system", subtype: "steps_done" };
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
  const base = await realpath(await mkdtemp(join(tmpdir(), "claude-v5-")));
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
  child = spawn(process.execPath, [adapter], { cwd, env: { HOME: base, ...settings.env } });
  closed = once(child, "close");
  const lines = createInterface({ input: child.stdout })[Symbol.asyncIterator]();
  const session = randomUUID();
  const send = (op, fields = {}) => {
    assert.equal(child.exitCode, null);
    assert.equal(child.signalCode, null);
    child.stdin.write(JSON.stringify({ v: 5, op, ...fields }) + "\n");
  };
  // Effort reports come on their own clock. Keep them out of the way of
  // tests about other frames and in order for the ones about effort. Spell
  // out the model only if it isn't the one the peer starts with.
  const efforts = [];
  const next = async (type) => {
    let frame;
    do {
      const line = await lines.next();
      assert.equal(line.done, false, `adapter ended before ${type}`);
      frame = JSON.parse(line.value);
      assert.equal(frame.v, 5);
      if (frame.type === "effort") {
        efforts.push([...frame.model === "active" ? [] : [frame.model], frame.level].join(" "));
      }
    } while (frame.type === "effort" && type !== "effort");
    assert.equal(frame.type, type);
    return frame;
  };
  send("load", { cwd, root });
  assert.deepEqual(await next("loaded"), { v: 5, type: "loaded", version });
  send("open", { session, cwd, cli: process.execPath, mode: "auto", effort: "high", exclude_isolation: true });
  if (settings.early) assert.equal((await next("event")).event.subtype, "commands_changed");
  const catalog = await next("catalog");
  const calls = async () => (await readFile(join(cwd, "calls"), "utf8")).trim().split("\n").map(line => JSON.parse(line));
  // Run one batch of the peer's steps and return the efforts reported
  // along the way. By the time we have seen the last event and asked for
  // something else, an answer that could arrive has arrived.
  const steps = async () => {
    send("send", { session, id: randomUUID(), text: "steps" });
    while ((await next("event")).event.subtype !== "steps_done");
    send("interrupt");
    await next("interrupt");
    return efforts.splice(0);
  };
  return { send, next, session, catalog, calls, steps, efforts, child, closed };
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
    const base = await realpath(await mkdtemp(join(tmpdir(), "claude-v5-home-")));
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
        child.stdin.write(JSON.stringify({ v: 5, op, cwd, ...fields }) + "\n");
        return JSON.parse((await lines.next()).value);
      };
    };
    const ready = await start()("probe", { home: userHome });
    assert.deepEqual(ready, {
      v: 5, type: "ready", root: global, cli: join(bin, "claude"), cliVersion: "2.1.354",
      node: process.versions.node, version: "0.3.358",
    });
    const live = start();
    assert.deepEqual(await live("load", { root: ready.root }), { v: 5, type: "loaded", version: "0.3.358" });
    assert.equal((await live("open", { session: randomUUID(), cli: ready.cli, mode: "auto" })).type, "catalog");
    if (cwd !== "/") {
      assert.deepEqual(await start(copies)("probe", { home: userHome }), { v: 5, type: "unavailable", reason: "sdk" });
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
    assert.deepEqual(await next("interrupt"), { v: 5, type: "interrupt", failed: true });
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
  assert.deepEqual(await next("interrupt"), { v: 5, type: "interrupt", failed: false, queued: [] });
  assert.deepEqual((await calls()).slice(3), ["interrupt"]);
});

// An explicit command ends without a normal assistant turn. Its boundary
// has an independent UUID, and neither it nor result text supplies usage.
test("manual compact uses one Query and summary detail", timeout, async (t) => {
  const { catalog, session, send, next, calls } = await open(t);
  assert.deepEqual(catalog, {
    v: 5, type: "catalog", version: "2.1.358", models: [], active: "active", hooks: false,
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
    v: 5, type: "summary", id: "after", model: "active", totalTokens: 8743, rawMaxTokens: 400000,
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
    assert.deepEqual(await next("compact_refused"), { v: 5, type: "compact_refused", id: "removed" });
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
  assert.deepEqual(await next("summary"), { v: 5, type: "summary", id: "hung" });
  send("summary", { id: "new" });
  send("interrupt");
  await next("interrupt");
  assert.deepEqual(await next("summary"), {
    v: 5, type: "summary", id: "new", model: "active", totalTokens: 8725, rawMaxTokens: 400000,
  });
  assert.deepEqual((await calls()).slice(4), ["interrupt", summary]);
});

// Provider failures can contain account data. Return only the request ID
// and let the next successful result refresh the meter.
test("a rejected read loses only its own sample", timeout, async (t) => {
  const { send, next } = await open(t, { reject: true });
  send("summary", { id: "failed" });
  assert.deepEqual(await next("summary"), { v: 5, type: "summary", id: "failed" });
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

const at = (hook, level, more) => ({ hook, model: "active", effort: level && { level }, ...more });

// The user must be able to trust the effort next to the prompt. An
// environment variable or a cap can overrule the launch's choice, and a
// skill can change the level in the middle of a turn. So report what Claude
// says at every step: before the first prompt, on each tool call, and after
// the turn, when a skill's level no longer applies.
test("effort follows Claude and not the launch", timeout, async (t) => {
  const { next, steps, efforts, calls } = await open(t, {
    efforts: ["medium", "medium", "medium", "high"],
    steps: [
      [{ init: true }],
      [at("PreToolUse", "medium")],
      [at("PostToolBatch", "low")],
      [at("PreToolUse", "low"), at("Stop", "low"), { result: true }],
      [{ init: true }],
    ],
  });
  await next("effort");
  assert.deepEqual(efforts.splice(0), ["medium"]);
  assert.deepEqual(await steps(), ["medium"]);
  assert.deepEqual(await steps(), ["medium"]);
  assert.deepEqual(await steps(), ["low"]);
  assert.deepEqual(await steps(), ["low", "low", "medium"]);
  assert.deepEqual(await steps(), ["high"]);
  // A hook that answers anything else could change what Claude does.
  for (const { answers } of (await calls()).filter((call) => call.answers)) assert.deepEqual(answers, [{}]);
});

// Claude moves a turn to another model when the first is overloaded, and
// back for the next turn. The level can change with it. A level beside the
// wrong model would be as misleading as a wrong level, so check both, and
// that an answer about the model it left doesn't arrive after the switch.
test("an effort always names the model it belongs to", timeout, async (t) => {
  const { next, steps, efforts } = await open(t, {
    efforts: ["xhigh", "held", "xhigh"],
    steps: [
      [{ init: true }, { fallback: "spare" }, { unhold: true }],
      [at("PreToolUse", "high", { model: "spare" })],
      [{ result: true }],
    ],
  });
  await next("effort");
  assert.deepEqual(efforts.splice(0), ["xhigh"]);
  assert.deepEqual(await steps(), []);
  assert.deepEqual(await steps(), ["spare high"]);
  assert.deepEqual(await steps(), ["xhigh"]);
});

// Hooks run ahead of the events the adapter reads. If it sees a turn start
// only after the turn's first hook, the session's level mustn't replace the
// one a skill has set in the meantime.
test("the start of a turn never overrules its first hook", timeout, async (t) => {
  const { next, steps, efforts } = await open(t, {
    efforts: ["high", "high", "high"],
    steps: [[at("PreToolUse", "low"), { init: true }], [{ result: true }]],
  });
  await next("effort");
  efforts.splice(0);
  assert.deepEqual(await steps(), ["low"]);
  assert.deepEqual(await steps(), ["high"]);
});

// An extra request body can carry its own effort. Claude doesn't see that in
// its reports, so the only honest answer is that the level is unknown. The
// model is still right.
test("an extra request body hides the effort it replaces", timeout, async (t) => {
  const body = (content) => ({ CLAUDE_CODE_EXTRA_BODY: JSON.stringify(content) });
  const replaced = { output_config: { effort: "low" } };
  for (const source of [{ env: body(replaced) }, { settingsEnv: body(replaced) }]) {
    const { next, steps } = await open(t, { efforts: ["high"], steps: [[at("PreToolUse", "high")]], ...source });
    assert.deepEqual(await next("effort"), { v: 5, type: "effort", model: "active" });
    assert.deepEqual((await steps()).slice(-1), [""]);
  }
  // Even an answer that comes too late to report still says so.
  const late = await open(t, {
    efforts: ["held"], settingsEnv: body(replaced),
    steps: [[at("PreToolUse", "high"), { unhold: true }], [at("PreToolUse", "high")]],
  });
  await late.steps();
  assert.deepEqual(await late.steps(), [""]);
  const { next } = await open(t, { efforts: ["high"], env: body({ metadata: { user_id: "me" } }) });
  assert.equal((await next("effort")).level, "high");
});

// Editing a settings file changes an idle session too, and no turn comes to
// say so. Claude still has the old level while its hooks run and applies the
// new one only after the last has answered. Nothing tells the adapter when
// that is, so it has to leave a good while between its answer and the question.
test("an edited settings file updates the effort between turns", timeout, async (t) => {
  const { next, steps, efforts, calls } = await open(t, {
    efforts: ["high", "medium"],
    steps: [[{ hook: "ConfigChange" }]],
  });
  await next("effort");
  efforts.splice(0);
  const seen = await steps();
  if (!seen.length) await next("effort");
  assert.deepEqual([...seen, ...efforts], ["medium"]);
  const log = await calls();
  const waited = log.findLast((call) => call.asked).asked - log.find((call) => call.answers).at;
  assert.ok(waited > 900, `asked ${waited} ms after the hook`);
});

// A request that is running keeps its level whatever happens to the file. So
// during a turn only hooks may speak, also before the first one has. Each
// question uses up one answer. Asking too early would show "early".
test("an edited settings file leaves a running turn alone", timeout, async (t) => {
  for (const turn of [[{ init: true }], [{ init: true }, at("PostToolBatch", "low")]]) {
    const { next, steps, efforts } = await open(t, {
      efforts: ["high", "high", "early"],
      steps: [turn, [{ hook: "ConfigChange" }], [], [{ result: true }]],
    });
    await next("effort");
    await steps();
    efforts.splice(0);
    await steps();
    // sleep-ok: The adapter waits a second before it would ask. Nothing else marks that it decided not to.
    await new Promise((resolve) => setTimeout(resolve, 1500));
    assert.deepEqual([...efforts.splice(0), ...await steps()], []);
    assert.deepEqual(await steps(), ["early"], "the turn's end asks");
  }
});

// A fallback for one subagent or side question leaves the turn on its model,
// so an answer about that model still counts.
test("a local fallback leaves the turn's effort alone", timeout, async (t) => {
  const { next, steps, efforts } = await open(t, {
    efforts: ["high", "held"],
    steps: [[{ init: true }, { fallback: "spare", scope: "local" }, { unhold: true }]],
  });
  await next("effort");
  efforts.splice(0);
  assert.deepEqual(await steps(), ["stale"]);
});

// Clear ends a chat in which a skill may have had the last word. The new one
// starts at the session's level. Between the two there is no chat to ask for.
test("a new chat starts without the old one's effort", timeout, async (t) => {
  const { next, steps, efforts } = await open(t, {
    efforts: ["high", "high", "wrong"],
    steps: [[at("PreToolUse", "low")], [{ reset: true }, { hook: "ConfigChange" }], [{ init: true, session_id: randomUUID() }]],
  });
  await next("effort");
  efforts.splice(0);
  assert.deepEqual(await steps(), ["low"]);
  assert.deepEqual(await steps(), []);
  // sleep-ok: The adapter waits a second before it would ask. Nothing else marks that it decided not to.
  await new Promise((resolve) => setTimeout(resolve, 1500));
  assert.deepEqual(efforts, []);
  assert.deepEqual(await steps(), ["high"]);
});

// An edit shortly before the session ends leaves a question planned, and a
// question can stay unanswered. Stopping must not wait for either, since the
// supervisor treats a helper that lingers as stuck.
test("a pending effort question never delays the exit", timeout, async (t) => {
  for (const [settings, limit] of [
    [{ efforts: ["high"], steps: [[{ hook: "ConfigChange" }]] }, 900],
    [{ efforts: ["hang"] }, 1800],
  ]) {
    const { next, steps, child, closed } = await open(t, settings);
    if (settings.steps) {
      await next("effort");
      await steps();
    }
    const start = performance.now();
    child.stdin.end();
    await closed;
    assert.ok(performance.now() - start < limit, "waited for its own timer");
  }
});

// A subagent can run at its own level, and a late hook can still belong to
// the chat that Clear replaced. Neither describes this session. A subagent's
// start and end aren't the turn's either, so don't even ask there.
test("only the current root reports an effort", timeout, async (t) => {
  const { next, steps, efforts } = await open(t, {
    efforts: ["high", "wrong", "wrong"],
    steps: [
      [at("PreToolUse", "low", { agent_id: "child" }), at("Stop", "low", { session_id: "other" })],
      [{ init: true, agent_id: "child" }, { result: true, parent_tool_use_id: "tool" }],
      [{ reset: true }, at("Stop", "low")],
    ],
  });
  await next("effort");
  efforts.splice(0);
  assert.deepEqual(await steps(), []);
  assert.deepEqual(await steps(), []);
  assert.deepEqual(await steps(), []);
});

// An answer can be older than what a hook said since, or belong to the chat
// before a Clear. Showing it would put back a level that no longer applies.
test("a late answer never replaces a newer effort", timeout, async (t) => {
  for (const newer of [at("PreToolUse", "low"), { reset: true }]) {
    const { steps, efforts } = await open(t, { efforts: ["held"], steps: [[newer, { unhold: true }]] });
    assert.deepEqual(efforts, []);
    assert.deepEqual(await steps(), newer.reset ? [] : ["low"]);
  }
});

// The level comes from a call outside the SDK's public types. Without a
// usable answer the supervisor has to hear that the effort is unknown, or it
// would go on showing the last one. A model without efforts has none either.
test("an effort Claude doesn't name is reported as unknown", timeout, async (t) => {
  for (const efforts of [undefined, ["fail"], ["hang"]]) {
    const { next } = await open(t, { efforts });
    assert.deepEqual(await next("effort"), { v: 5, type: "effort" });
  }
  for (const efforts of [[null], [12000], ["<b>"], [{ level: "high" }]]) {
    const { next } = await open(t, { efforts });
    assert.deepEqual(await next("effort"), { v: 5, type: "effort", model: "active" });
  }
  const { next, steps, efforts } = await open(t, { efforts: ["high"], steps: [[at("Stop")]] });
  await next("effort");
  efforts.splice(0);
  assert.deepEqual(await steps(), [""]);
  const unpaired = await open(t, { efforts: ["high"], steps: [[at("Stop", "high", { model: undefined })]] });
  await unpaired.next("effort");
  unpaired.send("send", { session: unpaired.session, id: randomUUID(), text: "steps" });
  assert.deepEqual(await unpaired.next("effort"), { v: 5, type: "effort" }, "a level without its model");
});

// v4 took one message at a time and ended the session on a second. Messages
// now arrive while Claude works, right behind each other, and losing or
// swapping one would change what the user asked for.
//
// Three messages written together reach the SDK in order, each once.
test("messages sent back to back arrive in order", timeout, async (t) => {
  const { send, next, session, calls } = await open(t);
  const ids = [randomUUID(), randomUUID(), randomUUID()];
  for (const id of ids) send("send", { session, id, text: `text ${id}` });
  for (const id of ids) assert.equal((await next("event")).event.user_message_uuid, id);
  const messages = (await calls()).filter((call) => call.type === "user");
  assert.deepEqual(messages.map((m) => m.uuid), ids);
  assert.deepEqual(messages.map((m) => m.message.content), ids.map((id) => `text ${id}`));
  assert.ok(messages.every((m) => m.priority !== "now"), "\"now\" would cut Claude off");
});

// A tool that moves to the background lets Claude go on. If the message that
// asked for it isn't there yet, Claude goes on without it, and the user waits
// for the next tool.
//
// While the SDK hasn't taken the message, the tools stay. They move right
// after it did. An interrupt in the meantime doesn't wait for any of that.
test("tools move only once the message is through", timeout, async (t) => {
  const { send, next, session, calls } = await open(t);
  send("send", { session, id: randomUUID(), text: "gate" });
  send("send", { session, id: randomUUID(), text: "hello" });
  send("background", { ids: ["one", "two"] });
  send("interrupt");
  await next("interrupt");
  await next("event");
  await next("event");
  // The next command can only be read after the tools were asked to move.
  send("interrupt");
  await next("interrupt");
  const order = (await calls()).filter((call) => call !== "query" && !call.detail)
    .map((call) => call.type === "user" ? call.message.content : call.background ?? call);
  assert.deepEqual(order, ["gate", "interrupt", "hello", "one", "two", "interrupt"]);
});

// Most of the time there is something Claude can't move, and a user can have
// turned background tasks off. The message then waits for the tool, as it
// always did. That must not end the session or hold up what comes next.
for (const answer of ["no", "fail", "hang"]) {
  test(`a tool that stays changes nothing (${answer})`, timeout, async (t) => {
    const { send, next, session, calls } = await open(t, { background: answer });
    send("background", { ids: ["stuck"] });
    const id = randomUUID();
    send("send", { session, id, text: "hello" });
    assert.equal((await next("event")).event.user_message_uuid, id);
    assert.deepEqual((await calls()).filter((call) => call.background), [{ background: "stuck" }]);
  });
}

// Compact is only safe on an idle Query. A message the SDK hasn't taken is
// work the supervisor may not have known about.
test("compact refuses while a message is on its way", timeout, async (t) => {
  const { send, next, session } = await open(t);
  send("send", { session, id: randomUUID(), text: "gate" });
  send("send", { session, id: randomUUID(), text: "hello" });
  const id = randomUUID();
  send("compact", { session, id, reply_sequence: 0 });
  assert.equal((await next("compact_refused")).id, id);
  send("interrupt");
  await next("interrupt");
});

// Claude repeats a message when it reads it. During a turn nothing else says
// that before the result, and the user would see it waiting the whole time.
//
// The adapter asks for these, and marks them so that the supervisor can tell
// them from a tool result. The text stays behind, as in every user event.
test("a repeated message says that Claude read it", timeout, async (t) => {
  const { send, next, session, calls } = await open(t, { options: true });
  const id = randomUUID();
  send("send", { session, id, text: "repeat" });
  const { event } = await next("event");
  assert.deepEqual(event, { type: "user", session_id: session, uuid: id, parent_tool_use_id: null, origin: "human",
    isReplay: true, blocks: [] });
  assert.equal((await next("event")).event.type, "result");
  const options = (await calls()).find((call) => call.extraArgs);
  assert.deepEqual(options.extraArgs, { "replay-user-messages": null });
});

// A hook that blocks a message during a turn leaves no trace in the turn's
// result, and the event about it doesn't say which message it was. Naming the
// wrong one would show a message as read that Claude still has to read.
//
// The notice carries the message that ended right before it, and the hook's
// words, cut to 16 KiB. Other notices, and one with no message before it,
// carry neither.
test("a block during a turn names its message", timeout, async (t) => {
  const { send, next, session } = await open(t);
  const [first, second] = [randomUUID(), randomUUID()];
  const lives = async (lives) => {
    send("send", { session, id: randomUUID(), text: JSON.stringify({ lives }) });
    const seen = [];
    for (;;) {
      const { event } = await next("event");
      if (event.type === "result") return seen;
      if (event.type === "system") seen.push([event.user_message_uuid, event.hook_message]);
    }
  };
  const blocked = { kind: "blocked_by_hook" };
  assert.deepEqual(await lives([{ content: "early", outcome: blocked }]), [[undefined, undefined]]);
  assert.deepEqual(
    await lives([
      { id: first, state: "started" },
      { id: first, state: "completed" },
      { id: second, state: "started" },
      { content: "no".repeat(10_000), outcome: blocked },
      { content: "other", outcome: { kind: "other" } },
      { content: "plain" },
      { id: second, state: "completed" },
      { content: "again", outcome: blocked },
    ]),
    [
      [first, "no".repeat(8192)],
      [undefined, undefined],
      [undefined, undefined],
      [second, "again"],
    ],
  );
});
