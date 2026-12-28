/**
 * Disposable client of one Query. The host owns the pipes, so replacing its reader leaves a
 * pending callback intact. The SDK and scripted runs share the command and snapshot protocol.
 * Only the scripted run accepts fault injection and work beyond the first denial.
 */
const version = 1;
const lineLimit = 8192; // UTF-8 bytes excluding LF, in either direction.
const uuid = /^[a-f0-9]{8}-(?:[a-f0-9]{4}-){3}[a-f0-9]{12}$/i;
const encoder = new TextEncoder();
type Command = Record<string, unknown>;

/** Discard an entire oversized line. A valid-looking suffix is never a command. */
async function* commands(): AsyncGenerator<Command, never> {
  const input = new Uint8Array(4096);
  const line = new Uint8Array(lineLimit);
  const decoder = new TextDecoder("utf-8", { fatal: true });
  let used = 0;
  let overflow = false;
  while (true) {
    const count = await Deno.stdin.read(input);
    if (count === null) throw new Error("input closed during proof");
    for (const byte of input.subarray(0, count)) {
      if (byte !== 10) {
        if (used === lineLimit) overflow = true;
        else line[used++] = byte;
        continue;
      }
      if (overflow) yield { overflow: true };
      else yield JSON.parse(decoder.decode(line.subarray(0, used)));
      used = 0;
      overflow = false;
    }
  }
}

/** Rust releases each scripted barrier once, even if the host connection has been replaced.
 * Poll a private marker because the pipe itself is deliberately full in the first case. */
async function barrier(dir: string, name: string) {
  const until = performance.now() + 60_000;
  while (performance.now() < until) {
    try {
      await Deno.stat(`${dir}/${name}`);
      return;
    } catch (error) {
      if (!(error instanceof Deno.errors.NotFound)) throw error;
    }
    await new Promise((resolve) => setTimeout(resolve, 20));
  }
  throw new Error(`timed out at ${name}`);
}

