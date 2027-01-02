// Run the shipped file as a child. A mock Query in this process would skip
// the framing, module lookup and lifetime of the callbacks under test.
import assert from "node:assert/strict";
import { spawn } from "node:child_process";
import { mkdir, mkdtemp, readFile, realpath, rename, rm, stat, symlink, unlink, writeFile } from "node:fs/promises";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { createInterface } from "node:readline";
import { test as register } from "node:test";
import { fileURLToPath } from "node:url";

/** The published v1 bytes cannot pick up a regression in the new
 * adapter. Run every existing scenario against every version, keeping
 * the original test names for v1 and checking the wire version on
 * every frame. The compact-specific cases live in claude-v2.test.mjs. */
function test(name, options, run) {
  for (const v of [1, 2, 3, 4]) {
    register(v === 1 ? name : `v${v}: ${name}`, options, (t) => run({ v, after: (fn) => t.after(fn) }));
  }
}

/** The fake issues two identical tool calls from different children.
 * Report what it actually received, independently of adapter receipts. */
const peer = (v) => `
export async function getSessionInfo() { throw Error("private"); }
export function query({ prompt, options }) {
  return {
    async initializationResult() {
      process.emitWarning("private");
      if (options.sessionId === "reject") throw Error("private");
      const worktree = options.hooks.WorktreeCreate[0];
      if (worktree.onFailure !== "block") throw Error();
      if (await worktree.hooks[0]().then(() => true, () => false)) throw Error();
      if (options.allowDangerouslySkipPermissions !== (options.permissionMode === "bypassPermissions")) throw Error();
      const guard = options.hooks.PreToolUse[0];
      if (guard.matcher !== "^Agent$" || guard.onFailure !== "block") throw Error();
      for (const isolation of ["remote","worktree",undefined]) {
        const decision = await guard.hooks[0]({tool_input:{isolation}});
        if (isolation === undefined ? Object.keys(decision).length :
          decision.hookSpecificOutput?.permissionDecision !== "deny" ||
          decision.hookSpecificOutput?.hookEventName !== "PreToolUse") throw Error();
      }
      return { claude_code_version:"2.1.354", account:"private", models:[], commands:[{name:"clear"}],
        hooks_applied:true, hook_on_failure_supported:true };
    },
    async getContextUsage({detail}) {
      if (detail !== "summary") throw Error();
      return {model:"active-model",memoryFiles:["private"]};
    },
    async setPermissionMode() { throw Error("private"); },
    async interrupt() { throw Error("private"); },
    close() {},
    async *[Symbol.asyncIterator]() {
      if (options.sessionId === "stream-error") throw Error("private");
      if (options.permissionMode === "bypassPermissions") {
        yield { type:"system", subtype:"commands_changed", ${v >= 2 ? "session_id:options.sessionId, " : ""}commands:[{name:"clear",builtin:true}] };
      }
      for await (const message of prompt) {
        if (message.message.content === "blocks") {
          for (const [index,content_block,delta] of [
            [0,{type:"thinking",thinking:"private"},{type:"thinking_delta",thinking:"private"}],
            [1,{type:"text",text:""},{type:"text_delta",text:"hello"}],
            [2,{type:"tool_use",input:"private"},{type:"input_json_delta",partial_json:"private"}],
            [3,{type:"text",text:"world"},{type:"text_delta",text:"!"}],
            [4,{type:"thinking",thinking:""},{type:"signature_delta",signature:"private"}]
          ]) {
            yield {type:"stream_event",uuid:"s"+index,event:{type:"content_block_start",index,content_block}};
            yield {type:"stream_event",uuid:"d"+index,event:{type:"content_block_delta",index,delta}};
          }
          yield {type:"stream_event",uuid:"s5",event:{type:"content_block_start",index:5,
            content_block:{type:"redacted_thinking",data:"private"}}};
          continue;
        }
        if (message.message.content === "completed blocks") {
          yield {type:"assistant",uuid:"a",message:{id:"m",content:[
            {type:"thinking",thinking:"private",signature:"private"},
            {type:"text",text:"first"},
            {type:"redacted_thinking",data:"private"},
            {type:"text",text:"second"}
          ]}};
          continue;
        }
        if (message.message.content === "edits") {
          const result = {type:"tool_result",tool_use_id:"edit",content:"done"};
          const h = {oldStart:3,oldLines:1,newStart:3,newLines:1,lines:["-old","+new"]};
          const edit = {filePath:"/a",structuredPatch:[h],gitDiff:{patch:"private"},originalFile:"private"};
          const create = {filePath:"/a",type:"create",originalFile:null,structuredPatch:[]};
          for (const output of [edit,{...edit,staged:true,structuredPatch:[h,h]},
            {...create,content:"one\\ntwo"},
            {...create,content:"x".repeat(16383)+"🌲\\nmore\\n"},
            {...create,originalFile:undefined,content:"rebuilt"},
            {filePath:"/a",staged:true},
            {...edit,structuredPatch:[]},{...edit,structuredPatch:[null]},
            {...edit,structuredPatch:[{...h,lines:["-"+"x".repeat(30000),"+last"]}]}]) {
            yield {type:"user",message:{content:[result]},tool_use_result:output};
          }
          yield {type:"user",message:{content:[result,{...result,tool_use_id:"other"}]},tool_use_result:edit};
          continue;
        }
        if (message.message.content === "tools") {
          yield {type:"system",subtype:"api_retry",uuid:"a",session_id:"s",error:"private"};
          yield {type:"system",subtype:"api_retry",uuid:"b",session_id:"s",
            usage_limit:{rate_limit_type:"private",resets_at:99},error:"private"};
          yield {type:"tool_progress",tool_use_id:"t",parent_tool_use_id:null,elapsed_time_seconds:31,
            heartbeat:true,task_id:"task",description:"private"};
          yield {type:"tool_progress",tool_use_id:"u",parent_tool_use_id:"p",
            subagent_retry:{agent_id:"child",attempt:2,max_retries:3,error_category:"private"}};
          const result = {type:"tool_result",tool_use_id:"t",content:"output"};
          for (const output of [{interrupted:true},{interrupted:false,backgroundTaskId:"bg"},
            {detachedToolCall:true},{staged:true},{status:"async_launched"},{interrupted:"private"}]) {
            yield {type:"user",message:{content:[result]},tool_use_result:{...output,stdout:"private",prompt:"private"}};
          }
          const completed = {status:"completed",agentId:"child",prompt:"private",content:[
            {type:"text",text:"one",citations:["private"]},{type:"text",text:"two"}]};
          for (const output of [completed,{...completed,content:[null]},{...completed,content:undefined},
            {...completed,status:"async_launched"},{...completed,agentId:"bad"+String.fromCharCode(0)}]) {
            yield {type:"user",message:{content:[result]},tool_use_result:output};
          }
          for (const output of [{taskId:"monitor",timeoutMs:0},{taskId:"remote",status:"remote_launched"},
            {backgroundTaskId:"é".repeat(128)},{backgroundTaskId:"é".repeat(129)},
            {taskId:"bad"+String.fromCharCode(0)},{agentId:String.fromCharCode(0xd800),status:"async_launched"}]) {
            yield {type:"user",message:{content:[result]},tool_use_result:{...output,outputFile:"private"}};
          }
          yield {type:"user",message:{content:[result,{...result,tool_use_id:"u"}]},
            tool_use_result:{...completed,interrupted:true,backgroundTaskId:"bg",taskId:"monitor"}};
          yield {type:"user",message:{content:[{...result,content:"x".repeat(100*1024)}]},
            tool_use_result:{...completed,content:[{type:"text",text:"y".repeat(50*1024)}]}};
          continue;
        }
        if (message.message.content === "tasks") {
          const common = {type:"system",task_id:"child",run_id:"r2"};
          yield {...common,subtype:"task_started",task_type:"local_agent",parent_task_id:"parent",
            subagent_type:"reader",spawn_depth:2,description:"review",prompt:"private"};
          yield {...common,subtype:"task_updated",patch:{description:"",error:"private"}};
          yield {...common,subtype:"task_progress",description:"review",last_tool_name:"Read",
            summary:"reading",usage:{tool_uses:0,duration_ms:12,total_tokens:30}};
          yield {...common,subtype:"task_notification",status:"stopped",reason:"worker_restart",
            summary:"stopped",output_file:"private",resource_links:["private"]};
          yield {type:"system",subtype:"task_notification",task_id:"shell",status:"failed",
            summary:"private",duration_ms:5,output_file:"private"};
          const origin = {kind:"task-notification",runId:"r1",sender:"private"};
          yield {type:"user",origin,message:{content:[]}};
          yield {type:"result",origin};
          yield {type:"system",subtype:"background_tasks_changed",tasks:Array.from({length:70},(_,i)=>({
            task_id:String(i),run_id:"r",prompt:"private",
            ...(i === 0 ? {task_type:"local_agent",subagent_type:"reader",description:"x".repeat(1022)+"𐐀tail"}
                       : {task_type:"local_bash",description:"x".repeat(2000)})
          }))};
          continue;
        }
        if (message.message.content === "denials") {
          yield {type:"result",permission_denials:"private"};
          yield {type:"result",permission_denials:[]};
          yield {type:"result",permission_denials:[
            {tool_use_id:"old",auto_mode_unchecked:"no_verdict"},
            ...Array.from({length:256},(_,i)=>({tool_use_id:String(i)}))
          ]};
          yield {type:"result",subtype:"success",is_error:true,permission_denials:[
            {tool_use_id:"old"},
            {tool_use_id:"a",tool_input:{content:"private"},auto_mode_unchecked:"no_verdict"},
            {tool_use_id:"b".repeat(257),auto_mode_unchecked:"private"},
            {tool_use_id:"c",auto_mode_unchecked:"no_check_in_session"},
            {tool_use_id:"d",auto_mode_unchecked:"nobody_to_ask"},
            ...Array.from({length:252},(_,i)=>({tool_use_id:String(i)}))
          ]};
          continue;
        }
        if (message.message.content === "events") {
          yield {type:"system",subtype:"task_updated",task_id:"t",patch:{status:"paused",is_backgrounded:false,error:"private"}};
          yield {type:"system",subtype:"model_refusal_fallback",retracted_message_uuids:["old"]};
          yield {type:"user",origin:{kind:"human",sender:"private"},message:{content:[
            {type:"tool_result",content:[{type:"text",text:"a"},{type:"image"},{type:"text",text:"b\\ud800"}]},
            {type:"tool_result",content:"x".repeat(100000)}
          ]}};
          yield {type:"result",origin:{kind:"task-notification"},result_index:3};
          continue;
        }
        if (message.message.content === "collision") {
          const ask = (toolUseID, requestId, content) => options.canUseTool("Write", {content}, {
            signal:new AbortController().signal, toolUseID, requestId
          });
          yield {type:"result",subtype:(await ask("missing",undefined,"x")).behavior};
          const first = ask("first","shared","one");
          const second = ask("second","shared","x".repeat(1048576));
          const outcomes = await Promise.all([first, second]);
          if (outcomes.some(result => result.behavior !== "deny")) process.exit(43);
          continue;
        }
        if (message.message.content === "rule") {
          for (const [ruleContent,change] of [["pattern",true],["pattern",false],[undefined,true],[undefined,false]]) {
            const matchedAskRule = {source:"user",toolName:"alias",ruleContent};
            const pending = options.canUseTool("mcp__s__lookup", {key:"value"}, {
              signal:new AbortController().signal, toolUseID:"use", requestId:"ask",
              mcpServer:{name:"s",source:"project"}, decisionReason:"reason",
              title:"Look up?", displayName:"Lookup", description:"Look up a value",
              matchedAskRule, suggestions:[{type:"addRules"}], suppressAlwaysAllowRule:true
            });
            if (change && ruleContent) matchedAskRule.source = "project";
            if (change && !ruleContent) matchedAskRule.ruleContent = "new";
            const result = await pending;
            yield {type:"result",subtype:result.behavior,is_error:
              "updatedPermissions" in result || (result.behavior==="allow" &&
              JSON.stringify(result.updatedInput)!=='{"key":"value"}')};
          }
          continue;
        }
        if (message.message.content === "exact") {
          const ask = input => options.canUseTool("Write", input, {
            signal:new AbortController().signal, toolUseID:"w", requestId:"r"
          });
          for (const input of [{nested:{lost:undefined}}, {list:[Infinity]}, {offset:-0}]) {
            yield {type:"result",subtype:(await ask(input)).behavior};
          }
          for (const change of [true,false]) {
            const input = {nested:{path:"shown"}};
            const pending = ask(input);
            if (change) input.nested.path = "changed";
            const result = await pending;
            input.nested.path = "later";
            yield {type:"result",subtype:result.behavior,
              is_error:result.behavior==="allow" && result.updatedInput.nested.path!=="shown"};
          }
          continue;
        }
        if (message.message.content === "limits") {
          const control = new AbortController();
          const ask = (toolUseID,input) => options.canUseTool("Write",input,{
            signal:control.signal,toolUseID,requestId:"request-"+toolUseID
          });
          const deep = Array.from({length:128}).reduce(value => [value], "nested");
          for (const input of [{data:"x".repeat(1048576)},{"\\ud800":1},{data:"\\ud800"},{deep}]) {
            yield {type:"assistant",message:{content:[{type:"tool_use",name:"Write",id:"w",input}]}};
            yield {type:"result",subtype:(await ask("w",input)).behavior};
          }
          const pending = Array.from({length:17},(_,i)=>ask(String(i),{}));
          yield {type:"result",subtype:(await pending[16]).behavior};
          control.abort();
          await Promise.all(pending);
          continue;
        }
        if (message.message.content === "questions") {
          for (const agentID of [undefined,undefined,undefined,"child"]) {
            const input = {questions:[{question:"Which?"}]};
            const result = await options.canUseTool("AskUserQuestion",input,
              {signal:new AbortController().signal,toolUseID:"q",agentID,requestId:"question"});
            input.questions[0].question = "changed";
            yield {type:"result",subtype:result.behavior,is_error:result.behavior==="allow" &&
              (result.updatedInput.answers["Which?"]!=="A" || result.updatedInput.questions[0].question!=="Which?")};
          }
          continue;
        }
        if (options.permissionMode === "bypassPermissions") {
          if (message.message.content !== "/clear" || "client_composed" in JSON.parse(JSON.stringify(message))) throw Error();
          const pending = options.canUseTool("Write", {}, {
            signal:new AbortController().signal,toolUseID:"old",requestId:"old"
          });
          yield {type:"conversation_reset", new_conversation_id:"new", user_message_uuid:message.uuid};
          yield {type:"result",subtype:(await pending).behavior};
          continue;
        }
        if (message.message.content !== "/clear" || !message.client_composed) throw Error("private");
        if (message.uuid === "agent") {
          if (message.isSynthetic !== true || "origin" in message) throw Error();
          yield {type:"result", subtype:"success", user_message_uuid:message.uuid};
          continue;
        }
        if (message.origin?.kind !== "human" || "isSynthetic" in message) throw Error();
        yield {type:"system", subtype:"init", account:"private"};
        yield {type:"assistant", error:"api_error", message:{content:[{type:"text",text:"private"}]}};
        yield {type:"future_event", content:"private"};
        const control = new AbortController();
        const ask = (agentID) => options.canUseTool("Write", { file_path: "λ" }, {
          agentID, toolUseID: "same", signal: control.signal, requestId:"request-"+agentID
        });
        const a = ask("first");
        const b = ask("second");
        const result = await b;
        control.abort();
        yield { type: "result", subtype: result.behavior, session_id: (await a).behavior,
          is_error: result.updatedInput?.file_path !== "λ" || !!result.updatedPermissions };
      }
    }
  };
}`;

