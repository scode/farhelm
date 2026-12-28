/**
 * Stand in for a Query on hosts without Claude. Rust checks these counts independently of
 * helper receipts, including before any input and while the callback is blocked. A scripted
 * tool error records what this peer did with the answer. Only the SDK run tests Claude.
 */
export async function start(dir: string, pending: (id: string, request: string) => Promise<void>) {
  const counts = { prompts: 0, denials: 0, errors: 0, requests: 0, rejected: 0 };
  const record = () => Deno.writeTextFile(`${dir}/peer.json`, JSON.stringify(counts));
  await record();
  return {
    async prompt(id: string, text: string) {
      if (text !== "proof-one") throw new Error("unexpected prompt at peer");
      counts.prompts++;
      counts.requests++;
      await record();
      // This fixture only supports denial. An abandoned promise never counts as one.
      await pending(id, crypto.randomUUID());
      counts.denials++;
      counts.requests++;
      counts.errors++;
      await record();
      return counts;
    },
    close: () => Promise.resolve(),
  };
}
