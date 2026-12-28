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
const version = await new Deno.Command(env.FH_PROOF_CLI, { args: ["--version"], clearEnv: true, env }).output();
const cli = new TextDecoder().decode(version.stdout).trim();
if (!version.success || !cli.startsWith("2.1.354 ") || Deno.version.deno !== "2.9.10") {
  throw new Error("unexpected executable version");
}
console.log("CLI", cli, "Deno", Deno.version.deno);

// A zero exit from libtest also means no test matched. Require an actual pass for each peer.
for (const backend of ["scripted", "sdk"]) {
  const result = await new Deno.Command("/client", {
    args: ["--ignored", "--exact", "joined_denial", "--nocapture"],
    clearEnv: true,
    env: { ...env, FH_PROOF_BACKEND: backend },
    stderr: "inherit",
  }).output();
  const report = new TextDecoder().decode(result.stdout);
  console.log(backend, report);
  if (!result.success || !report.includes("test joined_denial ... ok")) throw new Error(backend + " denial failed");
}