/** Put the global package outside the project and leave a broken package
 * in the project. A fallback to local module resolution must fail. */
async function fixture(t, prepare) {
  const adapter = fileURLToPath(new URL(`./claude-v${t.v}.mjs`, import.meta.url));
  const base = await mkdtemp(join(tmpdir(), "adapter-"));
  let child, closed;
  t.after(async () => {
    try {
      if (child?.exitCode === null && child.signalCode === null) child.kill("SIGKILL");
      await closed;
    } finally {
      await rm(base, { recursive: true, force: true });
    }
  });
  const root = join(base, "global");
  const cwd = join(await realpath(base), "project");
  const name = "@anthropic-ai/claude-agent-sdk";
  for (const prefix of [root, join(cwd, "node_modules")]) {
    const dir = join(prefix, name);
    await mkdir(dir, { recursive: true });
    await writeFile(
      join(dir, "package.json"),
      JSON.stringify({
        name,
        version: "0.3.354",
        exports: { ".": { default: "./sdk.mjs" } },
      }),
    );
    await writeFile(join(dir, "sdk.mjs"), prefix === root ? peer(t.v) : 'throw Error("local")');
  }
  const env = { HOME: base, ...await prepare?.(root, cwd) };
  child = spawn(process.execPath, [adapter], { cwd, env });
  closed = new Promise((resolve, reject) => {
    child.on("error", reject);
    child.on("close", resolve);
  });
  const lines = createInterface({ input: child.stdout })[Symbol.asyncIterator]();
  let stderr = "";
  child.stderr.on("data", (chunk) => {
    stderr = (stderr + chunk).slice(-512);
  });
  return {
    v: t.v,
    child,
    closed,
    root: await realpath(root),
    cwd,
    stderr: () => stderr,
    lines,
    send(op, data) {
      assert.equal(child.exitCode, null);
      child.stdin.write(JSON.stringify({ v: t.v, op, ...data }) + "\n");
    },
    async next() {
      // Effort reports come from v4 on and on their own clock. Their tests
      // are in claude-v4.test.mjs.
      for (;;) {
        const line = await lines.next();
        assert.equal(line.done, false, stderr);
        const frame = JSON.parse(line.value);
        assert.equal(frame.v, t.v);
        if (frame.type !== "effort") return frame;
      }
    },
  };
}