/** Serialize command application even while Query.prompt is blocked in its callback. */
async function main() {
  const [backend, generation, dir, requested] = Deno.args;
  if (requested !== String(version) || !uuid.test(generation)) throw new Error("invalid proof handshake");
  if (!dir.startsWith("/") || Deno.realPathSync(dir) !== Deno.cwd()) throw new Error("wrong proof directory");
  if (backend !== "scripted" && !(backend === "sdk" && Deno.env.get("FH_PROOF_ISOLATED") === "1")) {
    throw new Error("unsupported or unisolated backend");
  }

  // Event numbers order helper output across snapshots. Command sequences instead
  // identify mutations and stay the same across retries.
  let event = 0;
  function frame(kind: string, seq: number, fields = {}) {
    const line = JSON.stringify({ v: version, generation, event: ++event, kind, seq, ...fields });
    if (encoder.encode(line).length > lineLimit) throw new Error("event too large");
    return line;
  }
  function emit(kind: string, seq: number, fields = {}) {
    console.log(frame(kind, seq, fields));
  }

  // Retain only four bounded commands. Even after eviction a sequence can never be
  // applied again. A repeat reports the disposition, never a historical live request.
  const receipts = new Map<number, { command: string; outcome: string }>();
  let last = 0;
  function remember(command: Command, outcome: string) {
    receipts.set(++last, { command: JSON.stringify(command), outcome });
    receipts.delete(last - 4);
  }

  const input = commands();
  let active: string | undefined;
  let live: { id: string; request: string; child?: string } | undefined;
  let matrix = false;
  let answer: Command | undefined;
  let delayed: string | undefined;
  const corrections: string[] = [];
  let pendingBytes = 0;

  // A snapshot is one bounded record. Never split an oversized request into a prefix
  // that might be mistaken for a complete decision. The client can request less room.
  function snapshot(budget: unknown) {
    const state = {
      live: live ?? null,
      active,
      corrections,
      pendingBytes,
      last,
      receipts: Array.from(receipts, ([seq, r]) => [seq, r.outcome]),
    };
    const bytes = encoder.encode(JSON.stringify(state)).length;
    // Exactly three short corrections and four receipts fit. A fourth correction forces refusal.
    const complete = bytes <= 434 && (budget === undefined || (typeof budget === "number" && bytes <= budget));
    return frame("snapshot", 0, { bytes, complete, state: complete ? state : undefined });
  }

  // Both backends supply prompt and close. Only the scripted one has correction and
  // cancellation controls. Never ask the SDK for these as part of the joined denial.
  const peer: typeof import("./scripted.ts") = await import(`./${backend}.ts`);
  const query = await peer.start(dir, async (id, request, child) => {
    if (
      live || answer || !active || id !== active || typeof request !== "string" || !request ||
      encoder.encode(request).length > 256
    ) throw new Error("unexpected callback");
    live = { id, request, child };
    const line = frame("pending", 1, live);
    if (matrix && prompt.split === true) {
      // Wait for the reader to checkpoint the prefix, then wait again so stderr
      // definitely appears between the two stdout runs in the host's read order.
      Deno.stdout.writeSync(encoder.encode(line.slice(0, 16)));
      await barrier(dir, "prefix");
      console.error("between");
      await barrier(dir, "suffix");
      console.log(line.slice(16));
    } else console.log(line);
    answer = await commandLoop();
    if (!answer) throw new Error("closed with a pending callback");
    live = undefined;
    if (backend === "scripted" && !delayed) query.settle(String(answer.kind), last);
  });

  /** Read through retries and observations until the callback can settle, or the
   * client has finished checking the outcome. Only accepted mutations consume seq. */
  async function commandLoop(): Promise<Command | undefined> {
    while (true) {
      const { value: cmd } = await input.next();
      const { kind, id, text, seq } = cmd;
      if (cmd.overflow) emit("oversize", 0);
      else if (cmd.v !== version || cmd.generation !== generation) emit("incompatible", 0);
      else if (matrix && kind === "snapshot") {
        const sample = snapshot(cmd.budget);
        if (live && cmd.delay === true) {
          // Freeze the sample before letting the peer revoke the request. The withdrawal
          // consumes no client sequence and must reach the reader before the frozen reply.
          delayed = sample;
          await Deno.writeTextFile(dir + "/sampled", "");
          await barrier(dir, "withdraw");
          query.withdraw();
          return { kind: "withdraw" };
        }
        console.log(sample);
      } else if (matrix && kind === "close" && !live) return;
      else if (matrix && kind === "pause") {
        emit("paused", 0);
        await barrier(dir, "read");
      } else if (matrix && kind === "padding") {
        // Fill the real stdin pipe without consuming any receipt slots.
        continue;
      } else if (matrix && kind === "flood") {
        emit("flooding", 0);
        await barrier(dir, "flood");
        for (let i = 0; i < 24; i++) console.log(frame("history", 0, { text: "x".repeat(3500) }).padEnd(4095));
      } else if (typeof seq !== "number" || !Number.isSafeInteger(seq) || seq < 1 || seq > last + 1) {
        emit("invalid", 0);
      } else if (seq <= last) {
        const old = receipts.get(seq);
        if (!old) emit("unknown", seq);
        else if (old.command !== JSON.stringify(cmd)) emit("conflict", seq);
        else emit("duplicate", seq, { outcome: old.outcome });
      } else if (matrix && live && kind === "correct" && typeof text === "string" && text.length) {
        const size = encoder.encode(text).length;
        if (typeof id !== "string" || !uuid.test(id) || id === active || corrections.includes(id)) emit("invalid", seq);
        else if (pendingBytes + size > 4096 || corrections.length >= 4) emit("full", seq);
        else {
          query.correct(seq, id, text);
          corrections.push(id);
          pendingBytes += size;
          remember(cmd, "submitted");
          emit("submitted", seq, { id, pendingBytes });
        }
      } else if (
        live && (kind === "deny" || (matrix && kind === "interrupt")) &&
        id === live.id && cmd.request === live.request && (cmd.child ?? undefined) === live.child
      ) {
        if (matrix && cmd.hold === true) {
          // A parsed command can be outstanding even when the host reports every byte written.
          await Deno.writeTextFile(`${dir}/received`, String(seq));
          await barrier(dir, "apply");
        }
        remember(cmd, kind);
        return cmd;
      } else emit("stale", seq);
    }
  }

  let prompt: Command;
  try {
    emit("ready", 0);
    prompt = (await input.next()).value;
    const { id, text } = prompt;
    if (
      prompt.v !== version || prompt.generation !== generation || prompt.kind !== "prompt" || prompt.seq !== 1 ||
      typeof id !== "string" || !uuid.test(id) || text !== "proof-one"
    ) throw new Error("expected proof prompt");
    matrix = backend === "scripted" && prompt.matrix === true;
    active = id;
    if (backend === "scripted" && prompt.lifecycle === true) {
      // Give the owner one known process to clean up after the helper dies.
      // Neither pipe stays open on its account. The timer bounds its life
      // even if the test runner itself is killed before teardown.
      const child = new Deno.Command("/bin/sleep", {
        args: ["180"],
        stdin: "null",
        stdout: "null",
        stderr: "null",
      }).spawn();
      await Deno.writeTextFile(`${dir}/descendant`, String(child.pid));
    }
    remember(prompt, "submitted");
    const { denials, errors, prompts } = await query.prompt(id, text);
    if (!answer) throw new Error("prompt settled without decision");
    if (matrix && answer.hold === true) await barrier(dir, "receipt");
    emit("done", delayed ? 0 : last, { id, denials, errors, prompts, outcome: answer.kind });
    if (delayed) console.log(delayed);
    if (matrix) await commandLoop();
  } finally {
    await query.close();
  }
}

if (import.meta.main) await main();
