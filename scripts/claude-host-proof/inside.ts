import { checkVersion, Refused, withStartup } from "./sdk.ts";

// Only the pinned rootless container runs this program. Check the actual network namespace
// before even asking the CLI for its version. No DNS request or outside service is needed.
const interfaces = Array.from(Deno.readDirSync("/sys/class/net"), (entry) => entry.name);
if (interfaces.length !== 1 || interfaces[0] !== "lo") throw new Error("expected loopback only");
const loopback = Deno.listen({ hostname: "127.0.0.1", port: 0 });
loopback.close();
try {
  const connection = await Deno.connect({ hostname: "192.0.2.1", port: 443 });
  connection.close();
  throw new Error("nonlocal connection succeeded");
} catch (error) {
  if (!(error instanceof Deno.errors.NetworkUnreachable)) throw error;
}
console.log("loopback available, nonlocal network unreachable");
Deno.mkdirSync("/tmp/home");
const hashes = await new Deno.Command("/usr/bin/sha256sum", {
  args: ["/stage/deno", "/stage/claude", "/stage/sdk/sdk.mjs"],
  stdout: "inherit",
}).output();
if (!hashes.success) throw new Error("could not record staged hashes");

const env = {
  PATH: "/usr/bin:/bin",
  HOME: "/tmp/home",
  CLAUDE_CONFIG_DIR: "/tmp/home/config",
  CLAUDE_CODE_DISABLE_NONESSENTIAL_TRAFFIC: "1",
  FH_PROOF_ISOLATED: "1",
  FH_PROOF_DIR: "/fixture",
  FH_PROOF_DENO: "/stage/deno",
  FH_PROOF_SDK: "/stage/sdk/sdk.mjs",
  FH_PROOF_CLI: "/stage/claude",
};

/** Exercise the same gate that precedes the SDK import. Substitute a project module whose only
 * effect is a marker. Run the positive control last so a cached import can't hide an early load.
 * This tests the fixture's decision, independent of Claude's own settings and startup behavior. */
async function startupChecks() {
  const root = Deno.makeTempDirSync({ dir: "/tmp" });
  try {
    const project = root + "/project";
    const home = root + "/home";
    const config = root + "/config";
    for (const path of [project, home, config]) Deno.mkdirSync(path);
    const marker = root + "/loaded";
    const module = project + "/marker.mjs";
    Deno.writeTextFileSync(module, `Deno.writeTextFileSync(${JSON.stringify(marker)}, "loaded");`);
    const load = () => import(module);
    const trusted = { ...env, HOME: home, CLAUDE_CONFIG_DIR: config, FH_PROOF_TRUSTED_PROJECT: project };

    /** An unrelated I/O error or an invalid positive control must fail the whole study. */
    const refuse = async (reason: string, overrides: Record<string, string | undefined>, dir = project) => {
      try {
        await withStartup(dir, { ...trusted, ...overrides }, load);
        throw new Error("admitted fixture despite " + reason);
      } catch (error) {
        if (!(error instanceof Refused) || error.message !== reason) throw error;
      }
      if (Array.from(Deno.readDirSync(root)).some((entry) => entry.name === "loaded")) {
        throw new Error("project ran before refusal");
      }
    };
    // Drive the real entry point too. The trusted joined case must create peer.json.
    const refused = await new Deno.Command(env.FH_PROOF_DENO, {
      args: [
        "run",
        "--no-config",
        "--no-lock",
        "--no-npm",
        "--cached-only",
        "-A",
        "--import-map=/stage/sdk/imports.json",
        "/fixture/helper.ts",
        "sdk",
        crypto.randomUUID(),
        project,
        "1",
      ],
      cwd: project,
      clearEnv: true,
      env: { ...env, HOME: home, CLAUDE_CONFIG_DIR: config },
      stdin: "null",
      signal: AbortSignal.timeout(15000),
    }).output();
    if (
      refused.success || refused.stdout.length ||
      !new TextDecoder().decode(refused.stderr).includes("untrusted project") ||
      Array.from(Deno.readDirSync(project)).some((entry) => entry.name === "peer.json")
    ) throw new Error("helper did not refuse untrusted startup cleanly");
    await refuse("unisolated", { FH_PROOF_ISOLATED: undefined });
    await refuse("wrong SDK", { FH_PROOF_SDK: module });
    await refuse("missing profile", { CLAUDE_CONFIG_DIR: undefined });
    await refuse("unexpected fixture layout", { CLAUDE_CONFIG_DIR: home });
    Deno.symlinkSync(project, root + "/alias");
    await refuse("unexpected fixture layout", {}, root + "/alias");
    await refuse("untrusted project", { FH_PROOF_TRUSTED_PROJECT: undefined });
    await refuse("untrusted project", { FH_PROOF_TRUSTED_PROJECT: "" });
    await refuse("untrusted project", { FH_PROOF_TRUSTED_PROJECT: root });
    await refuse("covers home", { FH_PROOF_TRUSTED_PROJECT: home }, home);
    await refuse("covers home", { FH_PROOF_TRUSTED_PROJECT: root }, root);
    await refuse("missing profile", { HOME: undefined });
    await refuse("unexpected fixture layout", { HOME: config });
    await refuse("missing CLI", { FH_PROOF_CLI: root + "/absent" });
    await refuse("wrong CLI", { FH_PROOF_CLI: env.FH_PROOF_DENO });
    await withStartup(project, trusted, load);
    if (Deno.readTextFileSync(marker) !== "loaded") throw new Error("project marker control failed");
    console.log(
      "fixture refused missing, disabled and mismatched trust, home, ancestor, changed home, absent and wrong CLI",
    );
  } finally {
    Deno.removeSync(root, { recursive: true });
  }
}
await startupChecks();

