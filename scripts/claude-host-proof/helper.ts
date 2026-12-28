/**
 * Disposable client of one Query. Rust starts this with an explicit runtime and a private
 * working directory. Only the host owns the pipes, so replacing its reader leaves a pending
 * decision here intact. Rust bounds the waits for startup and for each exchange separately.
 */
const version = 1;
const lineLimit = 8192; // UTF-8 bytes excluding LF, in either direction.
const uuid = /^[a-f0-9]{8}-(?:[a-f0-9]{4}-){3}[a-f0-9]{12}$/i;
const encoder = new TextEncoder();

/** Read one complete record at a time. Bound the partial line even if LF never arrives. */
async function* commands(generation: string): AsyncGenerator<Record<string, unknown>, never> {
  const input = new Uint8Array(4096);
  const line = new Uint8Array(lineLimit);
  const decoder = new TextDecoder("utf-8", { fatal: true });
  let used = 0;
  while (true) {
    const count = await Deno.stdin.read(input);
    if (count === null) throw new Error("input closed during proof");
    for (const byte of input.subarray(0, count)) {
      if (byte !== 10) {
        if (used === lineLimit) throw new Error("command too large");
        line[used++] = byte;
        continue;
      }
      const command = JSON.parse(decoder.decode(line.subarray(0, used)));
      used = 0;
      if (command?.v !== version || command.generation !== generation) throw new Error("wrong protocol or generation");
      yield command;
    }
  }
}

/** Hold the actual callback until the replacement reader answers that exact Write. */
async function main() {
  const [backend, generation, dir, requested] = Deno.args;
  if (requested !== String(version) || !uuid.test(generation)) throw new Error("invalid proof handshake");
  if (!dir.startsWith("/") || Deno.realPathSync(dir) !== Deno.cwd()) throw new Error("wrong proof directory");
  if (backend !== "scripted" && !(backend === "sdk" && Deno.env.get("FH_PROOF_ISOLATED") === "1")) {
    throw new Error("unsupported or unisolated backend");
  }

  function emit(kind: string, seq: number, fields = {}) {
    const line = JSON.stringify({ v: version, generation, kind, seq, ...fields });
    if (encoder.encode(line).length > lineLimit) throw new Error("event too large");
    console.log(line);
  }

  const input = commands(generation);
  const peer: typeof import("./scripted.ts") = await import(`./${backend}.ts`);
  let active: string | undefined;
  let decision: "waiting" | "denied" | undefined;
  const query = await peer.start(dir, async (id, request) => {
    if (
      decision || !active || id !== active || typeof request !== "string" || !request ||
      encoder.encode(request).length > 256
    ) {
      throw new Error("unexpected callback");
    }
    decision = "waiting";
    emit("pending", 1, { id, request });
    const { value: answer } = await input.next();
    if (answer.kind !== "deny" || answer.seq !== 2 || answer.id !== id || answer.request !== request) {
      throw new Error("expected denial of pending Write");
    }
    decision = "denied";
  });

  try {
    emit("ready", 0);
    const { value: prompt } = await input.next();
    const { id, text } = prompt;
    if (
      prompt.kind !== "prompt" || prompt.seq !== 1 || typeof id !== "string" || !uuid.test(id) || text !== "proof-one"
    ) {
      throw new Error("expected proof prompt");
    }
    active = id;
    const { denials, errors, prompts } = await query.prompt(id, text);
    if (decision !== "denied") throw new Error("prompt settled without denial");
    emit("done", 2, { id, denials, errors, prompts });
  } finally {
    await query.close();
  }
}

if (import.meta.main) await main();
