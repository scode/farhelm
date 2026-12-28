// Only the offline container stages this module's dependencies. Keep the import dynamic so the
// scripted proof on another machine never needs the SDK. The public contract used below is
// https://code.claude.com/docs/en/agent-sdk/typescript (0.3.354).
import { pathToFileURL } from "node:url";
import { denial, key, provider, toolId } from "./messages.ts";

interface Request {
  requestId: string;
  toolUseID: string;
  agentID?: string;
  signal: AbortSignal;
}

/** The staged files come from setup, outside the disposable sample project. The marker records
 * the runner's network check. It cannot by itself establish that the container is isolated. */
function staged(variable: string, dir: string) {
  const path = Deno.env.get(variable);
  if (!path?.startsWith("/") || Deno.realPathSync(path).startsWith(dir + "/")) {
    throw new Error(`missing or misplaced ${variable}`);
  }
  return path;
}

/** Hold exactly one SDK callback open while the Rust client goes away. The input stream stays open
 * until teardown so disconnecting never ends a Query or starts a new one with resume. */
export async function start(dir: string, pending: (id: string, request: string) => Promise<void>) {
  if (Deno.env.get("FH_PROOF_ISOLATED") !== "1" || Deno.cwd() !== dir) throw new Error("expected isolated fixture");
  const cli = staged("FH_PROOF_CLI", dir);
  const home = staged("HOME", dir);
  const config = staged("CLAUDE_CONFIG_DIR", dir);
  const { query } = await import(pathToFileURL(staged("FH_PROOF_SDK", dir)).href);
  const peer = provider(dir);
  const sessionId = crypto.randomUUID();
  const input = Promise.withResolvers<unknown>();
  const stop = Promise.withResolvers<void>();
  async function* prompts() {
    const item = await input.promise;
    if (item) yield item;
    await stop.promise;
  }
  let id: string | undefined;
  let callbacks = 0;
  let answered = false;
  let live: ReturnType<typeof query>;
  let closed = false;

  // Startup failure can leave both the CLI and the generator waiting for the first input.
  async function close() {
    if (closed) return;
    closed = true;
    try {
      live?.close();
    } finally {
      input.resolve(undefined);
      stop.resolve();
      await peer.close();
    }
  }

  try {
    live = query({
      prompt: prompts(),
      options: {
        sessionId,
        cwd: dir,
        pathToClaudeCodeExecutable: cli,
        env: {
          PATH: "/usr/bin:/bin",
          HOME: home,
          CLAUDE_CONFIG_DIR: config,
          ANTHROPIC_API_KEY: key,
          ANTHROPIC_BASE_URL: peer.url,
          CLAUDE_CODE_DISABLE_NONESSENTIAL_TRAFFIC: "1",
          CLAUDE_CODE_STARTUP_FAILURE_RESULTS: "1",
        },
        model: "sonnet",
        permissionMode: "default",
        tools: ["Write"],
        settingSources: [],
        strictMcpConfig: true,
        maxTurns: 3,
        async canUseTool(name: string, args: Record<string, unknown>, request: Request) {
          if (
            ++callbacks !== 1 || !id || name !== "Write" || args.file_path !== dir + "/forbidden.txt" ||
            args.content !== "forbidden" || request.toolUseID !== toolId || request.agentID !== undefined
          ) {
            return { behavior: "deny", message: "unexpected callback" };
          }
          request.signal.throwIfAborted();
          await pending(id, request.requestId);
          request.signal.throwIfAborted();
          answered = true;
          return { behavior: "deny", message: denial };
        },
      },
    });

    // An initialization reply establishes readiness before any input. Consume events in parallel so
    // a startup failure or an unsolicited result cannot be mistaken for the requested turn.
    const result = (async () => {
      for await (const event of live) {
        if (event.type !== "result") continue;
        const ids = event.user_message_uuids;
        const denied = event.permission_denials;
        if (
          !id || event.session_id !== sessionId || event.subtype !== "success" || event.is_error !== false ||
          ids?.length !== 1 || ids[0] !== id || callbacks !== 1 || !answered ||
          denied?.length !== 1 || denied[0].tool_name !== "Write" || denied[0].tool_use_id !== toolId
        ) {
          throw new Error("SDK result did not confirm the prompt and its denied Write");
        }
        return peer.check(2);
      }
      throw new Error("SDK ended before result");
    })();
    const init = await Promise.race([live.initializationResult(), result]);
    if (init.claude_code_version !== "2.1.354") throw new Error("unexpected CLI version");
    peer.check(0);
    return {
      prompt(uuid: string, text: string) {
        if (id || text !== "proof-one") throw new Error("expected one joined prompt");
        id = uuid;
        input.resolve({
          type: "user",
          uuid,
          session_id: sessionId,
          parent_tool_use_id: null,
          message: { role: "user", content: text },
          origin: { kind: "human" },
        });
        return result;
      },
      close,
    };
  } catch (error) {
    await close();
    throw error;
  }
}