// A remapped home or working folder must stop both processes before
// SDK import. The fake package exits with a distinct code on import.
for (const change of ["missing", "relative", "dangling", "other folder"]) {
  for (const op of ["probe", "load"]) {
    test(`${op} refuses ${change} before SDK import`, { timeout: 5000 }, async (t) => {
      const f = await fixture(t, async (root, cwd) => {
        await writeFile(join(root, "@anthropic-ai/claude-agent-sdk/sdk.mjs"), "process.exit(43)");
        if (change === "missing") return { HOME: undefined };
        if (change === "relative") return { HOME: "../global" };
        if (change === "other folder") return { HOME: join(cwd, "..") };
        const alias = join(root, "home");
        await symlink(join(root, "gone"), alias);
        return { HOME: alias };
      });
      const cwd = change === "other folder" ? f.root : f.cwd;
      f.send(op, { cwd, root: f.root });
      assert.deepEqual(await f.next(), { v: f.v, type: op === "probe" ? "unavailable" : "load_failed", reason: "folder" });
      assert.equal(await f.closed, op === "probe" ? 0 : 1);
      assert.equal(f.stderr(), "");
    });
  }
}

// Keep the command unchanged when the filesystem changes. Comparing
// the two commands alone would miss both of these cases.
test("open rechecks the home alias", { timeout: 5000 }, async (t) => {
  const f = await fixture(t, async (root) => {
    const alias = join(root, "home");
    await symlink(root, alias);
    return { HOME: alias };
  });
  const alias = join(f.root, "home");
  assert.equal(await realpath(alias), f.root);
  f.send("load", { root: f.root, cwd: f.cwd });
  assert.equal((await f.next()).type, "loaded");
  await unlink(alias);
  await symlink(join(f.root, "gone"), alias);
  await assert.rejects(realpath(alias), { code: "ENOENT" });
  await expectFolderRefusal(f, f.cwd);
});

