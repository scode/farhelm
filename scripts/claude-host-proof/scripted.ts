/**
 * Stand in for a single Query on hosts without Claude. The Rust client reads the peer's
 * effects separately from the helper's receipts. The child and its tool error are synthetic.
 */
export function start(dir: string, pending: (id: string, request: string, child: string) => Promise<void>) {
  const counts = { prompts: 0, denials: 0, errors: 0, requests: 0, rejected: 0 };
  const effects: object[] = [];
  const child = crypto.randomUUID();
  const request = crypto.randomUUID();
  let cancelled = false;
  let active = "";

  // Every observation precedes the corresponding callback or reply. The helper never
  // consults this file, even when the host's journal has lost the whole exchange.
  function record() {
    Deno.writeTextFileSync(
      `${dir}/peer.json`,
      JSON.stringify({ ...counts, generation: Deno.args[1], child, request, effects }),
    );
  }
  record();
  return {
    async prompt(id: string, text: string) {
      if (text !== "proof-one") throw new Error("unexpected prompt at peer");
      active = id;
      counts.prompts++;
      counts.requests++;
      effects.push({ kind: "prompt", seq: 1, id, text });
      record();
      await pending(id, request, child);
      if (!cancelled) {
        counts.denials++;
        counts.requests++;
        counts.errors++;
        record();
      }
      return counts;
    },
    // A correction reaches the scripted peer while the first prompt is still waiting.
    // No second tool call or turn is implied.
    correct(seq: number, id: string, text: string) {
      counts.prompts++;
      counts.requests++;
      effects.push({ kind: "correct", seq, id, text });
      record();
    },
    // Only a returned denial counts as a tool error. A withdrawal or interrupt
    // ends this wait without applying any permission answer.
    withdraw() {
      cancelled = true;
      effects.push({ kind: "withdraw", request, child });
      record();
    },
    // Count every attempt independently of how often the promise can resolve.
    settle(kind: string, seq: number) {
      cancelled = kind !== "deny";
      if (cancelled) effects.push({ kind, seq, request, child });
      else effects.push({ kind, seq, id: active, request, child });
      record();
    },
    close: () => Promise.resolve(),
  };
}
