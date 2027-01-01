// This endpoint speaks the public streaming Messages API. The SDK and its CLI own everything between
// Query and HTTP. See https://platform.claude.com/docs/en/build-with-claude/streaming.

export const key = "dummy-local-proof";
export const toolId = "toolu_local_write";
export const denial = "denied-by-proof-client";

/** A single complete assistant block. Splitting the tool input out matters because a streamed tool
 * starts with empty input, and the CLI needs the subsequent delta to construct the actual Write. */
function reply(model: string, tool?: { name: string; id: string; input: object }, text = "finished") {
  const block = tool ? { type: "tool_use", name: tool.name, id: tool.id, input: {} } : { type: "text", text: "" };
  const delta = tool
    ? { type: "input_json_delta", partial_json: JSON.stringify(tool.input) }
    : { type: "text_delta", text };
  const message = {
    type: "message",
    id: "msg_" + crypto.randomUUID(),
    role: "assistant",
    model,
    content: [],
    stop_reason: null,
    stop_sequence: null,
    usage: { input_tokens: 1, output_tokens: 0 },
  };
  const events = [
    { type: "message_start", message },
    { type: "content_block_start", index: 0, content_block: block },
    { type: "content_block_delta", index: 0, delta },
    { type: "content_block_stop", index: 0 },
    {
      type: "message_delta",
      delta: { stop_reason: tool ? "tool_use" : "end_turn", stop_sequence: null },
      usage: { output_tokens: 1 },
    },
    { type: "message_stop" },
  ];
  return new Response(events.map((event) => `event: ${event.type}\ndata: ${JSON.stringify(event)}\n\n`).join(""), {
    headers: { "content-type": "text/event-stream" },
  });
}

interface Block {
  type: string;
  text?: string;
  tool_use_id?: string;
  is_error?: boolean;
  content?: unknown;
}

/** Observe the two requests independently of the helper's command receipts. The second includes the
 * first prompt as history. Count occurrences inside each request, since adding across requests would
 * turn a normal follow-up into a duplicate. The denial marker distinguishes a client answer from a
 * Write that failed for some other reason. The policy-only control requires the marker to be absent. */
export function provider(dir: string, policyOnly = false) {
  const counts = { prompts: 0, errors: 0, denials: 0, requests: 0, rejected: 0 };
  const record = () => Deno.writeTextFileSync(dir + "/peer.json", JSON.stringify(counts));
  record();
  let calls = 0;
  let failed = false;
  const server = Deno.serve({
    hostname: "127.0.0.1",
    port: 0,
    onListen() {},
    onError() {
      failed = true;
      counts.rejected++;
      record();
      return new Response(null, { status: 400 });
    },
  }, async (request) => {
    // Persist even late or malformed traffic. Rust reads the counts after helper exit.
    counts.requests++;
    record();
    if (new URL(request.url).pathname !== "/v1/messages") throw new Error("unexpected provider path");
    const turn = ++calls;
    if (turn > 2 || request.headers.get("x-api-key") !== key) throw new Error("unexpected Messages request");
    const body: { model: string; messages: { role: string; content: string | Block[] }[] } = await request.json();
    const blocks = body.messages.filter((m) => m.role === "user").flatMap((m): Block[] =>
      typeof m.content === "string" ? [{ type: "text", text: m.content }] : m.content
    );
    counts.prompts = blocks.reduce((sum, block) => sum + (block.text?.split("proof-one").length ?? 1) - 1, 0);
    const results = blocks.filter((b) => b.type === "tool_result");
    const errors = results.filter((b) => b.tool_use_id === toolId && b.is_error === true);
    counts.errors = errors.length;
    counts.denials = errors.filter((b) => JSON.stringify(b.content)?.includes(denial)).length;
    record();
    if (
      counts.prompts !== 1 || results.length !== turn - 1 || counts.errors !== turn - 1 ||
      counts.denials !== (policyOnly ? 0 : turn - 1)
    ) {
      throw new Error("unexpected prompt or tool response");
    }
    return reply(
      body.model,
      turn === 1
        ? { name: "Write", id: toolId, input: { file_path: dir + "/forbidden.txt", content: "forbidden" } }
        : undefined,
    );
  });
  return {
    url: `http://127.0.0.1:${server.addr.port}`,
    check(expected: number) {
      if (failed || calls !== expected) throw new Error(`expected ${expected} valid Messages requests, saw ${calls}`);
      return { ...counts };
    },
    close: () => server.shutdown(),
  };
}

/** The supervisor picks a new port per command inside the container.
 * Only a process still running after Escape or Clear can echo its byte. */