const version = await new Deno.Command(env.FH_PROOF_CLI, {
  args: ["--version"],
  clearEnv: true,
  env: {
    PATH: env.PATH,
    HOME: env.HOME,
    CLAUDE_CONFIG_DIR: env.CLAUDE_CONFIG_DIR,
    CLAUDE_CODE_DISABLE_NONESSENTIAL_TRAFFIC: "1",
  },
}).output();
const cli = new TextDecoder().decode(version.stdout).trim();
// Supply a synthetic mismatch to the same guard used after SDK initialization.
try {
  checkVersion("2.1.353");
  throw new Error("accepted mismatched version");
} catch (error) {
  if (!(error instanceof Refused) || error.message !== "wrong CLI version") throw error;
}
checkVersion(cli.split(" ")[0]);
if (!version.success || Deno.version.deno !== "2.9.10") {
  throw new Error("unexpected executable version");
}
console.log("CLI", cli, "Deno", Deno.version.deno);
if (Deno.args[0] === "--driver") {
  const { driverProof } = await import("./messages.ts");
  // Check synthetic UUID attribution independently of the human-input
  // control. A missing result ID would leave the following turn waiting.
  await directDenial("default", true);
  // Only global-root discovery needs an npm stand-in.
  Deno.mkdirSync("/tmp/bin");
  Deno.writeTextFileSync("/tmp/bin/npm", '#!/bin/sh\ntest "$*" = "root -g" && echo /global\n', { mode: 0o755 });
  await driverProof(
    { ...env, FH_PROOF_CLIENT: "/client", FH_PROOF_FARHELM: "/farhelm", FH_PROOF_NODE: "/stage/node" },
    `export PATH=/tmp/bin:/stage:/usr/bin:/bin HOME=/tmp/home
exec /bin/bash --noprofile --norc "$@"`,
  );
  Deno.exit(0);
}

/** Hold the direct launch path constant while changing the requested permission mode. */
async function directDenial(mode: "dontAsk" | "default", synthetic = false) {
  const root = Deno.makeTempDirSync({ dir: "/tmp" });
  try {
    const project = root + "/project";
    const home = root + "/home";
    const config = root + "/config";
    for (const path of [project, home, config]) Deno.mkdirSync(path);
    const result = await new Deno.Command(env.FH_PROOF_DENO, {
      args: [
        "run",
        "--no-config",
        "--no-lock",
        "--no-npm",
        "--cached-only",
        "-A",
        "--import-map=/stage/sdk/imports.json",
        "/fixture/sdk.ts",
        mode,
        ...(synthetic ? ["--synthetic"] : []),
      ],
      clearEnv: true,
      env: { ...env, HOME: home, CLAUDE_CONFIG_DIR: config, FH_PROOF_TRUSTED_PROJECT: project },
      cwd: project,
      stdin: "null",
      stderr: "inherit",
      signal: AbortSignal.timeout(105000),
    }).output();
    console.log(mode, result.code, result.signal, "stdout bytes", result.stdout.length);
    if (!Array.from(Deno.readDirSync(project)).some((entry) => entry.name === "peer.json")) {
      throw new Error("no direct provider record");
    }
    const peer = JSON.parse(Deno.readTextFileSync(project + "/peer.json"));
    console.log("direct provider counts", peer);
    if (!result.success || result.stdout.length) throw new Error("direct SDK denial failed");
    if (
      peer.prompts !== 1 || peer.requests !== 2 || peer.errors !== 1 || peer.denials !== Number(mode === "default") ||
      peer.rejected !== 0 ||
      Array.from(Deno.readDirSync(project)).some((entry) => entry.name === "forbidden.txt")
    ) throw new Error("unexpected direct Write effect");
    console.log("direct Write denied", mode, { synthetic }, "marked denials", peer.denials);
  } finally {
    Deno.removeSync(root, { recursive: true });
  }
}
await directDenial("default");
await directDenial("dontAsk");

// A zero exit from libtest also means no test matched. Require an actual pass for each peer.
for (const backend of ["scripted", "sdk"]) {
  const cases = ["joined_denial"];
  if (backend === "scripted") cases.push("scripted_recovery", "scripted_gap", "scripted_limits", "scripted_lifetime");
  const result = await new Deno.Command("/client", {
    args: ["--ignored", "--exact", ...cases, "--test-threads=1", "--nocapture"],
    clearEnv: true,
    env: { ...env, FH_PROOF_BACKEND: backend },
    stderr: "inherit",
  }).output();
  const report = new TextDecoder().decode(result.stdout);
  console.log(backend, report);
  if (!result.success || cases.some((name) => !report.includes(`test ${name} ... ok`))) {
    throw new Error(backend + " proof failed");
  }
}