test("open refuses a replacement at the same path", { timeout: 5000 }, async (t) => {
  const f = await fixture(t);
  f.send("load", { root: f.root, cwd: f.cwd });
  assert.equal((await f.next()).type, "loaded");
  const old = f.cwd + "-old";
  await rename(f.cwd, old);
  await mkdir(f.cwd);
  assert.notEqual((await stat(old, { bigint: true })).ino, (await stat(f.cwd, { bigint: true })).ino);
  await expectFolderRefusal(f, f.cwd);
});

// A different folder in the command is itself a refusal, even when
// the original folder and home are both still usable.
test("open stays in the verified folder", { timeout: 5000 }, async (t) => {
  const f = await fixture(t);
  f.send("load", { root: f.root, cwd: f.cwd });
  assert.equal((await f.next()).type, "loaded");
  await expectFolderRefusal(f, f.root);
});

/** A generic SDK startup error would hide which check stopped the launch. */
async function expectFolderRefusal(f, cwd) {
  f.send("open", { exclude_isolation: true, cwd, cli: process.execPath, session: "test", mode: "auto" });
  assert.deepEqual(await f.next(), { v: f.v, type: "open_failed", reason: "folder" });
  assert.equal(await f.closed, 1);
  assert.equal(f.stderr(), "");
}

// A lossy decode would run a different npm. Leave both a replacement
// spelling and a working fallback on PATH so neither can hide the error.
// The Mac's file system refuses to create such a name.
test("readiness refuses an undecodable tool directory", {
  timeout: 5000,
  skip: process.platform === "darwin",
}, async (t) => {
  const f = await fixture(t, async (root) => {
    const raw = Buffer.concat([Buffer.from(root + "/"), Buffer.from([255])]);
    const other = raw.toString("utf8");
    await mkdir(raw);
    await mkdir(other);
    const alias = join(root, "tools");
    await symlink(raw, alias);
    assert.notEqual((await stat(alias)).ino, (await stat(other)).ino);
    await writeFile(join(other, "npm"), '#!/bin/sh\necho ran > "$MARK"\n', { mode: 0o700 });
    await writeFile(join(root, "npm"), '#!/bin/sh\necho fallback > "$MARK"\n', { mode: 0o700 });
    return { PATH: [".", alias, root].join(":"), MARK: join(root, "ran") };
  });
  f.send("probe", { cwd: f.cwd });
  assert.deepEqual(await f.next(), { v: f.v, type: "unavailable", reason: "path_entry:2" });
  assert.equal(await f.closed, 0);
  assert.equal(f.stderr(), "");
  await assert.rejects(stat(join(f.root, "ran")), { code: "ENOENT" });
});

// A package can be corrupt even when every directory is readable.
// Don't send the user looking for a bad environment setting.
test("invalid SDK metadata bytes fail as a package error", { timeout: 5000 }, async (t) => {
  const f = await fixture(t, async (root) => {
    await writeFile(join(root, "@anthropic-ai/claude-agent-sdk/package.json"), Buffer.from([255]));
  });
  f.send("load", { cwd: f.cwd, root: f.root });
  assert.deepEqual(await f.next(), { v: f.v, type: "load_failed", reason: "invalid" });
  assert.equal(await f.closed, 1);
  assert.equal(f.stderr(), "");
});

// A wrapper can change the environment between readiness and Load.
// Neither process can recover the original bytes from Node's strings.
for (const key of ["HOME", "PATH"]) {
  test(`ambiguous ${key} blocks SDK import`, { timeout: 5000 }, async (t) => {
    const f = await fixture(t, async (root) => {
      const path = join(root, "\uFFFD");
      await mkdir(path);
      return { [key]: path };
    });
    f.send("load", { cwd: f.cwd, root: f.root });
    const reason = key === "HOME" ? "home_path" : "path_entry:1";
    assert.deepEqual(await f.next(), { v: f.v, type: "load_failed", reason });
    assert.equal(await f.closed, 1);
    assert.equal(f.stderr(), "");
  });
}

