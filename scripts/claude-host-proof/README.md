# Claude across a disconnect

## Replace the supervisor

Opt in with `python3 -B scripts/claude-host-proof/run.py --driver`. Use the Linux setup below. This also downloads a
pinned Node executable. On Linux, run only through the wrapper. The ignored Rust test uses paths private to the
container.

The first supervisor creates a Guarded session and exits while a Write waits for approval. Its replacement loads the
session, denies that request on the same host, approves a separate Write and submits two choices on a question. The
provider checks the denial and the answer. Only the approved file should exist. The next two prompts exercise the stop
request the pane sends on Escape, first during another Write approval and then with a background Bash command running.
The command must echo a byte sent after the turn was cancelled. Closing the socket lets it finish. The session must
return to idle. A Restart without a checked launch must leave the CLI running. Stop must then end both the adapter and
the CLI. On cold Restart the fourth prompt sends `/clear` as ordinary text. The provider must receive that literal
prompt with the first exchange in its history. The pane must receive the answer under the original Claude session ID.
The explicit Clear action must withdraw that ID. Restart must refuse before the next prompt. The prompt `proof-five`
reaches the provider without the old history and gets an answer under a new session ID on the same adapter.

After the literal `/clear` reply and again after `proof-five`, the pane must offer Compact. Each time, the provider
returns a distinct summary. Farhelm must report success and an estimated context reading against Claude's effective
window before the next prompt. The provider rejects any extra model call, including one to measure context. A follow-up
must carry the summary and get an answer in the same conversation.

After another Stop and Restart, `proof-six` must carry the second summary and its follow-up, with no pre-Clear history.
The pane must still have the original reply to `proof-five`. The new turn starts another background command. The test
pauses the adapter, sends Clear and reconnects to the host while Clear is pending. After the reset the pane must warn
about the running command and the command must still answer.

This uses the production launch shim, host, Rust driver, Node adapter, SDK and CLI. The supervisor gets a trusted
selection directly. The login shell supplies a disposable profile and a loopback endpoint. A stand-in for `npm root -g`
points to the staged SDK. Explicit ask rules exercise the callbacks without a live classifier. The test disables systemd
scopes and doesn't exercise the helm, desktop or account setup.

## Replace the supervisor on a Mac

NOTE: Only on a Mac you will throw away. There is no container here. The test writes fixed paths under `/tmp` and
nothing stops the installed Claude from using the network.

`macos.ts` runs the same test with the Node.js, SDK and Claude Code installed for the user, found through the real login
shell. Install them first, on an Apple silicon Mac. Close any other Claude session, since the test expects to find
exactly one. Build the two programs and pass them by absolute path:

- `cargo build --locked -p farhelm`
- `cargo test --locked --no-run -p farhelm-supervisor --lib`, which prints the test binary's path
- `deno run -A scripts/claude-host-proof/macos.ts --disposable TEST_BINARY FARHELM`

Delete `/tmp/project` and `/tmp/home` before running it again. To cover a remote Mac, run it from a launchd job with
`LimitLoadToSessionType` set to `Background`, which is how the supervisor runs there. Neither way tests the sign-in.

## Replace the host client

This developer fixture asks a local Messages endpoint for one Write and denies it. It uses a dummy API key. It cannot
show whether a subscription is eligible, how a request would be billed or what a classifier would decide. A subscription
account isn't involved in either test.

From the checkout root, opt in with `python3 -B scripts/run-harness-drift.py --claude-host-proof`. Use Linux x86_64 with
rootless Podman, a Rust build environment and Python 3.11 or later. Setup builds the checkout's client and Farhelm and
fetches Ubuntu by digest and three npm archives by exact version and integrity. No package installation or lifecycle
scripts run. The Agent SDK and its matching Claude Code executable are subject to Anthropic's terms. The downloads are
temporary. The runner checks the executable against the SDK manifest and prints the SHA-256 of each staged file.

The runner mounts those files, the fixture modules and the two Rust binaries read-only. The disposable container has
only loopback. The check for an unreachable nonlocal address precedes the version check. The two peers each get a fresh
project, home and config. The scripted peer checks the test protocol. Only the SDK peer can show what reached the
provider through the real CLI. Both use the same launch shim, wrapper and host.

Direct SDK controls require a denied Write in both reported modes. Only default should call the client and include its
denial marker in the tool error. The dontAsk case requires no callback. The wrapped case also runs in default mode, with
a pending decision across disconnect.

Before the SDK import, the fixture refuses missing trust, unexpected directories and misplaced staged files. The runner
checks a real helper refusal and uses an inert project module to test the gate separately. A synthetic version mismatch
exercises the guard shared by preflight and SDK initialization. These checks establish only fixture policy. They do not
test Claude's trust prompts, hooks or settings.

For just the scripted peer use `python3 -B scripts/run-harness-drift.py --claude-host-proof --scripted-only` with Deno
2.x installed. That runs locally without Podman, the SDK or Claude. Both commands use the test recorder. An unavailable
platform is unverified. An ignored test in the ordinary suite tells you nothing about either peer.

The test checks that initialization sent no prompt, waits for the callback, checkpoints its identity, drops the client
and attaches a replacement to the same host. Only the replacement denies the Write. The provider must see one prompt and
one denial as a tool error. The file must be absent. The helper stays alive throughout. This says nothing about cold
resume or the supervisor driver.

The scripted peer also holds a child decision through a split frame, input backpressure and lost receipts. It records
effects independently so the client can distinguish a pipe write from an applied answer. The helper limits each line to
8192 bytes before LF, four corrections to 4096 bytes total, receipts to the last four commands and snapshot state to 434
bytes. These are fixture limits. An interrupt can bypass the correction budget but cannot overtake bytes already queued
at the host. After journal eviction only a complete, current snapshot can restore the question. History stays
incomplete. A stale answer cannot settle a withdrawn callback. A separate case kills the helper and checks that the
session owner still has to stop a surviving descendant after host exit.

On a disposable Linux worker with the repository's self-SSH bootstrap, run
`python3 -B scripts/claude-host-proof/run.py --scripted-only --ssh-localhost`. One SSH session starts the host,
checkpoints the question and logs out. A second session must find the same host and finish the denial. The worker owns
the temporary directory across both sessions. This tests logout with a known checkpoint, not network failure mid-write.

During a recorded test the runner forwards cancellation and waits for the recorder. Cancelling or timing out a
scripted-only run stops the test client before its own cleanup. Its detached host and helper can stay until another
Farhelm test run sweeps their `/tmp/fh-it.*` directory, at least five minutes later. Rerunning this proof does not sweep
it.

The runner removes its temporary directory and container on exit and keeps the recorder's evidence. If interrupted use
the exact names it printed with `podman rm --force --ignore <container>` and `rm -r -- <staging-directory>`. The pinned
Ubuntu image stays in the shared Podman cache for the environment tests.
