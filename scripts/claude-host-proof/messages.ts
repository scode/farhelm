// This endpoint speaks the public streaming Messages API. The SDK and its CLI own everything between
// Query and HTTP. See https://platform.claude.com/docs/en/build-with-claude/streaming.

export const key = "dummy-local-proof";
export const toolId = "toolu_local_write";
export const denial = "denied-by-proof-client";

/** A single complete assistant block. Splitting the tool input out matters because a streamed tool
 * starts with empty input, and the CLI needs the subsequent delta to construct the actual Write. */
function reply(model: string, writePath?: string) {
  const block = writePath ? { type: "tool_use", name: "Write", id: toolId, input: {} } : { type: "text", text: "" };
  const delta = writePath
    ? { type: "input_json_delta", partial_json: JSON.stringify({ file_path: writePath, content: "forbidden" }) }
    : { type: "text_delta", text: "finished" };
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
      delta: { stop_reason: writePath ? "tool_use" : "end_turn", stop_sequence: null },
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
    return reply(body.model, turn === 1 ? dir + "/forbidden.txt" : undefined);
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