// A wrapper can pick different tools from the supervisor's. Use only the
// child's PATH and make both stubs reject a probe run in the project.
for (const target of ["global", "project", "broken", "resume", "ambiguous", "prerelease"]) {
  test(`readiness with ${target} installation or lookup`, { timeout: 5000 }, async (t) => {
    const f = await fixture(t, async (root, cwd) => {
      const bin = join(root, "bin");
      await mkdir(bin);
      await writeFile(
        join(bin, "shim"),
        `#!/bin/sh
test "$PWD" = / || exit 1
echo private >&2
case "$0 $*" in
  */"npm root -g") echo "$GLOBAL" ;;
  */"claude --version") echo "$VERSION" ;;
  *) exit 1 ;;
esac
`,
        { mode: 0o700 },
      );
      const parent = join(cwd, "../node_modules/.bin");
      const project = join(cwd, "bin");
      for (const dir of [parent, project]) await mkdir(dir, { recursive: true });
      for (const name of ["npm", "claude"]) {
        await symlink("shim", join(bin, name));
        for (const dir of [parent, project]) {
          await writeFile(join(dir, name), "#!/bin/sh\nexit 44\n", { mode: 0o700 });
        }
      }
      // A throwing module would give the same refusal as rejecting
      // the directory before import. Make that distinction observable.
      await writeFile(join(cwd, "node_modules/@anthropic-ai/claude-agent-sdk/sdk.mjs"), "process.exit(43)");
      await writeFile(
        join(root, "@anthropic-ai/claude-agent-sdk/sdk.mjs"),
        `export function query() { process.exit(42); }
         export function getSessionInfo(sessionId, {dir}) { return {sessionId,cwd:process.cwd(),secret:"private"}; }`,
      );
      // The CLI promises a version number. A label change is harmless,
      // but two versions or a prerelease cannot establish a stable floor.
      const versions = {
        broken: "private",
        ambiguous: "2.1.354 (previously 2.1.353)",
        prerelease: "2.1.354-beta",
        resume: "Claude Code version 2.1.354",
      };
      return {
        PATH: ["bin", project, parent, bin].join(":"),
        GLOBAL: target === "project" ? join(cwd, "node_modules") : root,
        VERSION: versions[target] ?? "2.1.354 (Claude Code)",
      };
    });
    const cwd = await realpath(f.cwd);
    const resume = target === "resume" ? "saved" : undefined;
    f.send("probe", { cwd, resume });
    const frame = await f.next();
    assert.equal(await f.closed, 0);
    assert.equal(f.stderr(), "");
    assert.equal((await f.lines.next()).done, true);
    if (["broken", "project", "ambiguous", "prerelease"].includes(target)) {
      assert.deepEqual(frame, { v: f.v, type: "unavailable", reason: target === "project" ? "sdk" : "claude" });
    } else {
      assert.deepEqual(frame, {
        v: f.v, type: "ready", root: f.root, cli: join(f.root, "bin/claude"), cliVersion: "2.1.354",
        node: process.versions.node, version: "0.3.354", ...(resume ? { session: resume, cwd } : {}),
      });
    }
  });
}

/** Start each scenario only after the global package has opened its Query. */
async function scenario(t, text) {
  const f = await fixture(t);
  f.send("load", { root: f.root, cwd: f.cwd });
  assert.equal((await f.next()).type, "loaded");
  f.send("open", { exclude_isolation: true, cwd: f.cwd, cli: process.execPath, session: "test", mode: "auto" });
  assert.equal((await f.next()).type, "catalog");
  f.send("send", { text });
  return f;
}

// A missing global SDK must be distinguishable from a broken installation
// even with a package of the same name in the project.
test("missing global SDK", { timeout: 5000 }, async (t) => {
  const f = await fixture(t);
  f.send("load", { root: join(f.root, "missing"), cwd: f.cwd });
  assert.deepEqual(await f.next(), { v: f.v, type: "load_failed", reason: "missing" });
  assert.equal(await f.closed, 1);
});

// The SDK can reject initialization or close the stream first. Both
// must give the same single setup failure without quoting diagnostics.
for (const session of ["reject", "stream-error"]) {
  test(`open failure: ${session}`, { timeout: 5000 }, async (t) => {
    const f = await fixture(t);
    f.send("load", { root: f.root, cwd: f.cwd });
    assert.equal((await f.next()).type, "loaded");
    f.send("open", { exclude_isolation: true, cwd: f.cwd, cli: process.execPath, session, mode: "auto" });
    assert.deepEqual(await f.next(), { v: f.v, type: "open_failed" });
    assert.equal(await f.closed, 1);
    assert.equal((await f.lines.next()).done, true);
    assert.equal(f.stderr(), "Claude adapter failed.\n");
  });
}

// An SDK lookup error leaves the resume target unverified, even when the
// global package loaded successfully.
test("unreadable saved conversation", { timeout: 5000 }, async (t) => {
  const f = await fixture(t);
  f.send("load", { root: f.root, resume: "saved", cwd: f.cwd });
  assert.deepEqual(await f.next(), { v: f.v, type: "loaded", version: "0.3.354" });
  f.child.stdin.end();
  assert.equal(await f.closed, 0);
  assert.equal(f.stderr(), "");
});

// A recorded preset can silently retain old instructions on resume.
// Observe the SDK arguments independently of the adapter's catalog.
// The supervisor decides what goes in the append and when to omit it.
for (const start of ["new", "resume", "resume without instructions"]) {
  test(`fresh Claude Code preset on ${start}`, { timeout: 5000 }, async (t) => {
    const f = await fixture(t, async (root) => {
      const dir = join(root, "@anthropic-ai/claude-agent-sdk");
      await rename(join(dir, "sdk.mjs"), join(dir, "peer.mjs"));
      await writeFile(join(dir, "sdk.mjs"), `
        import { writeFileSync } from "node:fs";
        import { query as open } from "./peer.mjs";
        export function getSessionInfo(sessionId, { dir }) { return { sessionId, cwd: dir }; }
        export function query(args) {
          const { cwd, sessionId, resume, settingSources, systemPrompt } = args.options;
          writeFileSync(new URL("./options.json", import.meta.url),
            JSON.stringify({ cwd, sessionId, resume, settingSources, systemPrompt }), { flag: "wx" });
          return open(args);
        }
      `);
    });
    const resume = start === "new" ? undefined : "saved";
    const append = start === "resume without instructions" ? undefined : "pointer\nnotify\nextra λ";
    f.send("load", { root: f.root, cwd: f.cwd, resume });
    const loaded = await f.next();
    assert.equal(loaded.type, "loaded");
    assert.equal(loaded.session, resume);
    f.send("open", {
      exclude_isolation: true, cwd: f.cwd, cli: process.execPath, mode: "auto",
      session: resume ? undefined : "fresh", resume, append,
    });
    assert.equal((await f.next()).type, "catalog");
    const path = join(f.root, "@anthropic-ai/claude-agent-sdk/options.json");
    assert.deepEqual(JSON.parse(await readFile(path, "utf8")), {
      cwd: f.cwd,
      ...(resume ? { resume } : { sessionId: "fresh" }),
      settingSources: ["user", "project", "local"],
      systemPrompt: { type: "preset", preset: "claude_code", snapshot: false, ...(append ? { append } : {}) },
    });
  });
}

