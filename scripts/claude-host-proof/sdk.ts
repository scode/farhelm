// Only the offline container stages this module's dependencies. Keep the import dynamic so the
// scripted proof on another machine never needs the SDK. The public contract used below is
// https://code.claude.com/docs/en/agent-sdk/typescript (0.3.354).
import { dirname } from "node:path";
import { pathToFileURL } from "node:url";
import { denial, key, provider, toolId } from "./messages.ts";

interface Request {
  requestId: string;
  toolUseID: string;
  agentID?: string;
  signal: AbortSignal;
}

/** Explicit policy refusals have stable reasons. Unexpected filesystem failures propagate. */
export class Refused extends Error {
  override name = "Refused";
}

/** Check both the staged executable and the version the SDK eventually reports. */
export function checkVersion(actual: unknown) {
  if (actual !== "2.1.354") throw new Refused("wrong CLI version");
}

type Paths = { home: string; config: string; cli: string; sdk: string };

/** The Rust fixture and the direct SDK controls each grant trust for one canonical directory. No terminal settings are read
 * or edited. The isolation flag records the runner's namespace check and cannot establish it.
 * Keep even the SDK import behind this boundary. Query could load project code before any input. */
export function withStartup<T>(
  dir: string,
  env: Record<string, string | undefined>,
  launch: (paths: Paths) => T,
): T {
  if (env.FH_PROOF_ISOLATED !== "1") throw new Refused("unisolated");
  const project = Deno.realPathSync(dir);
  if (env.FH_PROOF_TRUSTED_PROJECT !== project) throw new Refused("untrusted project");
  if (!env.HOME?.startsWith("/") || !env.CLAUDE_CONFIG_DIR?.startsWith("/")) throw new Refused("missing profile");
  const home = Deno.realPathSync(env.HOME);
  if (project === "/" || home === project || home.startsWith(project + "/")) throw new Refused("covers home");

  // Each fixture makes these siblings in a fresh directory. Detect drift in the effective environment
  // after the wrapper, before the SDK gets either directory.
  const root = dirname(project);
  const config = Deno.realPathSync(env.CLAUDE_CONFIG_DIR);
  if (
    project !== dir || project !== root + "/project" || home !== root + "/home" || config !== root + "/config" ||
    ![project, home, config].every((path) => Deno.statSync(path).isDirectory)
  ) throw new Refused("unexpected fixture layout");

  // Setup verifies the pair and mounts it read-only. Never execute a replacement to identify it.
  const cli = env.FH_PROOF_CLI;
  if (!cli) throw new Refused("missing CLI");
  try {
    if (Deno.realPathSync(cli) !== "/stage/claude" || cli !== "/stage/claude" || !Deno.statSync(cli).isFile) {
      throw new Refused("wrong CLI");
    }
  } catch (error) {
    if (error instanceof Deno.errors.NotFound) throw new Refused("missing CLI");
    throw error;
  }
  const sdk = env.FH_PROOF_SDK;
  if (sdk !== "/stage/sdk/sdk.mjs" || Deno.realPathSync(sdk) !== sdk || !Deno.statSync(sdk).isFile) {
    throw new Refused("wrong SDK");
  }
  return launch({ home, config, cli, sdk });
}

/** Compare the wrapper's actual cwd with the one the client asked for before admitting it. */
export async function start(dir: string, pending: (id: string, request: string) => Promise<void>) {
  if (Deno.cwd() !== dir) throw new Error("expected isolated fixture");
  return await withStartup(dir, Deno.env.toObject(), (paths) => joined(dir, pending, paths));
}

/** Keep the input stream open across client replacement. Direct controls reuse the same
 * Query setup, with either an immediate denial or no permission callback expected. */
async function joined(
  dir: string,
  pending: ((id: string, request: string) => Promise<void>) | undefined,
  { home, config, cli, sdk }: Paths,
) {
  const policyOnly = pending === undefined;
  const permissionMode = policyOnly ? "dontAsk" : "default";
  const { query } = await import(pathToFileURL(sdk).href);
  const peer = provider(dir, policyOnly);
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
        permissionMode,
        tools: ["Write"],
        settingSources: [],
        strictMcpConfig: true,
        maxTurns: 3,
        async canUseTool(name: string, args: Record<string, unknown>, request: Request) {
          if (
            ++callbacks !== 1 || !pending || !id || name !== "Write" || args.file_path !== dir + "/forbidden.txt" ||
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
      let reported = false;
      for await (const event of live) {
        if (event.type === "system" && event.subtype === "init") {
          if (event.permissionMode !== permissionMode) throw new Error("unexpected reported permission mode");
          reported = true;
        }
        if (event.type !== "result") continue;
        const ids = event.user_message_uuids;
        const denied = event.permission_denials;
        if (
          !reported || !id || event.session_id !== sessionId || event.subtype !== "success" ||
          event.is_error !== false ||
          ids?.length !== 1 || ids[0] !== id || callbacks !== (policyOnly ? 0 : 1) || answered === policyOnly ||
          denied?.length !== 1 || denied[0].tool_name !== "Write" || denied[0].tool_use_id !== toolId
        ) {
          throw new Error("SDK result did not confirm the prompt and its denied Write");
        }
        return peer.check(2);
      }
      throw new Error("SDK ended before result");
    })();
    const init = await Promise.race([live.initializationResult(), result]);
    checkVersion(init.claude_code_version);
    peer.check(0);
    return {
      prompt(uuid: string, text: string, synthetic = false) {
        if (id || text !== "proof-one") throw new Error("expected one joined prompt");
        id = uuid;
        input.resolve({
          type: "user",
          uuid,
          session_id: sessionId,
          parent_tool_use_id: null,
          message: { role: "user", content: text },
          ...(synthetic ? { isSynthetic: true, client_composed: true } : { origin: { kind: "human" } }),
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

// Only the direct controls invoke this module as a program. In default mode
// resolve the callback immediately, without involving the Rust client.
// See https://code.claude.com/docs/en/agent-sdk/permissions for dontAsk.
if (import.meta.main) {
  const dir = Deno.cwd();
  const [mode] = Deno.args;
  if (mode !== "dontAsk" && mode !== "default") throw new Error("missing direct control mode");
  const query = await withStartup(
    dir,
    Deno.env.toObject(),
    (paths) => joined(dir, mode === "default" ? () => Promise.resolve() : undefined, paths),
  );
  try {
    // A provider request proves delivery, but only a root result with
    // this UUID lets the driver settle an agent-supplied launch prompt.
    await query.prompt(crypto.randomUUID(), "proof-one", Deno.args[1] === "--synthetic");
  } finally {
    await query.close();
  }
}
