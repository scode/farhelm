#!/usr/bin/env -S deno run -A
// Run the Claude driver proof on a disposable Mac, which has no container to
// run it in. Claude, its SDK and Node are the ones installed for the user, and
// the real login shell has to find them, as in a launch from Farhelm.
//
// NOTE: Only for a Mac you will throw away. This writes fixed paths under /tmp
// and nothing stops the installed Claude from using the network. Its model
// requests go to the local stand-in, so no account or paid turn is needed.
//
//   deno run -A scripts/claude-host-proof/macos.ts --disposable TEST_BINARY FARHELM
import { driverProof } from "./messages.ts";

const [flag, client, farhelm] = Deno.args;
if (flag !== "--disposable" || !client || !farhelm) throw Error("usage: macos.ts --disposable TEST_BINARY FARHELM");
if (Deno.build.os !== "darwin" || Deno.build.arch !== "aarch64") throw Error("requires an Apple silicon Mac");

/** Ask the same kind of shell a launch uses. Startup files can print, so take the last line. */
function find(tool: string) {
  const shell = new Deno.Command("/bin/zsh", { args: ["-l", "-i", "-c", "command -v " + tool], stderr: "null" });
  const path = new TextDecoder().decode(shell.outputSync().stdout).trim().split("\n").at(-1);
  if (!path?.startsWith("/")) throw Error(tool + " isn't on the login shell's PATH");
  return path;
}

await driverProof({
  PATH: "/usr/bin:/bin:/usr/sbin:/sbin",
  HOME: Deno.env.get("HOME")!,
  CLAUDE_CONFIG_DIR: "/tmp/home/config",
  FH_PROOF_ISOLATED: "1",
  FH_PROOF_CLIENT: client,
  FH_PROOF_FARHELM: farhelm,
  FH_PROOF_NODE: find("node"),
  FH_PROOF_CLI: find("claude"),
}, `exec /bin/zsh "$@"`);
// The stand-in provider is still listening.
Deno.exit(0);