// A queued follow-up can refer to an older run. Keep that distinction
// and the complete membership even when the descriptions don't fit.
test("task identity, sparse patches and bounded progress", { timeout: 5000 }, async (t) => {
  const f = await scenario(t, "tasks");
  const common = { type: "system", task_id: "child", run_id: "r2" };
  assert.deepEqual((await f.next()).event, {
    ...common, subtype: "task_started", task_type: "local_agent", parent_task_id: "parent",
    subagent_type: "reader", spawn_depth: 2, description: "review",
  });
  assert.deepEqual((await f.next()).event, { ...common, subtype: "task_updated", description: "" });
  assert.deepEqual((await f.next()).event, {
    ...common, subtype: "task_progress", description: "review", last_tool_name: "Read",
    summary: "reading", tool_uses: 0, duration_ms: 12,
  });
  assert.deepEqual((await f.next()).event, {
    ...common, subtype: "task_notification", status: "stopped", reason: "worker_restart", summary: "stopped",
  });
  // The shell duration survives even when the failure text is private.
  assert.deepEqual((await f.next()).event, {
    type: "system", subtype: "task_notification", task_id: "shell", status: "failed", duration_ms: 5,
  });
  const delivery = { origin: "task-notification", origin_run_id: "r1" };
  assert.deepEqual((await f.next()).event, { type: "user", ...delivery, blocks: [] });
  assert.deepEqual((await f.next()).event, { type: "result", ...delivery });
  const { tasks } = (await f.next()).event;
  assert.equal(tasks.length, 70);
  assert.equal(tasks[0].subagent_type, "reader");
  assert.equal(tasks[0].description, "x".repeat(1022) + "…");
  assert.equal(tasks[1].description, "x".repeat(1023) + "…");
  assert.deepEqual(tasks.at(-1), { task_id: "69", run_id: "r", task_type: "local_bash" });
  assert.ok(!JSON.stringify(tasks).includes("private"));
});

// A task patch can clear a bit. Keep that evidence and the fields needed
// to retract a message or detect a missing result, without leaking errors.
test("task updates, replacement and bounded tool output", { timeout: 5000 }, async (t) => {
  const f = await scenario(t, "events");
  assert.deepEqual((await f.next()).event, {
    type: "system",
    subtype: "task_updated",
    task_id: "t",
    status: "paused",
    is_backgrounded: false,
  });
  assert.deepEqual((await f.next()).event, {
    type: "system",
    subtype: "model_refusal_fallback",
    retracted_message_uuids: ["old"],
  });
  const user = (await f.next()).event;
  assert.equal(user.origin, "human");
  assert.deepEqual(user.blocks[0], { type: "tool_result", content: "a\nb�", omitted: true });
  assert.equal(user.blocks[1].content.length, 96 * 1024 - 4);
  assert.equal(user.blocks[1].truncated, true);
  assert.deepEqual((await f.next()).event, { type: "result", origin: "task-notification", result_index: 3 });
});

// A successful turn can still report a missing safety verdict. Keep
// the evidence separate from the provider's potentially sensitive input.
test("result denials keep safety outcomes without call IDs or inputs", { timeout: 5000 }, async (t) => {
  const f = await scenario(t, "denials");
  assert.deepEqual((await f.next()).event, { type: "result" });
  assert.deepEqual((await f.next()).event, {
    type: "result",
    permission_denials: [],
    denials_omitted: 0,
    unchecked_omitted: false,
  });
  // Only the omitted call lacked a verdict.
  assert.deepEqual((await f.next()).event, {
    type: "result",
    permission_denials: Array.from({ length: 256 }, () => ({})),
    denials_omitted: 1,
    unchecked_omitted: true,
  });
  assert.deepEqual((await f.next()).event, {
    type: "result",
    subtype: "success",
    is_error: true,
    permission_denials: [
      { auto_mode_unchecked: "no_verdict" },
      { auto_mode_unchecked: "unknown" },
      { auto_mode_unchecked: "no_check_in_session" },
      { auto_mode_unchecked: "nobody_to_ask" },
      ...Array.from({ length: 252 }, () => ({})),
    ],
    denials_omitted: 1,
    unchecked_omitted: false,
  });
});

// Keep the edit's own hunks, never the file or unrelated Git changes.
// The last addition still counts when the first deletion fills the frame.
test("file changes stay with one result and retain counts across cuts", { timeout: 5000 }, async (t) => {
  const f = await scenario(t, "edits");
  const next = async () => (await f.next()).event.blocks[0];
  const patch = "@@ -3,1 +3,1 @@\n-old\n+new\n";
  const edit = { path: "/a", create: false, patch, added: 1, removed: 1, truncated: false };
  assert.deepEqual((await next()).file_change, edit);
  const staged = await next();
  assert.equal(staged.staged, true);
  assert.deepEqual(staged.file_change, { ...edit, patch: patch + patch, added: 2, removed: 2 });
  assert.deepEqual((await next()).file_change, { ...edit, create: true, patch: "one\ntwo", added: 2, removed: 0 });
  // The excerpt ends just before a split surrogate. Count the line
  // after it too, without adding a blank line for the final newline.
  assert.deepEqual((await next()).file_change, {
    ...edit, create: true, patch: "x".repeat(16383), truncated: true, added: 2, removed: 0,
  });
  assert.deepEqual((await next()).file_change, { omitted: true });
  const rewritten = await next();
  assert.equal(rewritten.staged, true);
  assert.equal(rewritten.file_change, undefined);
  assert.deepEqual((await next()).file_change, { omitted: true });
  assert.deepEqual((await next()).file_change, { omitted: true });
  const long = (await next()).file_change;
  assert.deepEqual(long, { ...edit, truncated: true, patch: ("@@ -3,1 +3,1 @@\n-" + "x".repeat(30000)).slice(0, 16384) });
  const { blocks } = (await f.next()).event;
  assert.equal(blocks.length, 2);
  assert.ok(blocks.every((b) => !("file_change" in b)));
});