function background(model: string, id: string) {
  const port = Number(Deno.readTextFileSync("/tmp/command-port"));
  const command = `/stage/node -e 'const s=require("net").connect(${port},"127.0.0.1");s.pipe(s)'`;
  return reply(model, { name: "Bash", id, input: { command, run_in_background: true } });
}

/** Observe the tool answers and cold resume on the Messages side. */
export async function driverProof(env: Record<string, string>) {
  Deno.mkdirSync("/tmp/project");
  Deno.mkdirSync(env.CLAUDE_CONFIG_DIR, { recursive: true });
  // The offline provider can't supply the auto classifier. Require
  // explicit one-shot decisions in the disposable profile instead.
  Deno.writeTextFileSync(
    env.CLAUDE_CONFIG_DIR + "/settings.json",
    JSON.stringify({ permissions: { ask: ["Write", "Bash"] } }),
  );
  let step = 0;
  let failed = false;
  let resumed = false;
  let cleared = false;
  let compact: "expected" | "summarized" | "continued" = "expected";
  let reopened = false;
  let launched = false;
  let notified = false;
  const server = Deno.serve({
    hostname: "127.0.0.1",
    port: 0,
    onListen() {},
    onError(e) {
      failed = true;
      console.error(e);
      return new Response(null, { status: 400 });
    },
  }, async (request) => {
    if (new URL(request.url).pathname !== "/v1/messages" || request.headers.get("x-api-key") !== key) {
      throw Error("unexpected route");
    }
    const body = await request.json();
    const history = JSON.stringify(body.messages);
    console.log("messages", step, body.model, history.length);
    // The first prompt after Clear can have a trailing system message.
    // Match a whole user text block. Neither command markup nor a tool
    // result quoting the prompt counts as a submission.
    const latest = body.messages.at(body.messages.at(-1)?.role === "system" ? -2 : -1);
    const userText = (text: string) =>
      latest?.role === "user" && (latest.content === text ||
        (Array.isArray(latest.content) && latest.content.some((b: Block) => b.type === "text" && b.text === text)));
    if (reopened && !launched) {
      const result = latest?.content?.filter?.((b: Block) => b.tool_use_id === "toolu_after_clear");
      if (latest?.role !== "user" || result?.length !== 1 || result[0].is_error) {
        throw Error("expected the second background launch result");
      }
      launched = true;
      return reply(body.model, undefined, "resumed after clear");
    }
    if (launched) {
      if (notified || !JSON.stringify(latest).includes("task-notification") || history.includes("proof-six")) {
        throw Error("unexpected history after the second Clear");
      }
      notified = true;
      return reply(body.model, undefined, "second command finished");
    }
    // A passive context read must never get a model turn. Accept just
    // the summary request and a prompt carrying the marker we returned.
    const phase = cleared ? "after-clear" : "before-clear";
    const marker = "summary-" + phase;
    const oldHistory = /proof-(one|two|three)|first complete|cold complete|before-clear/.test(history);
    if (resumed && compact === "expected") {
      const prior = cleared ? "new conversation complete" : "cold complete";
      if (
        !history.includes(prior) || !/summar/i.test(JSON.stringify(latest)) ||
        (cleared && (oldHistory || history.split("proof-five").length !== 2))
      ) {
        throw Error("expected compaction " + phase);
      }
      compact = "summarized";
      return reply(body.model, undefined, "<summary>" + marker + "</summary>");
    }
    if (resumed && compact === "summarized") {
      if (!userText("continue-" + phase) || !history.includes(marker) || (cleared && oldHistory)) {
        throw Error("expected follow-up to compaction " + phase);
      }
      compact = "continued";
      return reply(body.model, undefined, "continued-" + phase);
    }
    if (cleared && userText("proof-six")) {
      if (
        reopened || history.split("proof-six").length !== 2 || oldHistory || !history.includes(marker) ||
        history.split("continue-after-clear").length !== 2 || !history.includes("continued-after-clear")
      ) {
        throw Error("wrong conversation after restarting the cleared session");
      }
      reopened = true;
      return background(body.model, "toolu_after_clear");
    }
    if (resumed && userText("proof-five")) {
      if (
        cleared || history.split("proof-five").length !== 2 || oldHistory
      ) {
        throw Error("old history or duplicate prompt after Clear");
      }
      cleared = true;
      compact = "expected";
      return reply(body.model, undefined, "new conversation complete");
    }
    if (step >= 7 && userText("/clear")) {
      // The pane can carry history by itself. Check that the new CLI
      // also restored it, without replaying the first launch prompt.
      if (resumed || history.split("proof-one").length !== 2 || !history.includes("first complete")) {
        throw Error("missing or duplicated cold conversation");
      }
      resumed = true;
      return reply(body.model, undefined, "cold complete");
    }
    if (!resumed && step === 7) {
      // Claude may bring the completion notification back to the model.
      if (!history.includes("task-notification")) throw Error("unexpected follow-up");
      step++;
      return reply(body.model, undefined, "command finished");
    }
    if (step === 6) {
      const result = body.messages.at(-1)?.content?.find?.((b: Block) => b.tool_use_id === "toolu_background");
      if (result?.is_error) throw Error("Bash refused: " + JSON.stringify(result.content).slice(0, 600));
      if (!result) throw Error("expected background launch result");
      step++;
      Deno.writeTextFileSync("/tmp/holding-root", "ready", { createNew: true });
      return new Promise<Response>((resolve) => {
        request.signal.addEventListener("abort", () => {
          console.log("aborted root");
          resolve(new Response(null, { status: 499 }));
        }, { once: true });
      });
    }
    if (history.split("proof-one").length !== 2) throw Error("missing or repeated initial prompt");
    const last = JSON.stringify(body.messages.at(-1));
    switch (++step) {
      case 1:
        return reply(body.model, {
          name: "Write",
          id: "toolu_reconnect",
          input: { file_path: "/tmp/project/denied", content: "forbidden" },
        });
      case 2: {
        // A policy refusal or an I/O error would also leave the file absent.
        // Require the adapter's answer on the call that survived replacement.
        const denied = body.messages.at(-1)?.content?.filter?.((b: Block) => b.tool_use_id === "toolu_reconnect");
        if (
          denied?.length !== 1 || denied[0].is_error !== true ||
          !JSON.stringify(denied[0].content)?.includes("Farhelm denied this request.")
        ) throw Error("missing reconnect denial");
        return reply(body.model, {
          name: "Write",
          id: toolId,
          input: { file_path: "/tmp/project/allowed", content: "approved" },
        });
      }
      case 3:
        if (!last.includes(toolId) || last.includes('"is_error":true')) throw Error("Write failed");
        return reply(body.model, {
          name: "AskUserQuestion",
          id: "toolu_question",
          input: {
            questions: [{
              question: "Which colors?",
              header: "Colors",
              multiSelect: true,
              options: [{ label: "Red", description: "Warm" }, { label: "Blue", description: "Cool" }],
            }],
          },
        });
      case 4:
        if (!last.includes("toolu_question") || !last.includes("Red, Blue")) throw Error("wrong answer");
        return reply(body.model, undefined, "first complete");
      case 5:
        if (!last.includes("proof-two")) throw Error("missing second prompt");
        return reply(body.model, {
          name: "Write",
          id: "toolu_cancel",
          input: { file_path: "/tmp/project/cancelled", content: "cancelled" },
        });
      case 6: {
        if (!last.includes("proof-three") || history.split("proof-two").length !== 2) {
          throw Error("unexpected prompt history");
        }
        return background(body.model, "toolu_background");
      }
      default:
        throw Error("unexpected turn");
    }
  });
  Deno.writeTextFileSync("/tmp/provider", "http://127.0.0.1:" + server.addr.port);
  // Only global-root discovery needs an npm stand-in. The login shell
  // supplies the disposable account to the actual probe and launch shim.
  Deno.mkdirSync("/tmp/bin");
  Deno.writeTextFileSync("/tmp/bin/npm", '#!/bin/sh\ntest "$*" = "root -g" && echo /global\n', { mode: 0o755 });
  Deno.writeTextFileSync(
    "/tmp/login",
    `#!/bin/sh
export PATH=/tmp/bin:/stage:/usr/bin:/bin HOME=/tmp/home CLAUDE_CONFIG_DIR=/tmp/home/config
export ANTHROPIC_API_KEY=dummy-local-proof CLAUDE_CODE_DISABLE_NONESSENTIAL_TRAFFIC=1
export ANTHROPIC_BASE_URL="$(cat /tmp/provider)"
exec /bin/bash --noprofile --norc "$@"
`,
    { mode: 0o755 },
  );
  const name = "service::core::tests::direct_agents::isolated_claude_driver";
  const result = await new Deno.Command("/client", {
    args: ["--ignored", "--exact", name, "--nocapture"],
    clearEnv: true,
    env,
    stderr: "inherit",
    signal: AbortSignal.timeout(210000),
  }).output();
  const report = new TextDecoder().decode(result.stdout);
  console.log(report);
  if (failed || !launched || step < 7 || !result.success || !report.includes("1 passed")) {
    throw Error("driver proof failed at step " + step);
  }
}