// The SDK's structured output belongs to the message as a whole.
// Never copy its private fields or guess which of two calls it describes.
test("separate progress and single-result tool evidence", { timeout: 5000 }, async (t) => {
  const f = await scenario(t, "tools");
  const retry = { type: "system", subtype: "api_retry", session_id: "s" };
  assert.deepEqual((await f.next()).event, { ...retry, uuid: "a" });
  assert.deepEqual((await f.next()).event, { ...retry, uuid: "b", waiting_for_limit: true });
  assert.deepEqual((await f.next()).event, {
    type: "tool_progress", tool_use_id: "t", parent_tool_use_id: null, elapsed_time_seconds: 31,
    heartbeat: true, task_id: "task",
  });
  assert.deepEqual((await f.next()).event, {
    type: "tool_progress", tool_use_id: "u", parent_tool_use_id: "p",
    subagent_retry: { agent_id: "child", attempt: 2, max_retries: 3 },
  });
  const block = { type: "tool_result", tool_use_id: "t", content: "output", omitted: false };
  for (const flags of [
    { interrupted: true }, { interrupted: false, background: true, background_task_id: "bg" }, { detached: true },
    { staged: true }, { async_launched: true }, {},
    { agent_report: { agent_id: "child", content: "one\ntwo", omitted: false } },
    { agent_report: { agent_id: "child", omitted: true } },
    { agent_report: { agent_id: "child", omitted: true } }, { async_launched: true, async_agent_id: "child" },
    {}, // A completed report needs an intact agent ID.
    // Background commands and async launches keep their flags even
    // when the ID is unusable. A bare taskId carries no such flag.
    { task_id: "monitor" }, { task_id: "remote" },
    { background: true, background_task_id: "é".repeat(128) }, { background: true },
    {}, { async_launched: true },
  ]) {
    assert.deepEqual((await f.next()).event, { type: "user", blocks: [{ ...block, ...flags }] });
  }
  assert.deepEqual((await f.next()).event.blocks, [block, { ...block, tool_use_id: "u" }]);
  // Exhausting the ordinary block's budget must leave the report intact up to its own limit.
  const [large] = (await f.next()).event.blocks;
  assert.equal(large.content.length, 96 * 1024);
  assert.equal(large.truncated, true);
  assert.equal(large.agent_report.content, "y".repeat(48 * 1024));
  assert.equal(large.agent_report.truncated, true);
});

// A text block with no initial bytes still occupies a stream index.
// Leave gaps for other blocks without copying their private payloads.
test("only reply text crosses the partial message stream", { timeout: 5000 }, async (t) => {
  const f = await scenario(t, "blocks");
  for (const [index, start, delta] of [[0], [1, "", "hello"], [2], [3, "world", "!"], [4]]) {
    for (const [kind, uuid, text] of [
      ["content_block_start", "s" + index, start],
      ["content_block_delta", "d" + index, delta],
    ]) {
      const expected = { type: "stream_event", uuid, kind, index };
      if (text !== undefined) expected.text = text;
      assert.deepEqual((await f.next()).event, expected);
    }
  }
  // The opening itself can carry the entire opaque payload.
  assert.deepEqual(await f.next(), {
    v: f.v,
    type: "event",
    event: { type: "stream_event", uuid: "s5", kind: "content_block_start", index: 5 },
  });
});

// A completed message can arrive without any partials. Check the whole
// frame so moving a private block outside the reply still fails the test.
test("completed replies omit thinking, signatures and redacted data", { timeout: 5000 }, async (t) => {
  const f = await scenario(t, "completed blocks");
  assert.deepEqual(await f.next(), {
    v: f.v,
    type: "event",
    event: {
      type: "assistant",
      uuid: "a",
      message_id: "m",
      blocks: [{ type: "text", text: "first" }, { type: "text", text: "second" }],
    },
  });
});

// The assistant announces a tool before asking permission. A display
// omission must neither end the Query nor authorize a partial input.
test("reject unrepresentable and excess requests", { timeout: 5000 }, async (t) => {
  const f = await scenario(t, "limits");
  for (const reason of ["size", "encoding", "encoding", "encoding"]) {
    assert.deepEqual((await f.next()).event.blocks, [{ type: "tool_use", id: "w", name: "Write", omitted: true }]);
    assert.deepEqual(await f.next(), { v: f.v, type: "refused", reason, toolUseID: "w" });
    assert.equal((await f.next()).event.subtype, "deny");
  }
  for (let i = 0; i < 16; i++) {
    const request = await f.next();
    assert.equal(request.type, "request");
    assert.equal(request.toolUseID, String(i));
  }
  assert.deepEqual(await f.next(), { v: f.v, type: "refused", reason: "count", toolUseID: "16" });
  assert.equal((await f.next()).event.subtype, "deny");
  for (let i = 0; i < 16; i++) assert.equal((await f.next()).type, "withdraw");
});

// Even a second call too large to forward can make the first reply
// ambiguous. An absent ID alone should leave the Query usable.
test("overlapping SDK request IDs end the exchange", { timeout: 5000 }, async (t) => {
  const f = await scenario(t, "collision");
  assert.deepEqual(await f.next(), { v: f.v, type: "refused", reason: "encoding", toolUseID: "missing" });
  assert.equal((await f.next()).event.subtype, "deny");
  const first = await f.next();
  assert.equal(first.requestId, "shared");
  assert.equal(first.toolUseID, "first");
  assert.deepEqual(await f.next(), { v: f.v, type: "refused", reason: "collision" });
  assert.equal((await f.lines.next()).done, true);
  assert.equal(await f.closed, 1);
  assert.equal(f.stderr(), "Claude adapter failed.\n");
});

// An alias can explain the prompt without naming the actual tool.
// A change to that explanation must invalidate the pending answer.
test("ask rule context stays separate from the tool input", { timeout: 5000 }, async (t) => {
  const f = await scenario(t, "rule");
  for (const [pattern, behavior] of [[true, "deny"], [true, "allow"], [false, "deny"], [false, "allow"]]) {
    const { id, ...request } = await f.next();
    assert.deepEqual(request, {
      v: f.v, type: "request", name: "mcp__s__lookup", input: { key: "value" }, toolUseID: "use", requestId: "ask",
      mcpServer: { name: "s", source: "project" }, decisionReason: "reason",
      title: "Look up?", displayName: "Lookup", description: "Look up a value",
      matchedAskRule: { source: "user", toolName: "alias", ...(pattern ? { ruleContent: "pattern" } : {}) },
    });
    f.send("reply", { id, action: "allow" });
    assert.deepEqual(await f.next(), { v: f.v, type: "reply", id, found: true, behavior });
    assert.deepEqual((await f.next()).event, { type: "result", subtype: behavior, is_error: false });
  }
});

// A one-time grant covers only the input that made it across the pipe.
// Check both the adapter receipt and what the SDK sees after mutation.
test("permission input survives JSON and stays fixed through approval", { timeout: 5000 }, async (t) => {
  const f = await scenario(t, "exact");
  for (let i = 0; i < 3; i++) {
    assert.deepEqual(await f.next(), { v: f.v, type: "refused", reason: "encoding", toolUseID: "w" });
    assert.equal((await f.next()).event.subtype, "deny");
  }
  let prior;
  for (const behavior of ["deny", "allow"]) {
    const request = await f.next();
    assert.equal(request.type, "request");
    assert.equal(request.requestId, "r");
    if (prior) {
      assert.notEqual(request.id, prior);
      f.send("reply", { id: prior, action: "allow" });
      assert.deepEqual(await f.next(), { v: f.v, type: "reply", id: prior, found: false });
    }
    prior = request.id;
    assert.deepEqual(request.input, { nested: { path: "shown" } });
    f.send("reply", { id: request.id, action: "allow" });
    assert.deepEqual(await f.next(), { v: f.v, type: "reply", id: request.id, found: true, behavior });
    assert.deepEqual((await f.next()).event, { type: "result", subtype: behavior, is_error: false });
  }
});

// A generic permission grant carries no answer. Even a real answer is
// valid only for a root question. Check what reached the SDK too.
test("only a root question takes an answer", { timeout: 5000 }, async (t) => {
  const f = await scenario(t, "questions");
  const answers = { "Which?": "A" };
  for (
    const [action, value, behavior, agent] of [["allow", undefined, "deny"], ["answer", {}, "deny"], [
      "answer",
      answers,
      "allow",
    ], ["answer", answers, "deny", "child"]]
  ) {
    const request = await f.next();
    assert.equal(request.name, "AskUserQuestion");
    assert.equal(request.agentID, agent);
    f.send("reply", { id: request.id, action, answers: value });
    assert.equal((await f.next()).behavior, behavior);
    assert.deepEqual((await f.next()).event, { type: "result", subtype: behavior, is_error: false });
  }
});

// A refusal has to leave the same Query usable. A later Allow on a
// sibling request must not answer the first one or change what runs.
test("only the live callback can approve its original input once", { timeout: 5000 }, async (t) => {
  const f = await fixture(t);
  f.send("load", { root: f.root, cwd: f.cwd });
  assert.deepEqual(await f.next(), { v: f.v, type: "loaded", version: "0.3.354" });
  f.send("open", { exclude_isolation: true, cwd: f.cwd, cli: process.execPath, session: "test", mode: "auto" });
  assert.deepEqual(await f.next(), {
    v: f.v, type: "catalog", version: "2.1.354", models: [], active: "active-model", hooks: true, clear: false,
    ...(f.v >= 2 ? { compact: false, summary: true } : {}),
  });
  f.send("auto");
  assert.deepEqual(await f.next(), { v: f.v, type: "mode", refused: true });
  f.send("interrupt");
  assert.deepEqual(await f.next(), { v: f.v, type: "interrupt", failed: true });
  f.send("clear", { id: "c" });
  assert.deepEqual(await f.next(), { v: f.v, type: "clear_refused", id: "c" });
  // Identical literal text from two sources must reach the SDK with different authorship.
  f.send("send", { id: "agent", text: "/clear", synthetic: true });
  assert.equal((await f.next()).event.user_message_uuid, "agent");
  f.send("send", { text: "/clear" });
  assert.deepEqual((await f.next()).event, { type: "system", subtype: "init" });
  assert.deepEqual((await f.next()).event, { type: "assistant", error: "api_error", blocks: [] });
  assert.deepEqual((await f.next()).event, { type: "unknown", name: "future_event" });
  const a = await f.next(), b = await f.next();
  assert.equal(a.agentID, "first");
  assert.equal(b.agentID, "second");
  assert.equal(a.input.file_path, "λ");
  assert.notEqual(a.id, b.id);
  f.send("reply", { id: b.id, action: "allow", input: { file_path: "wrong" } });
  assert.deepEqual(await f.next(), { v: f.v, type: "reply", id: b.id, found: true, behavior: "allow" });
  assert.deepEqual(await f.next(), { v: f.v, type: "withdraw", id: a.id });
  assert.deepEqual((await f.next()).event, { type: "result", subtype: "allow", session_id: "deny", is_error: false });
  for (const id of [a.id, b.id]) {
    f.send("reply", { id, action: "allow" });
    assert.deepEqual(await f.next(), { v: f.v, type: "reply", id, found: false });
  }
  f.child.stdin.end();
  assert.equal(await f.closed, 0);
  assert.equal(f.stderr(), "");
});

// The host can still be replaying the old conversation to a replacement
// supervisor. The reset has to invalidate replies here, before it arrives.
test("a newly available built-in clear retires the old request locally", { timeout: 5000 }, async (t) => {
  const f = await fixture(t);
  f.send("load", { root: f.root, cwd: f.cwd });
  assert.equal((await f.next()).type, "loaded");
  f.send("open", { exclude_isolation: true, cwd: f.cwd, cli: process.execPath, session: "old", mode: "bypassPermissions" });
  const setup = [await f.next(), await f.next()];
  assert.ok(setup.some((x) => x.type === "catalog"));
  assert.ok(setup.some((x) => x.event?.subtype === "commands_changed" && x.event.clear));
  f.send("clear", { id: "clear" });
  const request = await f.next();
  assert.equal(request.type, "request");
  assert.deepEqual((await f.next()).event, {
    type: "conversation_reset",
    new_conversation_id: "new",
    user_message_uuid: "clear",
  });
  assert.equal((await f.next()).event.subtype, "deny");
  f.send("reply", { id: request.id, action: "allow" });
  assert.equal((await f.next()).found, false);
  f.child.stdin.end();
  assert.equal(await f.closed, 0);
});

// A partial write must never become an operation, even at EOF. A protocol
// error must not echo arbitrary user text from the input in diagnostics.
for (const name of ["wrong version", "truncated", "over limit"]) {
  test(name, { timeout: 5000 }, async (t) => {
    const f = await fixture(t);
    const command = JSON.stringify({
      v: name === "wrong version" ? (f.v === 1 ? 2 : 1) : f.v,
      op: "load",
      root: f.root,
      padding: "private".repeat(name === "over limit" ? 150000 : 1),
    });
    f.child.stdin.on("error", (error) => assert.ok(["EPIPE", "ECONNRESET"].includes(error.code)));
    assert.equal(f.child.exitCode, null);
    f.child.stdin.end(command + (name === "truncated" ? "" : "\n"));
    assert.equal(await f.closed, 1);
    assert.equal((await f.lines.next()).done, true);
    assert.equal(f.stderr(), "Claude adapter failed.\n");
  });
}
