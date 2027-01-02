# Validation: choosing and running checks

How to choose checks, the inventory of every CI-equivalent check and what it covers, reuse after a rebase, PR landing
authorization, CI, and the release workflow. Read `## Finishing work` and only the check sections relevant to your
change before choosing validation, running any runtime test, creating or updating a PR, merging one, or reporting work
as done (`AGENTS.md`, "Tests and validation"). Root `AGENTS.md` keeps only the short fence and read triggers; this file
is authoritative for the details.

NOTE: This file is a ~160 KB lookup inventory. Do not read unrelated check sections end to end, especially after context
compaction — read `## Finishing work` plus only the sections covering the crates, scripts, or workflows the change
touches.

## Finishing work

For changes to tests or their fixtures, apply `.agents/test-authoring.md` during authoring and supply its full text
verbatim to the independent reviewer. Use the review process selected for the task; this checklist does not request an
additional reviewer or a review swarm. Report concrete violations of the relevant contracts, not mechanical demands for
every bullet to appear in every test.

Run `python -B scripts/check-test-sleeps.py` with the isolated interpreter prepared in `docs/test-sleep-check.md` when
changing Rust tests, their helpers, or the checker. The CI workflow's formatting job runs this source-only check and
requires zero unannotated delays. A `sleep-ok` reason explains a deliberate observation window, scheduling stimulus, or
polling interval; it does not replace a readiness oracle or excuse an unverified fixture premise.

Before creating, updating, or merging a PR, or claiming work is done, make a judgment call about what validation would
add useful evidence. Never mechanically run the entire test battery. A PR, rebase, stack completion, or merge request is
not by itself a reason to launch it. The list below is the authoritative inventory of available CI-equivalent checks and
their coverage, not a checklist to execute in full.

Start with the actual diff, the successful checks already available, and the concrete risks still uncovered. Choose the
smallest set of checks likely to expose a regression in the affected behavior; no additional runtime tests is a valid
choice when existing evidence still covers the change. Widen only when a specific material risk or unresolved failure
needs broader coverage. Cross-cutting, security, lifecycle, installer, or release changes deserve careful assessment,
not an automatic full run. Before choosing a full battery, explain what risk it covers that existing evidence and
targeted checks cannot adequately cover. Cost does not excuse ignoring a material risk, but running more tests without
identifying one is not diligence.

For a documentation-only change that cannot affect generated artifacts or executable examples — ordinary Markdown
documentation, a lore entry, agent instructions, or comments with no doctest or generation role — do NOT run Rust,
JavaScript, desktop, installer, or provisioning tests. Run only formatters, linters, link checkers, or other checks that
actually inspect the changed files, if any exist. Do not run a check solely because it appears in the full gate list.

When building a stack, use targeted checks at each review unit to catch likely regressions while they are cheap to
localize. At the tip, assess the combined diff for interactions those checks did not cover. Stack completion does not
require another battery or the highest-cost gates; run broader checks only for identified coverage gaps. Apply the same
judgment when landing the stack.

Reuse is per command. Compare the tested revision with the current head, including upstream changes and conflict
resolutions after a rebase. A new commit hash does not invalidate a successful run. If extensive validation just
finished and a minor rebase preserves the tested behavior, reuse it without more runtime tests. If the rebase changes
behavior, run targeted checks most likely to expose a problem in those changes or their interactions; widen only when
that leaves a material gap. Resolve uncertainty by inspecting the diff before defaulting to execution. Failed,
interrupted, poorly identified runs, or runs whose coverage no longer applies are not evidence of a pass. Report checks
run now; checks reused, with the covered revision and why their coverage still applies; and checks skipped, with the
reason.

The CI workflow runs ONLY on demand: it has no push or pull-request trigger (removed 2026-09-12), so neither a PR, a
`gh pr ready`, nor a merge to main starts a run. PRs open as drafts and are marked ready only when the user asks to
publish them, or as part of landing them, never on the agent's own initiative. Landing is authorized only when the user
asks or where a flow's own file says so: plan landing, approved planning PRs, plan-review follow-ups and abandoned-plan
source updates, release fix forward, stable changelog/finalization PRs, its screenshot PR once the maintainer confirms
release, stable re-cut changelog PRs, RC announcements PRs, run-all-tests fixes, council records, and the todo flow.

When changing CI or release workflows, a check or test script, or the deflake sweep, update the inventory in
`.agents/validation.md` and the lists in `.agents/run-all-tests.md` in the same change.

Rustup reads the exact compiler version, rustfmt and clippy from `rust-toolchain.toml` for local, CI and release builds.
Bump that file's version in a deliberate PR. Purpose-specific targets are added to that toolchain by their scripts;
explicit `cargo +nightly` and `rustup ... --toolchain nightly` still select nightly for coverage.

For Rust execution, first put the pinned nextest on PATH using the guarded setup in `docs/test-run-evidence.md`. Run
from the checkout root with Python 3.11+ (Python 3.13+ on macOS). Use owned sandboxes for expensive, slow or
memory-heavy checks; small focused checks can run locally. The recorder's nextest mode enforces four global slots, zero
retries and failure on empty selection, and retains each run's configuration and JUnit report. Runtime `SKIPPED`
messages still require reading the retained output: an early-return test is a JUnit pass, not proof that its required
systemd or SSH substrate ran.

- The Linux `containerized_sessions` e2e module covers decoding historical stored choices, refusing creation and
  terminal/lifecycle/file access, and Delete. Its fixtures use stored rows without creating a container or base image.
  Delete uses installed Podman to confirm absence, or succeeds when Podman is missing. Select it with
  `cargo nextest run -p farhelm --test e2e -E 'test(containerized_sessions::)'`. Minimal cleanup/revocation unit tests,
  including missing-engine and unconfirmed-absence cases, use
  `cargo nextest run -p farhelm-supervisor --lib -E 'test(container::tests::)'`.
- The Linux `scoped_podman` e2e module uses a real systemd user manager and stand-ins for conmon and Podman. It checks
  that Stop, tab close and Delete call Podman for the right scopes while their monitors are still alive, including a tab
  with an exec monitor that cleanup must leave to the process reaper. Select it with
  `cargo nextest run -p farhelm --test e2e -E 'test(/^scoped_podman::/)'`. Read and report a runtime `SKIPPED` as
  missing scope coverage. Parser and failed-stop state checks use
  `cargo nextest run -p farhelm-supervisor --lib -E 'test(/^service::sweep::podman::tests::/)'`. The module also checks
  unresolved Podman cleanup notices on Stop, Restart and tab close, and in Delete's reply.
- The opt-in Linux `scoped_podman_real` e2e test uses rootless Podman with a systemd user manager and a static
  `/usr/bin/busybox`, verified with `file`. It runs the production probe and all its Podman commands in a private store
  and gives its three containers an offline root filesystem. It checks auto-removal, retained exited state, and a live
  container started outside Farhelm that the agent joined with `podman exec`. Select it with
  `cargo nextest run -p farhelm --test e2e --run-ignored only -E 'test(/^scoped_podman_real::/)'`. Read runtime
  `SKIPPED` output as missing real-engine coverage. The existing
  `a_dead_old_agents_scoped_job_is_ended_and_the_session_restarts_in_a_host` test covers the startup deadline with a
  stalled Podman command and a real scope that still must be reaped.
- The real Linux `podman_environments` e2e module uses a throwaway helm, the production provider and the ordinary
  in-container supervisor/installer. One recipe build covers a public GitHub managed checkout, endpoint credential
  delivery, ordinary grid/tab/file/upload/download protocols, a nonce-proven loopback HTTP relay, pause/Resume process
  survival, Stop and conversation Restart with a stand-in, helm reconnection, external-stop automatic start once, the
  user's environment Delete (unasked while paused, one that keeps the container for a session an agent inside created
  and reports the count, and the last session's, which seals and destroys the container) and nonforcing cleanup of an
  image held by another owned container. The explicitly ignored
  `real_ssh_environment_managed_checkout_and_ordinary_features` variant runs the same scenario through a real localhost
  SSH place on an owned, preconfigured machine. Select it with `--run-ignored only` and its exact test name when SSH
  acceptance is requested. It fails if strict passwordless localhost SSH is unavailable. This protocol coverage leaves
  native desktop opening and the desktop app's file-link gestures to their own checks. It requires the production
  rootless Podman probe to pass (Linux, at least 4.9.3, cgroup v2, systemd cgroup manager and usable user scopes), a
  working engine event backend, and the cached managed base
  `docker.io/library/ubuntu@sha256:fe81560990fae86dc4743202b2cb4d3df98d0bcf949173cecef15ce1127ef852`. The fixture
  requires that image to be present before it starts. Its production recipe build uses the network for apt and both
  official agent installers and clones the public repository from GitHub. Agent turns use a stand-in. Select it with
  `cargo nextest run -p farhelm --test e2e -E 'test(/^podman_environments::/)'`. Nextest reserves all four slots and
  allows 40 minutes for its 30-minute scenario, five-minute cleanup and teardown. The matching setup runs
  `bash scripts/build-podman-test-payloads.sh` once per selected suite. By default it adds the native musl Rust target,
  builds this source's CLI in `target/podman-test-build/` to keep the build and copy in one checkout even when ordinary
  Cargo targets are shared, checks that it is a static ELF and stages the release-shaped `farhelm` archive under
  `target/podman-test-payloads/`. Build tools include `musl-tools`, `file` and binutils. Only selections containing this
  module trigger that payload build. `FARHELM_HELM_PAYLOAD_DIR` can supply an absolute directory of matching staged
  payloads. Retain it intentionally with `--keep-farhelm-env FARHELM_HELM_PAYLOAD_DIR`. Automatic setup exposes that
  variable only to matching tests through nextest's setup environment. Archive workers receive prebuilt matching
  payloads from the Rust packer and retain its private `FARHELM_TEST_PODMAN_PAYLOAD_DIR` through the recorder. Cargo is
  unavailable on those workers. An intentional opt-out sets `FARHELM_TEST_SKIP_PODMAN=1` and passes
  `--keep-farhelm-env FARHELM_TEST_SKIP_PODMAN` to the recorder. Setup then skips the payload build and the test prints
  SKIPPED. Report that as missing real-environment coverage and exclude it from runtime pass evidence.
- `bash -n scripts/build-podman-test-payloads.sh` and `shellcheck scripts/build-podman-test-payloads.sh` inspect the
  focused payload producer. Its real artifact/install contract is exercised by the Podman e2e selection above.
- `cargo fmt --all -- --check`
- `cargo clippy --all-targets -- -D warnings` — the default members include the GPUI desktop GUI (`farhelm-gui`), so
  this lints it under the GUI bans in `crates/gui/clippy.toml` and needs the Linux packages named under the workspace
  nextest run below.
- `cargo clippy -p farhelm --bins -- -D warnings` — lints the shipped binary's configuration, in which the supervisor's
  `test-seams` feature is off; the `--all-targets` run above always has it on, because the e2e tests enable it through a
  dev-dependency.
- `python3 scripts/record-test-run.py --runner nextest --kind development --selection 'workspace Rust targets' --concurrency '4 nextest slots; retries 0' -- cargo nextest run --workspace --exclude farhelm-desktop`
  — executes applicable unit and integration targets, including the support crates omitted from default-members. Nextest
  starts a process per test and bounds concurrency across binaries; the e2e group has four slots, the two-host fixture
  reserves two, and the real Podman fixture reserves all four. The release gate runs this same selection, including the
  farhelm integration targets, after preparing rootless Podman, the runner's systemd user manager and bus environment, a
  verified transient user scope, its offline Ubuntu image, and the GPUI build packages named below. The workspace
  doctests keep the same package selection to reuse build outputs. Ordinary CI does not run this suite. Do not also run
  the old full libtest battery. Every terminal a test's supervisor creates is a terminal host: the e2e suite's
  in-process harness and its real supervisor process fixture start hosts from the built `farhelm`, and the supervisor's
  own unit tests that need a real terminal run in terminal hosts their test binary starts from itself
  (`hosts::test_program`, glibc Linux and macOS only). One test still starts a real tmux server: the test of a user's
  own tmux (stock `/usr/bin/tmux`) under a session's scope
  (`session_lifecycle::a_scoped_stop_leaves_jobs_in_a_session_started_stock_tmux_server`). It uses the machine's tmux
  and prints `SKIPPED` without one, which is missing coverage, not a pass; the release gate installs the distribution's
  tmux for it. On Linux the workspace run needs Python 3 at `/usr/bin/python3`: besides the e2e stand-ins named below,
  the supervisor's `managed_supervisor::` stop test runs a Python stand-in whose main thread exits before its other
  thread. `--workspace` also builds the GPUI desktop GUI (`farhelm-gui`), so on Linux this run and the doctest run below
  need GPUI's build dependencies: `pkg-config`, the fontconfig development package (`libfontconfig-dev`; fontconfig is
  found through pkg-config at build time) and the xkbcommon one (`libxkbcommon-dev`, linked directly). FreeType is used
  from the system when pkg-config finds version 24.3.18 or newer and is otherwise built from bundled sources with the
  C++ compiler. Wayland and Vulkan need no development package: they are loaded at run time.
- `python3 scripts/record-test-run.py --kind development --selection 'workspace doctests' --concurrency '4 doctest threads' -- cargo test --locked --doc --workspace --exclude farhelm-desktop -- --show-output --test-threads=4`
  — preserves doctest coverage separately because nextest does not execute it.
- `python3 scripts/record-test-run.py --runner nextest --kind development --selection 'terminal host' --concurrency '4 nextest slots; retries 0' -- cargo nextest run -p terminal-host`
  — the terminal host crate (`crates/terminal-host/`, contract in `crates/terminal-host/SPEC.md`): real-pty tests of the
  built `terminal-host` binary (lifecycle, input, resizes, busy and takeover, shutdown, SIGTERM and SIGKILL, the exit
  while a descendant holds the pty, stuck input on the client's own connection, malformed peers, snapshots and trimming,
  the child's signals, environment and descriptors, the host's own signal mask, descriptors and command line, terminal
  settings byte-equal to a new pty's with only erase and IUTF8 changed), in-process tests of its event loop (among them
  the order of replies and the stream's first record that clients rely on), golden fixtures of every version-1 frame
  (`tests/golden/v1/`), and property tests of the codec and of the journal against a model. Seconds. Part of the
  workspace nextest run; the focused macOS CI job runs it too, in a step of its own after the uninstall acceptance.
  Nextest runs each test in a process of its own, which these fixtures need: under libtest (`cargo test`, and the
  coverage and mutation runs below) run them with one test thread (`RUST_TEST_THREADS=1` or `-- --test-threads=1`).
  Plain parallel `cargo test` is not supported for this crate: a child one test forks holds every descriptor of the test
  process until it execs, and on macOS, which cannot open a pty or socket close-on-exec in one call, it can keep another
  test's for good; that test then waits for an end of output or a close that never comes
  (`crates/terminal-host/TESTING.md`).
- `python3 scripts/record-test-run.py --runner nextest --kind development --selection 'agent host' --concurrency 'nextest default slots; retries 0' -- cargo nextest run -p agent-host`
  — the agent host crate (`crates/agent-host/`, contract in `crates/agent-host/CONTRACT.md`), the terminal host's
  sibling for a program on plain pipes: tests of the built `agent-host` binary (output on both pipes under one offset,
  input acknowledged per `Input`, accepted input written after its connection ends, input to a closed stdin discarded,
  busy and takeover, shutdown and SIGTERM closing the child's pipes and hanging up its process group, SIGKILL, the exit
  reported while a descendant holds the pipes, stuck input not holding control messages back, malformed peers and a
  terminal host's frames refused, checkpoints, rebuilds and trimming, the child's pipes, session, signals, environment
  and descriptors, the host's command line, a program that is not an absolute path refused, descriptors and start
  failures, the terminal host's own client stopping it), in-process tests of its event loop and start, golden fixtures
  of every version-1 frame (`tests/golden/v1/`) with the shared connection frames compared byte for byte against the
  terminal host's codec and every other kind checked inside the agent host's reserved ranges and refused by every
  terminal host version's codec, property tests of the codec and of the journal against a model, and a check that the
  resource table and the `Error` bound in `CONTRACT.md` match the code's constants (`tests/spec_bounds.rs`). Seconds
  (the journal model's property test is the longest, about 20 s in a debug build). Part of the workspace nextest run;
  the focused macOS CI job runs it too, in its terminal host step. As for the terminal host, run it under nextest, or
  under libtest with one test thread. Its entry in the CLI, `farhelm internal agent-host` (no version lock held, a start
  while the version is held exclusively, the joined `--socket=<path>` refused, and the test-state sweep ending a real
  agent host), is `cargo nextest run -p farhelm --test agent_host_entry`, through the recorder the same way; part of the
  workspace nextest run, and run by the focused macOS CI job beside the crate's suite.
- `python3 scripts/record-test-run.py --runner nextest --kind development --selection 'terminal host spawning, client, discovery and cleanup' --concurrency '4 nextest slots; retries 0' -- cargo nextest run -p farhelm-supervisor -p farhelm-teststate -p farhelm --lib --test terminal_host_spawn --test terminal_host_client --test terminal_host_stop --test terminal_host_registry -E 'test(/^hosts::/) | binary(terminal_host_spawn) | binary(terminal_host_client) | binary(terminal_host_stop) | binary(terminal_host_registry)'`
  — the supervisor's side of terminal hosts and the harnesses' cleanup of them. The supervisor's `hosts::` unit tests
  cover the private socket directory, the socket path bound against macOS's 104-byte limit, the client tag's golden
  fixtures (`crates/farhelm-supervisor/tests/fixtures/host-tag/`, which must never change for a shipped version) and
  unreadable tags, and the spawn's start protocol against stand-in first stages (readiness from the exit status alone, a
  relative state directory, and a start that does not finish ending whatever answers at its socket or naming it), the
  client's connection outcomes against stand-in listeners (a missing socket gone without retries, refusals gone only
  after the refusal window, which any other answer restarts, busy retried and never gone, foreign versions, malformed
  and silent answers unavailable), its input window, reply matching, one `Read` per connection, the write deadline of a
  dropped half-written frame, events before an ending frame, the event queue's bound and what `shutdown` reports, and
  the verified termination against stand-in processes (a stopped match ended by SIGTERM with SIGCONT, one that does not
  act on SIGTERM killed, another socket or start identity never signalled, an exited process already gone, the serving
  process found by its command line, and under another spelling of its directory found by its socket's name but never
  signalled; process-table walks one at a time, a walk that ran out of time failing later searches at once until it
  returns and a search waiting for a healthy walk), the stop of a state directory's hosts against stand-ins (a missing
  directory with nothing to stop, only sockets directly inside counted, a symlinked or unreadable socket directory
  failing, a listener that is not a host never signalled, a `Goodbye` or a closed connection without an end unconfirmed,
  the stop path offering protocol version 1 and sending no `Shutdown` after a `Welcome` for another version, a signal
  candidate already gone confirming nothing while the socket is still served, a stalled search and slow hosts cut off by
  the time budget, a failed host task reported as failed, a report nobody reads given up on, sockets in `agents` stopped
  and reported as agent hosts, and a refused `agents` failing the run while `hosts` is still stopped; the `agents`
  directory held to the same private shape and its socket path at most as long as the supervisor's), and discovery
  against stand-in hosts (a directory mixing hosts serving the golden tags, a newer release's and a foreign tag, another
  protocol version, silence, a missing `Info`, busy, a stale socket and entries that are not sockets, sorted into their
  classes and looked up by session, generation and tab order; a missing socket directory, a refused one, two hosts
  claiming one agent launch, tabs in creation-stamp order against tab-id and name order with a duplicated tab id
  flagged, the caller's own sockets left uncontacted, a taken host's connection, and a gone socket removed only while it
  is still gone: never when a listener bound at its path has the inode number the scan recorded, set on purpose so that
  every filesystem checks it, nor when a live process names it on its command line); `farhelm-teststate`'s `hosts::`
  tests cover its blocking shutdown client against stand-in listeners (refusals believed only over its stale window, an
  incomplete scan kept) and its walk finding sockets in both `hosts` and `agents` directories.
  `crates/farhelm/tests/terminal_host_spawn.rs` starts real hosts from the built `farhelm` (never inside a test process,
  since a host forks): readiness and no zombie, a failed start leaving nothing, no `FARHELM_*` marker or credential on
  the host while its child has them, and the test-state cleanup for a normal run, a dead run, nested `remote/` state,
  and a stopped host that keeps its run (a sweep, a `TestDir` drop and `close`) for a retry, plus, on Linux only, a
  stopped host with a full backlog. `crates/farhelm/tests/terminal_host_client.rs` drives the supervisor's client
  against real hosts the same way: take-over and the peer process, a stopped host timing out and then ended by the
  verified SIGTERM, a stopped host with a full backlog found by its process rather than judged gone, a killed host's
  socket judged gone, a read decoding the snapshot record, a gap and the exit, resizes and snapshot replies, input
  acknowledged in order, Shift+Enter's two bytes reaching a raw program in order, no resend after a takeover mid-input,
  and `Shutdown`. `crates/farhelm/tests/terminal_host_stop.rs` runs `farhelm internal stop-terminal-hosts` against real
  hosts, each success checked against the host processes when the command returns: live hosts shut down with their
  programs hung up, a killed host's socket file removed, a stopped host ended by the verified SIGTERM, a state directory
  given through a symlink stopping its live host and leaving a stopped one unconfirmed and unsignalled, a `hosts`
  symlink whose target's host is left running, a missing directory succeeding at once, a socket that cannot be confirmed
  failing the run while a host beside it still stops, a `Goodbye` without an end failing it, a relative or empty state
  directory refused as a usage error, a full, unread stderr not holding the exit back, and real agent hosts
  (`farhelm internal agent-host`) stopped beside a terminal host and in an `agents` directory alone.
  `crates/farhelm/tests/terminal_host_registry.rs` scans real hosts: the spawn's own found by their tags, a host with a
  foreign tag kept as unavailable, a killed host's socket judged gone and removed, every other host still running after
  the scan, and an agent host in `agents` never seen by the scan. Under a minute, part of the workspace nextest run; the
  focused macOS CI job runs it too, in the terminal host step. Portable to macOS except where it reads `/proc`. Outside
  that selection, Linux only and part of the workspace nextest run:
  `cargo nextest run -p farhelm --test e2e -E 'test(terminal_host_cleanup::)'` shows that dropping the e2e suite's
  in-process harness and its real supervisor process ends a host started in their state directories.
- `python3 scripts/record-test-run.py --runner nextest --kind development --selection 'host terminal runtime' --concurrency '4 nextest slots; retries 0' -- cargo nextest run -p farhelm-supervisor -p farhelm --lib --test terminal_host_runtime -E 'test(/^hosts::terminal::/) | binary(terminal_host_runtime)'`
  — the supervisor's runtime for a terminal in a terminal host (`crates/farhelm-supervisor/src/hosts/terminal.rs`). The
  `hosts::terminal::` unit tests (also part of the `hosts::` selection above) drive it against stand-in hosts in the
  test process: the replay policy (a recovered adoption answering the queries no supervisor saw and only those,
  splitting a read across output an earlier supervisor was sent, output written while none was attached, and live
  output), a fresh adoption answering everything, and a "fresh" one whose host already sent output treating that output
  as seen; a replay ending inside an open synchronized update answering nothing of it when an earlier supervisor saw it,
  and once when none did, drawn without waiting for its deadline; effects following the bytes (a resize at
  `delivered_end` drawing a seen update answers nothing, an update straddling `delivered_end` answers its seen part
  never); the goal's three replay cases with a notice subscription (a query, a clipboard write and a bell in the
  snapshot, sent to an earlier supervisor, and written while none was attached: only the unseen query answered, only
  live notices reported); notices fanned out to every subscription, one that falls behind losing the oldest; checkpoints
  taken once due at a read's clean end, at its split candidate, after a synchronized update's deadline draws it when
  output already made one due, and at once after a long sequence ends, never by time alone on a manual clock, a rejected
  one retried only after as much output again, and an orderly checkpoint taken where the terminal is clean, reported
  current with nothing new, kept as not clean mid-sequence, refused while replaying, reporting a rejection, and timed
  out, with the deadline kept on a current-thread runtime while the encode is held (an orderly one, and an automatic one
  started from a read), the status and views answering meanwhile and a read of the whole emulator waiting for it to come
  back (a non-waiting read reading nothing, then again once the status changes); checkpoints due by four times the
  latest snapshot's size within their floor and ceiling, and taken where a replay ends, never at a read's split
  candidate before the threshold; an encoder panic handing the emulator back and reported to an orderly stop as a failed
  encode, a lost encode task ending the runtime as `EmulatorLost` and releasing a waiting read with an error, and a
  shutdown during an encode answering the waiting read first; notices queued for no one when nobody subscribes, and
  every subscription ending with the runtime; a gap keeping the emulator, marking the history trimmed (readable with the
  emulator) and asking for a redraw with a resize one row smaller and one back, and a recovery across a gap asking for
  it only once caught up; a snapshot record restored once (before adoption returns, so a seeded host is caught up only
  with its seed) and not again on a resumed stream, and one that does not restore making the host unavailable; a
  synchronized update drawn at its deadline on a manual clock; the child's exit ending its root for good and reaching
  the notifier, and an exit known from `Info` (at adoption or on a reconnect) withdrawing the root at once but announced
  only with its record; the adapters to the supervisor's terminal-neutral process types for every liveness, with a child
  pinned to a reused pid no root; input fates (written, discarded, unknown when the connection ends and not resent on
  the next one); callers held while the window is full, a cancelled waiting send sending nothing; nothing written after
  input lost with a connection, a send still waiting for room in the queue included, nor any later part sent through one
  input sequence; a paste going out as consecutive `Input`s with one receipt for all, and one cut short by a lost
  connection closed first on the new connection; a closing marker owed for a paste after an earlier one in the window
  was acknowledged, and owed again after a second loss before its acknowledgement; a paste waiting for the terminal's
  paste budget while an earlier one is unsent, and refused as ended once the runtime is aborted; a lost connection
  freeing no room in the input queue while busy callers wait; input cut off while written unknown and not resent, the
  epoch moving once for the loss (Linux); a reconnect answered by another process than the adopted host unavailable as
  replaced, naming the adopted one; answers to a query flood bounded by the window and the held-answer cap; a dropped
  connection resumed from the processed position, a resize lost with one sent again and one already in force not, a
  resize to the size in force never sent, and resizes taking effect at the host's record; the reconnect limit; a
  shutdown whose process stays reported unconfirmed, and one on a connection that ended unnoticed sent again on a new
  connection (Linux). The stand-in answers the adoption's first `Info` after `Read` ahead of the stream's first records,
  as a real host may. `crates/farhelm/tests/terminal_host_runtime.rs` runs it against real hosts started from the built
  `farhelm` (never inside a test process, since a host forks): output, title and the pinned child; a DA1 query answered
  end to end; input reaching the child and its exit recorded; an update left open drawn once a manual clock passes its
  deadline; a host seeded with a snapshot, and one seeded with several hundred KiB of history and a silent child caught
  up with the seed on screen when adoption returns (a seed that is not a snapshot failing the adoption); a recovered
  runtime rebuilding the screen; the replay policy across a crash (a raw-mode child reading each answer in turn: a query
  in the snapshot and one sent to the crashed supervisor not answered again, one asked while none was attached answered,
  its premise shown by an `Info`-only connection, and only the clipboard write after the recovery reported, never a
  bell); output overflowing the smallest journal while no supervisor is attached, with a shell that sets a mode in the
  lost output, marked trimmed and redrawn on `SIGWINCH` with the mode back; a sequence left open then silence refused an
  orderly checkpoint and ending in a gap; a sequence longer than the cap written while away ending in a gap; the FIFO
  helpers giving up within their bound when nobody is at the other end; a resize; and a shutdown confirmed by the host's
  process. Seconds, part of the workspace nextest run; the focused macOS CI job runs it too, in the terminal host step.
- `python3 scripts/record-test-run.py --runner nextest --kind development --selection 'host terminal switch points' --concurrency '4 nextest slots; retries 0' -- cargo nextest run -p farhelm-supervisor -p farhelm --lib --test e2e -E 'test(/core::tests::host_terminals::/) | test(/^service::session_hosts::/) | test(sweep_launch_dir_keeps_every_host_record) | test(/^host_terminals::/)'`
  — the supervisor's terminal switch points with a terminal host behind a session's agent (`Terminal` in
  `crates/farhelm-supervisor/src/service/terminals.rs`). The unit tests (`service::core::tests::host_terminals`) use a
  stand-in host in the test process (`hosts::terminal::test_host`) whose child is a `sleep` the stand-in owns: status
  and the recorded exit code, the never-started excerpt from the emulator, Stop before the host's exit record (a plain
  exit, then the launch failure once the record arrives) and Stop classifying from a record that arrives while it waits,
  the wait for that record pending until it arrives, the launch shim's own report recorded without waiting, an
  unreadable host left alone (no transition even beside a current sentinel, unknown status, a root that its earlier
  probe authorized refused, refused verbs and prompt), the ticker recording a host exit on the liveness notifier's wake
  with the tick far away, the hook anchor (and the publication gap's retry), the orderly stop's hold wait, prompt
  delivery gated on the emulator's paste mode, at one part and at the prompt cap's two, and grid attaches over the
  supervisor's own connection handling (a grid attach catching up and typing into the host, a takeover displacing a grid
  attachment, a paused grid viewer detached as stalled, an attach to a startup placeholder refused with an incumbent
  kept). Delete's handling of hosts (`service::session_hosts`) against stand-ins, some in the state directory's socket
  directory named by a launch record the test writes: an unconditional Delete of an unreadable agent host killing its
  child from the identity pinned at adoption and keeping the session when its adopted process cannot be confirmed ended
  (the stand-in's process is the test runner, which the verified signal never signals); a recorded host that answers
  only with a foreign protocol refused by the agent guard and signalled, never reconnected to, by an unconditional
  Delete (the stand-in counts two connections, one per settling); a record naming another session's host refusing and
  touching nothing; the record of the host the agent's runtime holds left to the runtime (the stand-in counts only the
  adoption's connection); a gone record's leftover socket file removed with the session deleted; and the overall
  deadline for settling and ending hosts (a gate holding each end before it starts, not a stuck process read, and a
  one-second budget) returning a retryable refusal and releasing the directory admission and the lifecycle claim. Pure
  unit tests cover the bounded join and the startup sweep keeping every launch host record. The e2e tests
  (`crates/farhelm/tests/e2e/host_terminals.rs`) give a created session's agent a real host the test started from the
  built `farhelm`, in place of the host its create started (`Supervisor::install_host_agent_for_test`), and check the
  exit stored with its code, Stop and Delete killing an unmarked process tree from the host's child (Stop leaving the
  host's process running with its final screen), Restart stopping that tree before its new host starts, the delete
  guard, and a grid attach showing the host child's output; and Delete ending hosts, every test's grandchild ignoring
  SIGHUP (it publishes its pid only after its trap; disposition and ancestry checked first) so that only a sweep rooted
  at the host's child reaches it: a host agent guarded and then ended (gone at Delete's return) beside a record naming
  the host its runtime holds, a recorded host of another generation ended by an ended-agent Delete while another
  session's recorded host is never touched, a terminal-less session's recorded agent host, a SIGSTOPped host agent ended
  by the verified signal, a SIGSTOPped recorded host refused by the guard and then signalled, and a host renamed over
  the agent's socket neither shut down nor signalled while Delete ends the host the runtime adopted and deletes the
  session. In `host_creates.rs` (the selection below): the unbound recorded start an interrupted create leaves fenced by
  an unconditional Delete, and Delete of a session whose runtime is held in a snapshot encode ending the adopted host by
  its process after another host was renamed over its socket, which is left running. Linux only (the e2e suite), a few
  minutes (several tests wait out a stopped host's connect deadline); part of the workspace nextest run. Run it when a
  switch point, the host runtime's adapters, the status evidence, the grid attach path or Delete's handling of hosts
  change.
- `python3 scripts/record-test-run.py --runner nextest --kind development --selection 'creating agents in terminal hosts' --concurrency '4 nextest slots; retries 0' -- cargo nextest run -p farhelm-supervisor -p farhelm --lib --test e2e -E 'test(/core::host_launch::/) | test(/a_retry_finds_the_sessions_own_published_host/) | test(/^hosts::spawn::/) | test(/^host_creates::/)'`
  — a create starting its agent in a terminal host, where every create starts it
  (`crates/farhelm-supervisor/src/service/core/host_launch.rs`). The unit tests pin the host child's environment as a
  function of its inputs (the supervisor's environment passed through, `TERM_PROGRAM=farhelm` with the version the
  emulator's XTVERSION answer names, no `TMUX`, `TMUX_PANE` or `LISTEN_*`, where the launch environment applies, the
  default `PATH`), the launch record's encoding and its refusals, a first stage started apart from its spec (pinned,
  given nothing until finished, killed having read nothing when dropped, a taken name refused), a retry that finds the
  session's own published host with no other evidence. The e2e tests (`crates/farhelm/tests/e2e/host_creates.rs`) run
  in-process supervisors starting hosts from the built `farhelm`: the row recorded as a host row with the socket's name,
  no tmux session, Stop ending the agent and sparing the host; the host's command line and empty environment holding no
  credential or marker while its child has the markers; the agent in its launch scope with the host outside it (with a
  user manager, else `SKIPPED`); the login shell's environment (Farhelm's terminal variables, the supervisor's `PATH`,
  the launch environment's `HOME`, no `TMUX` or `TMUX_PANE`) and a startup file's tmux autostart guarded by `TMUX`
  running; a wrapper prefix running in the host; a create interrupted after its host started retried without a second
  agent; a first stage that outlived an interrupted create (holding its spec, before binding) waited for by the retry,
  which then finds its host, or ended by the verified signal when it does not finish, with one host and one agent either
  way, and fenced the same way by an unconditional Delete of that session after a restart, which then leaves no host and
  no agent; a process the interrupted first stage forked that still names the socket (a stand-in second stage) leaving
  the retry unresolved while it stays, and letting the same retry relaunch when it ends during the retry's wait; a
  launch error's cleanup after a restart keeping the host record of a host that still runs; a cleanup whose runtime is
  held by a snapshot encode (an encode gate) falling back to ending the host by its socket after the runtime's 15 s
  bound, while the encode is still held (the gate shows no encode passed or expired); a create that lost to Delete
  ending its host; a start whose first stage dies after readiness leaving nothing, and one the spawn reports may have
  left a host, which the create ends and removes the socket of; stand-in hosts that cannot be used, ended by the
  verified signal and rolled back, or kept as a launching record when the signal must not touch them. Needs Python 3 at
  `/usr/bin/python3` (the stand-in hosts). Linux only, two or three minutes (several tests wait out client deadlines);
  part of the workspace nextest run. Environment supervisors use the same ordinary host launch path, exercised by the
  real Podman suite above. Run this selection when the create path, the launch spec's composition, the host spawn or the
  launch identity's rollback or evidence changes.
- `python3 scripts/record-test-run.py --runner nextest --kind development --selection 'restarting host agents' --concurrency '4 nextest slots; retries 0' -- cargo nextest run -p farhelm-supervisor -p farhelm --lib --test e2e -E 'test(/host_handover::tests::/) | test(a_terminal_less_host_row_restarts_in_a_new_host) | test(/a_restart_seed_|_seed_of_an?_|a_seed_whose_runtime|a_stop_during_a_restarts_seed|a_restart_without_consent_touches_no_program|a_restart_asks_again_for_consent/) | test(a_failed_host_restart_after_a_stop_began_restores_a_placeholder) | test(restart_of_a_host_agent_stops_its_tree_before_a_new_host_starts) | test(a_restart_with_keeps_the_published_terminal_when_the_reply_fails) | test(a_restart_with_whose_undo_fails_keeps_the_edit_for_retry) | test(/^host_relaunches::/) | test(a_direct_restart_that_loses_its_row_at_confirmation) | test(a_reload_adopts_the_new_host_of_an_interrupted_direct_restart)'`
  — Restart from recording the new launch through the reply (`crates/farhelm-supervisor/src/service/core/relaunch.rs`),
  including chat recovery with two hosts and deletion at confirmation, the terminal path (`host_restart.rs`) and the
  startup rules for the hosts a restart left (`host_handover`, "Superseded agent hosts" and a restart that never started
  its replacement). The unit tests pin the superseded rule as a function of a host's tag and its session's row
  (superseded only by a confirmed later launch in another host: never while the row is launching, when its
  `terminal_address` names the host itself, for the current generation, an agent host's row, another session, a tab, or
  no row), which hosts count as the row's own at its `terminal_address`, and the claim-window fallback choosing only
  from a launch directory listed in full; a Restart of a terminal-less host row going to a new host (with no host
  program, failing definitively with the row as it was); the runtime's Restart seed against a stand-in host (encoded on
  the blocking pool with the emulator handed back and the runtime driving on; on a runtime with one blocking thread held
  busy, a seed whose runtime is stopped while its encode is queued answering at once with the encode ending, and a
  cancelled seed of a runtime that had ended leaving the emulator readable; a seed's caller cancelled at the encode gate
  leaving the emulator to come back); an orderly stop during a Restart's seed (held at the gate) refusing the Restart
  promptly with no generation claimed; a Restart without consent of a working host agent touching neither its program
  nor that of an earlier start's host, also when the agent turned working while the Restart settled that start; and a
  host restart failing definitively after an orderly stop gathered the host terminals (held at its window) putting back
  a placeholder, the old runtime ended and its held checkpoint encode cancelled. Restart with keeps an edited launch
  when the database refuses an undo or the reply fails after publication. The e2e tests run in-process supervisors with
  real hosts started from the built `farhelm`: a Restart starting a new host at the old size that keeps the old history
  (and none of the old screen) with default modes, ending the old host and removing its launch record; Restart stopping
  a running host agent's tree, with a grandchild that ignores SIGHUP, before the new host's start begins, as that start
  records (in `host_terminals.rs`); a second Restart fencing the first stage an interrupted one left holding its spec,
  so that releasing it afterwards starts no second agent; a host agent's tab, its host, shell and launch record
  surviving a Restart; an orderly stop during a Restart's window (held at its gate) closing the session's host tab
  runtime, with the Restart, succeeding or failing, bringing none back connected; a wedged host a confirmed restart
  replaced not holding a later Restart up; a replacement whose first stage refuses unwound definitively, the old host
  kept as the session's terminal for that supervisor and adopted by the next one through the row's `terminal_address`,
  and a later Restart moving on from it; an unusable replacement host ended by the verified signal and the restart
  unwound; one that cannot be confirmed ended keeping the launching record with no terminal and the old runtime stopped,
  and Delete then ending both; a failed confirmation write publishing the new host and still ending the old one; a grid
  viewer detached as "session restarted" and reattaching to the new host's screen and history; the seed able to hold
  what the old program printed as it was stopped; a crash (the fault seam) right after the generation claim, and one
  after a failed replacement was cleaned up, each leaving the old host the session's terminal at the next start, with
  its history kept by the next Restart; with the newest earlier host unreadable at that start, no older host taken, and
  the newest taken at the start after; with the newest earlier host dead, the next older one taken with its history; a
  restart interrupted after its new host started, and one after its confirmation, each converging at the next start (the
  new host adopted and confirmed, the old host ended and its record removed); an earlier host stopped with SIGSTOP left
  alone by the next start and ended by the one after; a restart whose row is deleted through the store mid-launch ending
  both hosts; and Delete after an interrupted restart ending both generations' hosts. Needs Python 3 at
  `/usr/bin/python3` (the unusable host's stand-in). Linux only (the e2e suite), about three minutes; part of the
  workspace nextest run. Run it when Restart's host path, the host spawn, the runtime's seed, reload's host attribution
  or the superseded rule changes.
- `python3 scripts/record-test-run.py --runner nextest --kind development --selection 'host terminals across supervisor restarts' --concurrency '4 nextest slots; retries 0' -- cargo nextest run -p farhelm-supervisor -p farhelm --lib --test e2e -E 'test(/a_prompt_waits_for_a_recovered_host_terminal_to_catch_up|spare_claims_read_a_host_rows_own_host|a_stop_request_survives_a_restart|an_unreadable_launch_record_leaves_its_session_unavailable|an_orderly_stop_ends_its_encodes_before_its_runtime_drops|a_readoption_that_loses_its_fence|readoption_|a_scan_restricted_to_some_names|delete_settles_the_record_of_a_startup_placeholders_socket/) | test(/^host_restarts::/)'`
  — a restarted supervisor keeping its host terminals (`crates/farhelm-supervisor/src/service/core/host_handover.rs`):
  the orderly stop's checkpoints, reload finding each host row's host again, and re-adoption of hosts that were
  unavailable. The unit tests (in `service::core::tests::host_terminals`, against stand-in hosts, some bound in the
  state directory's socket directory where a reload finds them) refuse a prompt while a recovered runtime is still
  replaying, even with paste mode on, and deliver it once caught up; protect a host session's spare-checkout claim while
  its runtime runs or cannot read its host, release it once its child exited, and, with no terminal on the entry,
  release it only while no socket file is at the path its row names; keep a durable stop request through a reload whose
  host reports its child reaped before the exit record is replayed, and record the exit with its code and the stop
  annotation once it is; keep an unavailable terminal, recording and removing nothing (a launch sentinel included), for
  a session whose launch record cannot be read beside a host whose tag cannot; and, on a runtime the test owns, end an
  orderly stop's checkpoints within its budget while every encode is held, with the held encode released by its cancel,
  the runtime dropping at once and the state directory's claim free; a re-adoption of a startup placeholder whose entry
  changed, or during which an orderly stop began, installing nothing and ending the runtime it made; and re-adoption's
  backoff (a placeholder first tried a second after it is seen, the next try scheduled later before each try, none
  repeated before it is due while the session is busy); and Delete of a session holding a placeholder settling the
  launch record of its socket (its recorded first stage fenced) rather than reaching the host as a runtime's.
  `hosts::registry`'s restricted scan contacts only the names asked for. The e2e tests
  (`crates/farhelm/tests/e2e/host_restarts.rs`) run in-process supervisors with real hosts started from the built
  `farhelm`, dropped and constructed again on one state directory: an orderly stop leaving each host a snapshot where
  its terminal is and ending its runtime, after which the next supervisor publishes the same host, restored from that
  snapshot, with the same screen and a `Running` row, keeps that very runtime through `serve`'s second reload, and
  drives it; a crash (no orderly stop) recovered from a snapshot plus output seen before the crash and output written
  while no supervisor was attached; an agent that exits with code 7 while no supervisor runs, recorded with its code
  once replayed; a host killed while none runs, its session recorded as exited with no terminal; a create interrupted
  before its confirmation found by its host's tag and confirmed, and one whose login shell failed before the launch step
  ending as a launch error once its exit is replayed; a stop whose checkpoint ran out of time (its encode held) leaving
  the previous snapshot, from which the next supervisor recovers with the tail; a create published after the stop began
  gathering, on a runtime the test owns, publishing a placeholder, its runtime stopped and its held encode cancelled,
  and the runtime dropping at once; and a host stopped with SIGSTOP left alone (unavailable, listed unknown, nothing
  recorded, Stop refused for the unavailable host, the host and its agent still running) and adopted by the same
  supervisor once continued. Linux only (the e2e suite), a minute or so; part of the workspace nextest run. Run it when
  reload, the orderly stop, re-adoption, discovery or the host runtime's adoption or encodes change. The `readoption_`
  tests also cover recovery after a runtime ran: timeout recovery on the ticker's liveness wake, every unstable
  episode's full reconnect window, retry counts kept across success with no healthy-key spin, final refusal reasons, the
  stop fence, and an exited runtime replayed without recording its exit twice; tabs recovering in place with their
  ordering and scope, startup placeholders learning their tags, retry counts kept through an agent Restart, failed
  closes left to the reap, gone tabs closed with their records removed and adopted process kept, and cell/stop fences.
  The encoder's cancel itself is in the terminal emulator selection below
  (`an_encode_stops_once_its_cancel_fires_and_is_unchanged_until_then`).
- `python3 scripts/record-test-run.py --runner nextest --kind development --selection 'terminal tabs in terminal hosts' --concurrency '4 nextest slots; retries 0' -- cargo nextest run -p farhelm-supervisor -p farhelm --lib --test e2e -E 'test(launch_file_names_round_trip_through_the_parser) | test(sweep_launch_dir_keeps_every_host_record) | test(/core::host_tabs::tests::/) | test(closing_a_tab_whose_runtime_reads_gone_confirms_its_process_first) | test(/^host_tabs::/)'`
  — terminal tabs, each of which runs in a terminal host of its own
  (`crates/farhelm-supervisor/src/service/core/host_tabs.rs`). The unit tests pin a tab host's launch record name
  (`<id>.tab-<tab id>.host`) round-tripping through the launch-directory name parser, which accepts the tab form only
  for a `.host` record; the startup sweep keeping tab records; the tab strip's creation order against stand-in hosts (an
  exited tab hidden and picked by the reap, unreadable tabs kept and never reaped, a tab whose close failed reaped
  again, once its retry time comes, which backs off from a second to a minute) and a new tab stamped past the session's
  newest; a close whose tab runtime reads its host gone while the adopted process runs (a stand-in) keeping the tab, its
  record and its retry mark. The e2e tests (`crates/farhelm/tests/e2e/host_tabs.rs`) run in-process supervisors with
  `/bin/sh` tab shells, starting hosts from the built `farhelm`: a tab beside a host agent opened at the agent's size,
  its record naming its socket, typed into, attached as a grid, a takeover displacing the previous client's agent and
  tab attachments together, and closed leaving no host, socket, record or tab process; a tab shell dead at open (the
  settle held until its pid is gone) refused with its last words, leaving no tab host process, socket or record; opens
  failed just before publishing, and (with the user manager, else `SKIPPED`) after the host started and before its
  adoption, leaving nothing at the refusal's return, the latter killing a SIGHUP-immune job of the tab's shell and its
  tab scope; a SIGHUP-immune job with no markers under a tab's shell killed by its close and by Delete; a tab start
  interrupted with its first stage holding the spec settled by the next supervisor's reload (which waits for it) and its
  host adopted, then ended by Delete; `serve`'s reload keeping held tab runtimes without contacting their hosts while it
  scans for another session's agent; a tab host stopped across a restart kept as a listed placeholder whose close and
  guarded Delete are refused and which an unconditional Delete ends, and a tab runtime made unreadable (its reconnect
  limit) treated the same way; an exited tab, and a tab whose host was killed, reaped with a ten-minute ticker interval;
  a close whose host end fails (a seam) finished by the reap, no sooner than its one-second backoff; and an orderly
  restart keeping a tab listed, at the same socket, with its screen, attachable as a grid and typed into. Needs the
  Linux only (the e2e suite), a minute or two; part of the workspace nextest run. Run it when tab opening, closing, the
  tab strip, the tab reap, the tab records, Delete's handling of tab runtimes or the reload's tab adoption change.
- `python3 scripts/record-test-run.py --runner nextest --kind development --selection 'reclaiming orphaned terminal hosts' --concurrency '4 nextest slots; retries 0' -- cargo nextest run -p farhelm-supervisor -p farhelm --lib --test e2e -E 'test(known_session_ids_are_every_rows_and_every_reservations) | test(/^host_reclaim::/)'`
  — the startup reclaim of orphaned terminal hosts (`crates/farhelm-supervisor/src/service/core/host_reclaim.rs`). The
  store's unit test pins which sessions the database knows (every row's and every reservation's, a reservation whose row
  was rolled back included, a session deleted with its reservations not). The e2e tests
  (`crates/farhelm/tests/e2e/host_reclaim.rs`) run in-process supervisors with real hosts started from the built
  `farhelm`, and check the state once `serve` accepts: a session missing from the database whose launch records remain
  keeping its agent and tab hosts running with their records, while its killed tab's record and socket file go and
  another session's adopted runtime is never taken over; a database removed, then a new session made in its replacement,
  then a restart, leaving the old hosts running while an unrecorded orphan nobody knows is ended at the same start;
  unrecorded hosts tagged for sessions nobody knows (agent and tab) and an unrecorded tab of a known session ended, the
  known session's agent program running on, and a killed host's socket file removed; with both sessions' launch records
  removed so that the database alone knows them, a host whose session has only a pending reservation and an unrecorded
  agent host of a session known only by its row (at a generation it never had) left running, as is a SIGSTOPped host of
  an unknown session, while a readable orphan beside them is ended; hosts whose snapshot does not restore and a host
  with a foreign raw tag left running beside an ordinary orphan that is ended; a `hosts` symlink keeping a record and
  the stale socket file it names in another directory; a reclaim whose discovery is held past a one-second budget (a
  fault seam and `SupervisorTimeouts::orphan_reclaim`) ending nothing, and the next start ending the orphan; a missing
  and then an empty database reclaiming nothing; a launch directory whose listing fails at its open, and one that fails
  partway after counting a record (a fault seam), reclaiming nothing, a session known only by its records keeping every
  host, socket and record, until a whole listing ends the unrecorded orphan beside them; a startup placeholder's socket
  never connected to by `serve` (a stand-in counting the connections it accepts); an interrupted start of a session
  missing from the database settled (its first stage released by the settle's wait hook) and the host it brings up left
  with its record, and one whose first stage never finishes fenced and its record cleared; and, with a ten-minute ticker
  interval, an existing session's tab whose shell was killed while no supervisor ran reaped, and a tab whose host was
  killed meanwhile leaving neither record nor socket file. The e2e harness's wait for a served supervisor's socket
  allows the reclaim's whole budget on top of its own 20 seconds. Linux only (the e2e suite), about a minute with four
  slots (stale sockets, a stopped host and a fenced first stage wait out their deadlines); part of the workspace nextest
  run. Run it when the reclaim, discovery, the launch records' settling, a host runtime's adoption, `serve`'s startup
  order or the store's reservations change.
- `python3 scripts/record-test-run.py --runner nextest --kind development --selection 'host terminals under a real supervisor process' --concurrency '4 nextest slots; retries 0' -- cargo nextest run -p farhelm-supervisor -p farhelm --lib --test e2e -E 'test(/^host_processes::/) | test(the_schema_33_marker_changes_no_table_and_keeps_every_row) | test(/^store::tests::schema_34_/)'`
  — terminal hosts the way a real supervisor process creates them: `farhelm supervisor run`. The unit tests check that
  schema 33, the marker that makes every build at 32 refuse a database a supervisor that may create host terminals
  opened, changes no table or row and is not taken by a process without the state directory's claim, and that schema 34,
  which drops the stored tmux session names and renames `pane` to `terminal_address`, keeps every session field for
  field (a tmux pane, an unconfirmed launch, a host socket), both kinds of reservation and the notification trigger,
  matches a fresh database, and refuses, leaving the database at 33, one whose stored tmux name of a session or pending
  reservation is not `fh-` and its session id (a settled reservation's does not stop it). The e2e tests
  (`crates/farhelm/tests/e2e/host_processes.rs`) start the built `farhelm` as processes and look only through what a
  viewer sees (a grid attachment's screen and the input it sends), the host's process by its command line, and the
  session's row: a supervisor run without scopes creates a session as a host row whose agent and a newly opened tab both
  attach as grid streams; its host agent comes through an orderly restart (SIGTERM, a clean exit) and a SIGKILL of the
  supervisor process with the same host process, its screen (the ready line and a line echoed before) and its input; a
  state directory whose `supervisor.sock` path is 103 bytes, macOS's longest, holds its host sockets (each path shorter
  than the supervisor's) and the terminal works; with a real helm on the same state directory, a session created through
  the helm's API reaches a hand-rolled client WebSocket as grid messages showing the agent's screen, and `text` and
  `key` messages sent up the socket reach the program; and a bare supervisor whose environment names a recording tmux in
  `FARHELM_TMUX` (as a unit an earlier release rendered may still do) running no tmux at all through a host session's
  create, attach, tab, listing, rename, several ticker intervals, Delete and SIGTERM, with no tmux socket left. Linux
  only (the e2e suite), a minute or two; part of the workspace nextest run. Run it when the startup, the schema, the
  orderly stop, reload, the host socket's path, the helm's grid relay, or when and whether the supervisor uses tmux
  changes.
- `python3 scripts/record-test-run.py --runner nextest --kind development --selection 'host processes and child environment' --concurrency 'default nextest slots; retries 0' -- cargo nextest run -p farhelm-supervisor --lib -E 'test(/^hosts::process::/) | test(the_child_gets_the_supervisors_environment_in_farhelms_terminal)'`
  — a terminal host as a process (`crates/farhelm-supervisor/src/hosts/process.rs`): which process serves a socket that
  does not answer, and the verified signal that ends a host without its consent only while the pid still names that
  host; and the environment a host's child gets (the supervisor's own variables, Farhelm's terminal variables, no outer
  `TMUX`, `TMUX_PANE` or `LISTEN_*`). Seconds; part of the workspace nextest run. Run it when how a host is found or
  signalled, or what its child inherits, changes.
- `python3 scripts/record-test-run.py --runner nextest --kind development --selection 'grid streams' --concurrency '4 nextest slots; retries 0' -- cargo nextest run -p farhelm-supervisor --lib -E 'test(/^grid_output::/) | test(/^service::grid_stream::/)'`
  — how a host terminal reaches a grid viewer: the encoding (`crates/farhelm-supervisor/src/grid_output.rs`: cells to
  runs with styles, redefined palette colors, wide and combining characters and links, a row with more links than a
  message holds, hostile text packing into messages a client accepts, the screen diff, its shift and a shift-only
  update, a resizing frame, the cursor's default blink, history appended across reads, reads bounded by lines and by
  bytes (links counted, checked against the encoded size), eviction, erasure, relayout and palette-rewrite resets,
  history's width and the alternate screen, message packing, clipboard parts) and the per-attachment sender and input
  side (`crates/farhelm-supervisor/src/service/grid_stream.rs`) against a stand-in host in the test process: the attach
  sequence while output runs; a paused flood withheld while paused (seen through the stream's park count, so a sender
  that ignored the pause fails) and losing no history line; a writer queue shown full across several history batches;
  eviction at the cap; a resize, an erasure and a restore resetting history, and a resize drag resetting it once it
  settles; output and an exit published between a read and its bookkeeping not lost (held at a read seam), and output or
  an exit during a long catch-up not lost; a resize drag during a long catch-up ending it and resetting history once,
  after `ReplayComplete`; the stall bound, and an input failure ending a paused stream at once; clipboard writes, the
  latest kept, with neither bells nor primary-selection writes able to push one out; the exit in `state`; an unreadable
  host ending the stream; keys, text and bracketed pastes; a paste written only once its last part arrives, and nothing
  of one whose last part never does, of one past the backlog, or of one half collected at a takeover; empty paste parts
  adding nothing; query answers and another caller's input never landing inside a paste; a paste cut short by a lost
  connection closed first on the new connection, ahead of the kept answers, and the attachment's input failing; ended
  attachments leaving no pump; refused input; and input taken while the emulator is held. Every stream is applied to a
  test client that runs the format's stream check (`grid_output::test_client`). Seconds, in-process. Part of the
  workspace nextest run. Its ignored tests (one per kind of output: typical, 256-color, true color) measure the attach
  cost and a resize drag's cost at the full scrollback (bytes, history resets, and arrival times over a simulated 10
  Mbit/s link): run them by hand in release with `--run-ignored only --no-capture --test-threads 1` and
  `-E 'test(/measure_the_(attach|resize)_cost_at_the_scrollback_cap/)'`, the attach ones optionally with
  `FARHELM_GRID_MEASURE_OUT` naming a directory for their messages, each written as a 4-byte little-endian length and
  the message (passed with `--keep-farhelm-env`); they assert nothing.
- Terminal host and agent host coverage, when the crate changes:
  `cargo +nightly llvm-cov -p terminal-host --branch --summary-only -- --test-threads=1` (or `-p agent-host`), with
  cargo-llvm-cov 0.9.1 installed in your scratch directory
  (`cargo install --locked --root <scratch>/tools cargo-llvm-cov --version 0.9.1`, then that `bin` on `PATH`) and
  `rustup component add llvm-tools-preview --toolchain nightly`. The bar is 95% of lines for each; branches are reported
  only, and no fault-injection layer is added to force system-call failures (the maintainer's call, 2026-10-31 for the
  terminal host, 2026-12-18 for the agent host). Code between a fork and its exec is excluded with `coverage(off)`.
  `crates/terminal-host/TESTING.md` and `crates/agent-host/TESTING.md` have the current numbers and what is uncovered.
- Terminal host and agent host mutation testing, when the crate changes:
  `RUST_TEST_THREADS=1 cargo mutants -p terminal-host --timeout 120 --jobs 2` (or `-p agent-host`) with cargo-mutants
  27.1.0 installed the same way (about two hours per 300 mutants with two jobs, since most of the event loop's mutants
  hang a test until the timeout, and each crate has about 650 to 700; restrict a rerun to the functions a change touched
  with `--file` and `--re`), Linux only, run inside its own CPU-capped `systemd-run --user --scope` as the crate's
  `TESTING.md` shows: loop-breaking mutants spin every test thread, and the hosts their tests start outlive the killed
  tests. For the agent host the scope also gets `-p TasksMax=512 -p MemoryMax=8G -p OOMPolicy=continue` (one mutant can
  push a test past the memory cap, and the default policy then stops the whole run), and the two `delete -` mutants on
  its `libc::kill` lines are excluded; check with `cargo mutants -p agent-host --list` first that the exclusion in
  `crates/agent-host/TESTING.md`, "Running it", still matches exactly those two. Every surviving mutant is killed by a
  test or listed with its reason in the crate's `TESTING.md`.
- `python3 scripts/record-test-run.py --runner nextest --kind development --selection 'terminal emulator' --concurrency '4 nextest slots; retries 0' -- cargo nextest run -p farhelm-terminal-emulator`
  — the supervisor's terminal emulator (`crates/farhelm-terminal-emulator/`), run in-process with no pty or network:
  Farhelm's query-answer table, side effects by feed mode (live, replay of seen and of unseen output), the
  synchronized-output deadline on a hand-stepped clock (and its flush before a resize), the snapshot split candidate on
  agent-shaped reads, a property test that whole, byte-at-a-time, chunked and candidate-split feeding end in the same
  state once any open update is flushed, the handler's forwarding as a property test against a bare
  `alacritty_terminal`, Farhelm's screen-text format and titles (tabs, modes 47 and 1047), the mode accessors (resetting
  any mouse tracking mode ends reporting), one-column terminals with wide characters and resizes (each bounded to 10
  seconds, so that a regression of the vendored reflow fix fails after about 1 GB of allocation instead of running until
  memory runs out), a screen full of tabs captured in linear time, and hostile output through the vendored caps
  (combining floods, 8 MB OSC 52 and titles, long hyperlinks, floods of hyperlinks and combining marks against the
  per-terminal extra storage, a synchronized update past vte's 2 MiB buffer). The terminal snapshot format: the round
  trip (a recording fed in reads, snapshots where the emulator is clean after a read's split candidate or end, restore,
  then compare field by field with the uninterrupted emulator after the rest of the output in the same reads, after
  probes, and after the rest in other reads and a final flush) as a property test over generated output, over a
  one-column terminal and over two short synthetic recordings, and over 20,000 short scripts of awkward output and
  resizes (from 8x4 and two columns, each continued after the restore); the review reproducers (a one-column encoder
  panic, four round-trip losses); the version 1 golden fixtures (`tests/fixtures/snapshots/v1/`: each blob restores to
  its recorded state, each script still encodes to its blob and reaches its feature); hand-built version 1 blobs and
  refusals of malformed, truncated, oversized (before allocating) and unknown-version blobs, of streams holding
  sequences version 1 never writes or taking too much work to replay (before feeding), and of fixups past its limits;
  history past the restore's cell bound dropped and marked trimmed; mutated and crafted blobs never panicking; extras
  shared by content through a restore, within the extra storage limit; the size ladder (titles before history); the
  trimmed mark across restores; an encode's cancel (nothing once it fires, the same bytes until then); the character
  width table's fingerprint; the Restart seeds, and a seed's encode stopping at whichever look its cancel fires on.
  About a minute. Part of the workspace nextest run. Run it when the crate or anything under `vendor/` changes. Ignored
  tests, run by hand in release: the snapshot spike's full round-trip configuration
  (`cargo nextest run -p farhelm-terminal-emulator --release --run-ignored only -E 'test(/^full_size_round_trip_seed_/)'`,
  a few minutes), the review's 300,000 short scripts (`-E 'test(short_scripts_round_trip_at_review_size)'`) and 230,000
  hostile blobs (`-E 'test(hostile_blobs_never_panic_at_review_size)'`), the full round trip over private recordings of
  real sessions named in `FARHELM_SNAPSHOT_RECORDINGS` (`-E 'test(private_recordings_round_trip)'`, passed to the
  recorder with `--keep-farhelm-env`), the per-terminal memory measurement against the crate's stated budget
  (`-E 'binary(memory)'`, release, Linux; its numbers print only with `--no-capture`, which the recorder's generic mode
  accepts), and `write_missing_golden_fixtures`, which writes the fixtures of a new golden script and never overwrites
  one.
- `python3 scripts/record-test-run.py --kind development --selection 'transcript benchmarks' --concurrency 'one test at a time' -- cargo nextest run -p farhelm-gui --lib --release --run-ignored only -E 'test(/rendering::benchmark_/)' --no-capture`
  — the ignored benchmarks of the direct-agent transcript (`src/direct_agent/tests/rendering.rs`): long conversations,
  replies and tables attached, redrawn, scrolled, resized, typed below and added to with the real text system. Each
  prints a Markdown table with the median and 95th percentile of the CPU time and how much work each stage did. On Linux
  they also print peak memory, except for the reversed typing pair whose windows share a process. They assert no time.
  Compare on the same machine. Run them when changing how the transcript is laid out or drawn; the counts that must hold
  on every machine are in ordinary tests of the same file.
- `python3 scripts/record-test-run.py --kind development --selection 'transcript rows left out, long' --concurrency 'one test at a time' -- cargo nextest run -p farhelm-gui --lib --release --run-ignored only -E 'test(shows_in_nothing_for_long)' --no-capture`
  — the ignored long version of the comparison in `src/direct_agent/tests/reach.rs`: random steps in a transcript drawn
  whole and in one that leaves out the rows out of view, which must look the same. The short version is an ordinary
  test. Run it when changing which of the transcript's rows are drawn or where. NOTE: nextest's five-minute limit
  applies.
- `python3 scripts/record-test-run.py --kind development --selection 'snapshot encoder benchmark' --concurrency 'one test; fixtures sequential' -- cargo nextest run -p farhelm-terminal-emulator --release --run-ignored only -E 'binary(encode_speed)' --no-capture`
  — the ignored snapshot encoder benchmark (`tests/encode_speed.rs`): typical, true-color and image-like output at 200
  columns, 60 screen rows and 12,000 history lines, measured in sequence. Each reports five encodes' median and spread,
  blob size and history dropped. Fixture shape and repeated bytes are asserted; elapsed time is not. Compare on the same
  machine with load recorded. Generic recording permits `--no-capture`; the controlled nextest mode does not. Run it
  when the snapshot encoder changes, beside correctness and memory checks; minutes, no network.
- `python3 scripts/record-test-run.py --runner nextest --kind development --selection 'agent screen fixtures' --concurrency '4 nextest slots; retries 0' -- cargo nextest run -p farhelm-supervisor --lib -E 'test(/^agent_kind::screen_fixtures::/) | test(/^agent_kind::status_line_fixtures::/)'`
  — status detection against the captured agent screens (`crates/farhelm-supervisor/tests/fixtures/screens/` and
  `tests/fixtures/status-lines/`, `docs/agent-screen-fixtures.md`): the fixtures' shape and privacy checks, each screen
  read as the state it was captured in by its harness's reader, the permission-mode footers, and each screen painted
  into the supervisor's terminal emulator reading back as the same text, with every row on its own row, and read by its
  reader as the captured screen is. The captured text is the expected value. Seconds, in-process. Part of the workspace
  nextest run; run it when a status reader, the emulator crate, `vendor/` or the fixtures change.
- `python3 scripts/record-test-run.py --runner nextest --kind development --selection 'grid input encoder' --concurrency '4 nextest slots; retries 0' -- cargo nextest run -p farhelm-supervisor --lib -E 'test(/^grid_input::/)'`
  — the supervisor's encoder of grid viewer input (`crates/farhelm-supervisor/src/grid_input.rs`): keys against
  Farhelm's key table `crates/farhelm-supervisor/tests/fixtures/grid-keys.jsonl` (the sequence for every key code below
  256, modifier set, platform and cursor-key mode), mouse reports against its mouse table
  `crates/farhelm-supervisor/tests/fixtures/grid-mouse.jsonl` (every grid mouse event, modifier set, reporting mode and
  encoding, at the screen's edge and the default encoding's limit), pastes (bracketed-paste markers once around a paste
  of several parts, line endings and sanitizing carried across parts, the closing marker of an interrupted paste), UTF-8
  mouse coordinates, focus reports, the wheel on the alternate screen, and `Input` framing. Seconds, in-process. Part of
  the workspace nextest run. Which keydowns become key messages at all (third-level shift, lone capitals, the key after
  a dead key) and mouse motion de-duplication are the GUI's, not this selection's. Both tables are checked-in contract
  data, first computed from the xterm.js code Farhelm's terminals used before the grid. The key table was rendered from
  the old Dioxus UI's grid client, whose generator went with that UI; both tables are now edited by hand, together with
  the encoder, and a changed row is a key a program will read differently.
- `python3 scripts/record-test-run.py --kind development --selection 'vendored vte' --concurrency 'libtest default threads' -- cargo test --manifest-path vendor/vte/Cargo.toml --features ansi`,
  `python3 scripts/record-test-run.py --kind development --selection 'vendored alacritty_terminal' --concurrency 'libtest default threads' -- cargo test --locked --lib --manifest-path vendor/alacritty_terminal/Cargo.toml`
  and
  `python3 scripts/record-test-run.py --kind development --selection 'vendored crates paired' --concurrency 'libtest default threads' -- cargo test --locked --manifest-path vendor/pair-tests/Cargo.toml`
  — the vendored, patched terminal crates (`vendor/README.md`): upstream's unit tests plus the tests of Farhelm's
  patches (the parser's ground state, the OSC payload and its overflow notice, zero-width, hyperlink and title caps,
  hyperlink reuse, the per-terminal extra storage, the history counters, XTVERSION, the pending-wrap flag only under
  autowrap, the erase and cursor movement fixes, clearing a row after it grew), and in `vendor/pair-tests/` the tests
  that need both patched crates together (an OSC 8 the parser drops ending the terminal's hyperlink). These are excluded
  from the workspace, so no workspace test run, clippy, `cargo fmt` or dprint (beyond `vendor/README.md` and
  `vendor/pair-tests/Cargo.toml`) reaches them, and CI does not run them. Run all three when anything under `vendor/`
  changes; seconds, plus a first download of the crates' own locked dependencies.
- `python3 scripts/record-test-run.py --kind development --selection 'vendored gpui native keys, driver record, hitbox occlusion, accessibility press, interrupted press, motion preference, activation token, ellipsis and right-to-left wrapping' --concurrency 'libtest default threads' -- cargo test --locked --manifest-path vendor/gpui/Cargo.toml --features test-support --test native_key_metadata --test driver_record --test hitbox_occlusion --test accessibility_press --test interrupted_press --test reduce_motion --test activation_token --test mixed_font_ellipsis --test right_to_left_wrap`
  — the vendored GPUI core's tests of Farhelm's patch layers (`vendor/README.md`, "GPUI"): original repeat, Down and Up
  propagation, consumption before logical key matching, unchanged binding selection, and no native identity on synthetic
  keys or replayed prefixes; a list item's selected, not-selected and unmarked states in the bridge's driver record; and
  a plain label's accessible value defaulting to its name, with no value given to other roles; and an unavailable
  element's recorded state, with the names and states each platform is told. The occlusion test covers the order and
  clipped bounds of mouse-blocking hitboxes in the rendered frame. The accessibility press test checks that a screen
  reader's press on a covered or scrolled away control does nothing. The interrupted press tests check that a button
  forgets a press while unavailable. The motion preference test checks that subscribers see each new value until their
  subscription is dropped. The activation token and ellipsis tests check that activating a window with a token still
  activates it on a platform without tokens, and where a line that mixes fonts is cut for its ellipsis. The
  right-to-left wrapping test checks that wrapped rows hold the words in the order they are read, and that other text
  wraps as upstream wraps it. The GPUI trees are excluded from the workspace. Run this selection when anything under
  `vendor/gpui`, `vendor/gpui_platform_linux`, `vendor/gpui_platform_macos`, `vendor/gpui_renderer_wgpu` or
  `vendor/patches/gpui/` changes. It takes minutes, since it builds GPUI on its own.
- `python3 scripts/record-test-run.py --kind development --selection 'vendored gpui_platform_linux clipboard, native keys, drop position and click timing' --concurrency 'libtest default threads' -- cargo test --locked -p gpui_platform_linux --lib -- attachment_clipboard native_key_metadata motion_during_uri_read wayland_click`
  — the vendored Linux tree's tests of Farhelm's patch layers (`vendor/README.md`, "GPUI"): the physical identity native
  key events carry and the US label of a key that types a non-Latin letter, the timing of nearby clicks across a delay
  or timestamp wrap, the drag position kept while the file list is still being read, and the Wayland clipboard: which
  flavors the text read and the payload read ask a selection offer for and in what order, the local files a file list
  yields, fallback after an empty list and none after a failed pipe, and a read cancelled when the offer expires. They
  exercise the flavor choice against stand-in offers, never a compositor or a real pipe. Run from the checkout root, as
  a package of the workspace's graph, so that the tree builds against the patched core. Run it when anything under
  `vendor/gpui_platform_linux/` or its patches changes; a few minutes the first time.
- `python3 scripts/record-test-run.py --runner nextest --kind development --selection 'helm terminal relay' --concurrency '4 nextest slots; retries 0' -- cargo nextest run -p farhelm-helm --lib -E 'test(/^terminal::tests::/) | test(/^client::tests::/)'`
  — the helm's terminal WebSocket (`crates/farhelm-helm/src/terminal.rs`) and its supervisor client
  (`crates/farhelm-helm/src/client.rs`), in-process against stand-in supervisors: attach, takeover, refusals, data that
  beat the attach reply reaching the WebSocket client first, replay-complete ordering, heartbeat, frame and queue
  bounds, the stall detach, teardown, and the supervisor client's requests, uploads and relays, and the attachment trace
  (the `farhelm_helm::terminal_attachments` debug events) reporting each attachment's start and end once. The grid
  stream: relayed unread both ways (a 200 KiB frame sent before the reply, a client message of exactly the 64 KiB input
  bound arriving as one frame, resize, and a client's pause and resume dropped after it), a message over that bound
  ending the attachment with nothing forwarded after it (on the socket, and in the supervisor client whoever sends
  next), a slow client paused by the helm and resumed once it catches up with no frame lost, at 32 KiB messages with a
  writer queue's worth arriving after the pause and at 1 MiB rows with 8 arriving after it, a client's own pause and
  resume never touching that flow, the queue's pause and resume marks, event and byte bounds and frame bounds, an ended
  attachment never paused again, and a wedged client's handler ended by the stall detach (premise: parked mid-send with
  the attachment live; oracle: the handler's own teardown `Detach` and the socket's close). Under a minute. Part of the
  workspace nextest run. Run it when the helm's terminal relay, its supervisor client's terminal queue or the protocol's
  attach messages change.
- `cd crates/farhelm-supervisor/asset-js-tests && node --test` — the OMP conversation-reporter asset's own execution
  proof: dispatch ordering against a controlled subprocess mock (including a deliberately nonserialized variant the
  proof must reject), stale-id cancellation, execution-time file recheck, the subscribed transition events, and the
  silent-failure boundary, run against the real shipped asset. Run it from inside the directory rather than as a glob
  from the repo root: node's no-argument default discovery (every `*.test.js` in cwd) is the oldest, most
  version-portable form the test runner has, and CI pins no node version. The release gate runs it through the recorder
  with the `OMP reporter asset scenarios` selection.
- `cd website/feedback-tests && node --test` — the feedback endpoint's handler (`website/feedback/handler.js`, deployed
  as `website/api/feedback.js`): method, configuration and size refusals, field caps counted in code points, fences that
  user text cannot close, and that no response or log line carries the token, the inbox's name, the message or the
  contact. Configuration and the GitHub client are injected; nothing touches the network or `process.env`. Run it when
  the handler or its tests change; CI's website job runs it beside the website build.
- `cargo clippy -p farhelm-desktop --all-targets -- -D warnings` and
  `cargo clippy -p farhelm-desktop --all-targets --features agent -- -D warnings` — the desktop app sits outside
  `default-members` (unlike the GPUI GUI crates, which are default members), so the default-member clippy run never
  lints it; the second run lints it with the test-automation bridge compiled in (`docs/gui-agent.md`). It runs the GPUI
  app, so on Linux it needs GPUI's build packages (named under the workspace nextest run) and the GLib development
  package (`libglib2.0-dev`) for GIO. CI's `desktop` job runs exactly these.
- `python3 scripts/record-test-run.py --runner nextest --kind development --selection 'desktop app' --concurrency '4 nextest slots; retries 0' -- cargo nextest run -p farhelm-desktop`
  — the desktop app's process (`crates/farhelm-desktop/`): the bootstrap's supervisor discovery, record and replacement
  decisions, the pre-window refusal surface and its native helper commands, the host listing it reads at startup, the
  app's state files, the window frame's format and restore arithmetic, the embedded helm's arguments carrying a staged
  run's ensure-hosts file (its hosts listed, at made-up `.invalid` destinations it never reaches), bundle resolution,
  the updater against injected dependencies (no network or real bundle), the update readout's wording, and that the
  ordinary build's binary holds no reader of an agent build's staged session and host values and no name of its staged
  file hover action. Excluded from the workspace nextest run above, so this is the only development run of these tests.
  On Linux it needs the packages the clippy entry above names, and no others. The release gate runs this selection on
  both of its test legs: on x86_64 Linux after the workspace run, and on macOS together with the GUI crates
  (`-p farhelm-desktop -p farhelm-gui -p farhelm-grid-model -p farhelm-input-mapping`), each with a doctest run beside
  it. The focused `uninstall-macos` job also runs the three tests for installed, symlinked and moved bundles on the
  native filesystem with
  `cargo nextest run --locked -p farhelm-desktop --lib -E 'test(/the_updater_runs_only_for_the_installed_release_bundle|a_symlinked_path_to_the_installed_bundle_counts|a_moved_release_hands_the_window_only_location_advice/)'`.
- `python3 -B scripts/check-gui-lints.py` and `python3 -B scripts/test-check-gui-lints.py` — proves every ban in
  `crates/gui/clippy.toml` still fires: it lints `crates/gui/lint-demo` (a non-default member that violates each ban on
  purpose behind its `violations` feature) and fails when a demo's expected diagnostic is missing or a ban has no demo.
  It also fails on an `allow` or `expect` of a `disallowed_*` lint anywhere in `crates/gui/` but the owner items the
  foundation ownership table's lint exceptions column lists (the script's `EXCEPTION_OWNERS`), and on a switch for a
  whole crate: a `[lints]` entry in a GUI crate's Cargo.toml (or the workspace table it inherits) that allows a ban, its
  group or `warnings`, and any clippy configuration under `crates/gui/` but the shared `clippy.toml`. Clippy matches
  banned paths by name, so a GPUI or GPUI Kit upgrade that moves an item would otherwise end its ban silently. Run it
  when `crates/gui/clippy.toml`, the demo crate, the GPUI or GPUI Kit versions, a lint `allow` in `crates/gui/`, a GUI
  crate's `[lints]`, or a clippy configuration under `crates/gui/` change. Reuses the default-member clippy build; needs
  the same Linux packages. CI's `clippy` job runs both.
- `python3 -B scripts/check-crate-layering.py` and `python3 -B scripts/test-check-crate-layering.py` — from
  `cargo metadata --all-features`, fails when a crate under `crates/gui/` reaches `farhelm-helm` or `farhelm-supervisor`
  through normal or build dependencies, when the helm reaches the supervisor or the supervisor the helm that way
  (R-8F135; the helm's dev-dependency on the supervisor does not count), when `farhelm-common` reaches any other
  workspace crate (R-MVW53), when `terminal-host` or `agent-host` reaches any other workspace crate (R-3P6FJ and
  R-M6VSZ; the agent host's dev-dependency on the terminal host does not count), when one of those five crates is no
  longer a workspace member, when a crate other than the GPUI app crates the script names reaches GPUI or GPUI Kit, or
  when the manifest of a GUI crate, `farhelm-desktop` or `farhelm-helm-client` does not deny clippy's `unwrap_used` and
  `expect_used`. Seconds, nothing compiled. Run it when a manifest under `crates/gui/`, the manifest of
  `farhelm-desktop`, `farhelm-helm-client`, `farhelm-helm`, `farhelm-supervisor`, `farhelm-common`, `terminal-host` or
  `agent-host`, the workspace `Cargo.toml`, or `Cargo.lock` changes. CI's `deny` job runs both.
- `python3 scripts/record-test-run.py --kind development --selection 'GPUI app goldens' --concurrency 'up to four renderer processes' -- python3 scripts/check-gui-goldens.py`
  — the GPUI app's screenshot goldens (`crates/gui/farhelm-gui/src/goldens/`): every component, the dialog frame and the
  layer manager's overlays (a tooltip, a popover, the prompt over its veil), the keyboard focus ring, host-supplied text
  over its spoofing corpus, a direct agent's conversation, activity, approvals and voice controls at two pane sizes, the
  terminal's styles and cursor shapes, and an attached terminal's status line and exit line, light and dark, compared
  pixel for pixel with reference PNGs. The references are in a separate private repository, not this one
  (`scripts/gui-goldens.py` has the why and the storage's shape), and main keeps only the manifest
  `crates/gui/farhelm-gui/tests/goldens.txt`, one line per picture with its git blob id. The script fetches the pictures
  the manifest names (`scripts/gui-goldens.py fetch`, into `target/gui-goldens/`; every picture ever published the first
  time, then only what changed) and points the test at them through `FARHELM_GOLDENS_DIR`. That needs read access to the
  storage repository through plain `git` over HTTPS with whatever credentials the running machine has (on a maintainer's
  machine `gh auth setup-git` is enough); git never prompts on the terminal for HTTPS credentials, so a missing
  credential fails the run. A machine without that access runs the goldens against a copy fetched elsewhere
  (`scripts/gui-goldens.py fetch --manifest <file> --cache <dir> --dir <dir>`, which also works when the script is
  extracted from any commit and run outside a checkout, fetches for another commit's manifest saved to a file): with
  `FARHELM_GOLDENS_DIR` set to it, and `--keep-farhelm-env FARHELM_GOLDENS_DIR` passed to the recorder, the script
  fetches nothing. The test fails, never skips, when the variable is unset or a picture is missing. It is ignored in
  workspace runs because it needs the software renderer, which the script selects (Mesa's lavapipe on Linux: the
  `mesa-vulkan-drivers` and `libegl-mesa0` packages). After an intended visual change, `--update` writes every capture
  to `target/gui-goldens/captures` instead of comparing, and `python3 scripts/gui-goldens.py publish`, which needs push
  access to the storage repository, pushes the pictures the storage lacks and rewrites the manifest's lines (a scene
  that no longer exists loses its line). It refuses captures taken against another manifest than the current one, so
  publish before rebasing, or run `--update` again after. Update encodes each capture once. The runner marks the
  captures complete only after a successful full run. An update and a publisher require exclusive access to the capture
  directory. A comparison keeps the new PNG only when the reference is missing, unreadable or differs, at the reported
  path under this checkout's `target/gui-goldens/compare-*/`. Its fetched references belong to the same run. A broken
  scene is reported alongside the others, and later scenes still run. Run the comparison only during development and
  landing when drawing code under `crates/gui/farhelm-gui/`, its fonts, GPUI, or GPUI Kit change. Mesa or font stack
  updates on hosted CI and release runners can change exact pixels, and fetching the references directly requires access
  to a private repository. The release gate runs desktop unit tests on Linux and macOS and a headless Wayland end-to-end
  smoke test on Linux (`scripts/gui-e2e-smoke.py`). The development profile optimizes the PNG, renderer and UI
  dependencies used here. In a single-process planning trial on Linux, this reduced the 328-picture update from 668 to
  89 seconds of render time with identical files. At that point the update encoded each PNG twice. Expect a rebuild when
  first switching to this profile. For visual review, render the scenes the change touches using `--scene 'settings-*'`
  (repeatable, in compare or update mode). When that run prints `golden changes page:`, give the reviewer the entire
  `target/gui-goldens/changes/` directory along with the intended design. A complete render with no differences produces
  no page; one with a missing or failed picture produces a page that lists them. Batch fixes from source and visual
  review, then re-render the touched scenes once per round. Before publishing, run one full `--update` and inspect any
  page it reports to see the effects of shared components across the catalog. Treat an unintended changed scene on the
  page as a finding. Only a full successful update can produce a completion marker. Additional Cargo build options go
  before a bare `--`. Only libtest output options are supported after it, and `--scene` is the selector. The runner
  builds the test binary once and splits the scenes among four processes by default, capped at available CPUs and
  selected scenes. A comparison writes highlights from the pixels it already has. An update gives the same binary only
  the changed picture pairs that have references after rendering. Use `--jobs N` to change the process budget for both,
  including `--jobs 1` for a serial run. Use Cargo's `-j N` before `--` to limit build jobs. Parallel output is grouped
  by process. Selected updates write to `target/gui-goldens/selected-captures` and preserve a full update's pictures and
  completion marker. Two bounds keep a broken fixture from hanging the run: a scene that redraws more than the harness's
  render budget (`MAX_SCENE_RENDERS`, several times the most any scene of the catalog needs) fails within seconds with a
  message naming it, and the rest of the batch still renders; and the render phase has a wall-clock deadline
  (`--render-timeout SECONDS`, 30 minutes by default) after which the runner kills its renderers, prints their partial
  output with the appearance each was stuck on, reports the missing renders and exits 124. When the task has boats, run
  all of this there instead, except the publish: `scripts/boat/boat-tests.ts goldens` (`.agents/boat.md`, "GPUI goldens
  on a boat") takes the same `--update` and `--scene`, brings the pictures back and prints the publish command for them,
  which needs `--captures`.
- `python3 -B scripts/test-check-gui-goldens.py` — checks the golden runner with a stand-in renderer: private comparison
  references and captures keep earlier failures available, the renderer holds the update's capture lock, and a full
  update receives a completion marker only after rendering. Compare and update fail when an expected appearance never
  renders, reports a failure, or needs a capture that is missing. The review page lists these appearances even when it
  has no changed PNGs. Failed, incomplete or selected updates cannot be published. The tests also cover Cargo's
  executable discovery, ordered pattern matching and an unmatched pattern refused before rendering. It also checks the
  CPU cap, disjoint work groups and a real killed worker that leaves other workers' captures available without
  certifying the update. Real stand-in renderers that hang check the render deadline (both killed, their partial output
  printed with the first appearance of each group that has no receipt, status 124, the missing renders on the changes
  page, nothing certified) and a stop during a hang (partial output printed, no page). Stand-in children check that a
  job that had already exited when the deadline passed is not timed out, and that one a signal ended (as a Ctrl-C at the
  terminal does) is reported as cut short beside a timed-out one. The changes page checks exercise packaged pictures and
  highlights, native update requests, size changes, removal of stale pages, and an update without access to the store.
  Run it when the runner or the page generator (`scripts/golden_changes_page.py` and
  `crates/gui/farhelm-gui/src/goldens/changes.rs`) changes. Seconds, no graphics renderer or network. The Rust unit
  tests filtered with `cargo test --locked -p farhelm-gui --lib goldens::changes` check exact highlights and size
  changes without drawing. `cargo nextest run -p farhelm-gui --lib -E 'test(/^goldens::render_budget_tests::/)'`
  (through the recorder) runs fixtures that re-arm themselves every frame through the goldens' batch loop, without a
  renderer, one tripping the render budget as its window opens and one inside the staging loop with a cleanup and a
  teardown that panic as well: each fails with the budget's message for its scene, a teardown panic after a good render
  is still reported, and the scene after them renders. Run it when the golden harness in
  `crates/gui/farhelm-gui/src/goldens/mod.rs` changes; under a second, part of the workspace nextest run. The stand-in
  also verifies that a selected update preserves a full capture set.
- `python3 -B scripts/gui-goldens.py --self-test` — fetching and publishing the golden references, against a bare
  repository in a temporary directory standing in for the storage repository: a publish and a fetch round-tripping every
  picture under the one ref `refs/gui-goldens/keep` (never a branch or tag), a second publish adding a snapshot of only
  the changed picture on top of the old keeper, unchanged captures pushing nothing, the first publish pushing pictures
  the manifest already names, the manifest gaining new scenes and dropping gone ones while another platform's lines
  stay, captures taken against an older manifest refused, a publish that lost the race to another retrying on the
  winner's keeper, a warm cache fetching with the storage unreachable, a fetch for a manifest given as a file writing
  that manifest's pictures (an older one's) rather than the checkout's, a copy of the script run from a temporary
  directory with `--manifest`, `--cache` and `--dir` fetching without a checkout around it, a cached blob that does not
  hash to its id and a blob the storage lacks each failing the fetch and leaving no directory, a directory the fetch did
  not write and a regular file left alone, an unfinished capture refused before anything is pushed, and malformed or
  repeated manifest lines refused. Seconds, no network. Run it when the script changes.
- `python3 scripts/record-test-run.py --kind development --selection 'GPUI host text on macOS' --concurrency 'libtest default threads' -- cargo test --locked -p farhelm-gui --lib host_text::`,
  on a Mac — the host-supplied text tests, including the macOS-only
  `host_text::tests::on_macos_core_text_keeps_a_sentence_flowing_and_its_host_parts_isolated`, which shapes a sentence
  naming a host value with CoreText and the bundled fonts: it flows between words, breaks before the value, keeps the
  value's direction isolated, and puts wrapped right-to-left rows in reading order (R-V21EK). It caught a Mac-only
  line-break bug that Linux runs cannot see, since Linux shapes with cosmic-text (the test's own docs explain it). CI
  does not run `farhelm-gui` tests on macOS, and the release gate's macOS leg, which runs all of them, runs only at a
  tag, so before that a Mac sees them only when run by hand. Run it on a Mac (the shared test Mac under its lock,
  `docs/gui-agent.md`, "On a Mac", when an agent runs it) when `crates/gui/farhelm-gui/src/host_text.rs`, the bundled
  fonts under `crates/gui/farhelm-gui/assets/fonts/`, the GPUI version, or a GPUI patch (`vendor/README.md`, "GPUI")
  change. It compiles the GUI crate's tests and needs no GUI session.
- `python3 -B scripts/test-gui-agent.py` — the harness that drives the GPUI app (`scripts/gui-agent.py`,
  `docs/gui-agent.md`; headless on Linux, in the GUI session on a Mac): the run directory's checks (absolute, and
  shallow enough for the deepest socket's path limit), a staged run's safety (every harness's program resolving to the
  run's wrapper through its private PATH and the machine's own login bash, whatever the caller's PATH and profile say;
  no credential or caller configuration left; the scripted backend forced on at every launch, a relaunch included; the
  wrappers covering even shared agent executables), its remote supervisors against a stand-in `farhelm` (started staged,
  recorded before any wait, stopped with their terminal hosts, a stranger's pid never claimed), its private sshd against
  the machine's real `sshd` and `ssh` (both staged spellings of this machine logging in through the shim with the run's
  own key, known_hosts and no agent, every other destination refused, and `stop` leaving neither the sshd, its
  connections nor a detached shared connection running; skipped, which is missing coverage, without OpenSSH), the app's
  environment (nothing of the caller's display, bus, bridge or `FARHELM_*` variables; on Linux the run's own compositor
  and lavapipe; the run's state directory and supervisor program, the window size, appearance and payload directory a
  run asks for, and the start dialogs off unless it asks for them), a `--user-session` run (the caller's runtime
  directory and bus reaching the app and nothing else of the caller's, refused on a Mac, without them or in a staged
  run, the supervisor's systemd scopes turned off in every other Linux run and only there, and `stop` recording only the
  local host's sessions and containers from the run's helm and removing only those and their exact units, against
  stand-in `podman` and `systemctl`), the payload directory's checks (absolute, and an existing directory), the seeding
  requests (a `--fleet` kind's replay shape, its transcript fitting a narrow terminal, and only the waiting kind
  declaring an agent type; the `spawner` kind's spawn script by its bare name, and the local host's YOLO setting it
  turns on), a `--scenario` run (the scenario's checks and refusals, its pins file with each host's staged history,
  folders, trash and file checks, the `~` directories it creates in the staged home, the create requests and replay
  scripts it makes, and against a stand-in helm the open session created first and the status and shield checks), a
  scenario `capture` (the transcript's readiness line, the pointer parked only clear of hover and tooltip reactions, the
  leak check refusing machine paths anywhere and the account's ssh spelling and the hostname only where drawn, the size
  check quoting the window's points and scale, and against a stand-in bridge the order of park, focus click, park and
  shot, refusing failed checks, and `--keep-focus` retaining the parks and leak probes without a click or transcript
  wait, and `--park` hovering its named id without searching and naming a refused target, and a failed automatic park
  naming the reacting elements and hover refusals with bounded output), a capture's settling, which leaves the
  terminal's contents out of what must stop changing, the wait for a fleet's statuses, `terminal-text --wait` asking
  again until its text shows, a helm reply without a body read as none, that a recorded pid whose start time no longer
  matches is never signalled (from /proc on Linux, `ps` on macOS, in the C locale and UTC), and the `--lock` rules: held
  until the holder is stopped, kept by `stop` while part of the run may still be running, given up by a holder whose
  `start` was killed while it waited, and a lock path that cannot be opened failing at once), and on Linux the private
  scaling keyfile and cleanup of a compositor that fails to start. Seconds; builds nothing and starts no app (the sshd
  tests start a private sshd on 127.0.0.1); runs on Linux and macOS. The harness itself is a tool, not a gate: an
  end-to-end run (`start`, then `stop`) builds the app and needs `mutter`, `dbus-run-session` and lavapipe on Linux, or
  a logged-in GUI session of the same user on a Mac. Run the tests when the script changes, and an end-to-end run when
  the script, the bridge's wiring in `farhelm-gui` or `farhelm-desktop`, or the app's startup changes. Rejected images
  stay in the run directory under unique names that later captures cannot overwrite. The scenario tests check that
  staged history accepts Grok Build and refuses Cursor and old Grok. The wire name check covers both `codex` and
  `codex-direct`, plus `claude` and `claude-direct`. The staged wrappers also cover the Claude adapter's Node command.
- `python3 -B scripts/test-gui-screenshot-batch.py` — the page `scripts/gui-screenshot-batch.py` builds to compare the
  GPUI app with the old app's reference pictures (`docs/gpui/screenshot-batch.md`): unported reference scenes say "not
  yet ported" and pictures the batch did not take say "not captured in this batch", mockups are labelled, a capture sits
  next to its reference scene with its variant and real size, touched scenes come first and once, unknown touched ids
  and a failed capture, start or stop are shown, each golden labelled with its platform, a reference scene missing from
  the committed scene list (`docs/gpui/screenshot-scenes.json`) is flagged, manifest-only goldens included in capture
  and page order, optional titles and pairings, stale or duplicate overrides and generated section id conflicts, the
  committed list checked against the golden manifest, and the output being outside the checkout and new. Reading PNGs is
  checked against every row filter and for an opaque RGB picture (librsvg's output) read back as RGBA, and cropping a
  Linux capture's window frame against a framed picture and pictures without that frame (left uncropped and reported),
  and a region crop preserving the selected pixels and the source. The capture step runs against a fake `gui-agent.py`:
  one app run per variant with its theme, size (on Linux, larger by the frame, cropped back to the variant's size) and
  lock, `stop` after every `start` that made a run directory (also a failed or interrupted one), a failed start (also
  with no app scenes), a failed or timed-out step, a failed `stop`, a theme the manifest names for no platform or a
  named picture the fetched directory lacks failing the batch, every platform's goldens copied wherever the batch runs,
  and run directories removed when clean and kept when not, and scenes with their own `start` options getting an app run
  of their own while the rest share the list's `app_start`, and a scene whose `sizes` limits it run only at those sizes,
  with the page giving its `sizes_why` for the others. Seconds; needs neither the app nor the reference set. The batch
  itself is a tool, not a gate. Run the tests when the script or the scene list changes, or the golden manifest gains or
  loses a scene.
- `python3 -B scripts/test-docs-shots.py` — the docs screenshot engine (`scripts/docs_shots.py`): page modules refused
  without SHOTS, with bad or duplicate shot names, or with empty or non-id regions or a non-id park target; crop unions
  padded, clamped to the content after the Linux frame crop, and scaled; a release declaration matched to its version's
  listing, a published release shot skipped unless requested, repeatable page and shot selection in declaration order,
  refusal of unknown names and individually selected frozen shots, the local wrapper clearing only selected outputs, and
  against a stand-in harness, failed captures leaving no output while later shots run and layer reset failing after six
  Escape presses; malformed annotations and crop limits refused, callout text wrapped and boxes placed as the old
  browser overlay did, `{session:}` and `{host:}` targets resolved from the run, and a drawn callout kept whole inside
  the crop with the uncovered pixels left as captured (with `rsvg-convert`; without it that test prints `SKIPPED`, which
  is missing coverage). Seconds, no app or network. Run it when the engine, `scripts/docs_callouts.py` or its page
  modules change. The release recipes' stand-ins also check that failed steps clear the custom-agent draft and the
  inline Replace question. The shell checks listed with the README hero also cover the capture command. Run
  `scripts/docs-screenshots.sh --local` on Linux to check the staged app at 2x and the complete capture record. For a
  GUI change, pass `--only <page>` or `--only <page>/<shot>` for every affected page or shot in one invocation and
  inspect the images it prints.
- `python3 scripts/record-test-run.py --kind development --selection 'demo video recorder' --concurrency 'one unittest process' -- python3 -B scripts/test-readme-video.py`
  — checks segment timing, mark selection, complete frames, encode arguments and output ownership. For the capture
  overlay, run `cargo nextest run -p farhelm-gui --features agent --lib -E 'test(/^demo_video::/)'` through the
  recorder. A live `scripts/readme-video.sh` run on Linux also needs Mutter, lavapipe and ffmpeg with libx264. Inspect
  every marked still. Publishing the video is a manual step.
- `python3 -B scripts/test-gui-e2e-smoke.py` — the end-to-end smoke's refusal to start while a `test_` function sits
  anywhere but directly in its `Smoke` class, where unittest would never run it (a jj automatic merge once hid two steps
  inside a module-level function that way), or while two steps share a number (areas merging steps under one number run
  them in an order neither chose) or a name (Python keeps only the last): a clean class and distinct numbers pass, a
  step inside a module-level function, one at module level and one in another class are each reported with its line, a
  shared number is reported with every step and line using it, a step defined twice with both lines (once, not again as
  a number clash), the committed script passes with unittest collecting every `def test_` it spells out, and `main`
  refuses before it makes a run directory or starts anything. Seconds; starts nothing. Run it when
  `scripts/gui-e2e-smoke.py` changes, a new step included.
- `python3 scripts/record-test-run.py --kind development --selection 'GPUI app end-to-end smoke' --concurrency 'one app run, steps in order' --termination-grace 30 -- python3 -B scripts/gui-e2e-smoke.py`
  — the GPUI app end to end (`scripts/gui-e2e-smoke.py`): the real app, its embedded helm and a real supervisor with
  three basic fake agents, driven through the bridge by `scripts/gui-agent.py`. In one app run, in order: the list shows
  every seeded session; a click on a row opens its terminal, which shows the fake agent's ready line and echoes a
  stamped line typed into it; a row's actions button opens its menu and Escape closes it; the menu's Delete asks, and
  Confirm delete removes the session from the helm's listing and its row from the window; the menu's Rename opens the
  rename dialog, and a saved title reaches the helm's listing and the row; on a session of its own, a paste of over a
  megabyte that the receiving program put on the clipboard (an OSC 52 write) reaches it whole between one pair of
  bracketed-paste markers, with an end marker embedded in it removed rather than ending the paste early (on a Mac only:
  the step is skipped on Linux, where headless Mutter never lets the app own the clipboard, so a Linux run is no
  evidence for paste); in a fresh session, non-ASCII text committed to the focused terminal without another click
  reaches the program and comes back echoed; on two sessions of its own, the quick switcher's chord from one's focused
  terminal opens the switcher, and part of the other's title and Enter make the helm record the other as last selected
  and focus its terminal; and on another session of its own, the wheel scrolls a terminal back to lines that scrolled
  off and a typed key returns it to the live screen; and the row menu's Stop asks about a working agent without tabs,
  listed as running before confirmation and exited after, and Replace keeps a second session's title under a new id and
  not the old one; and on a session of its own, a click on the local host's avatar in the host rail narrows the list to
  that host through the helm's channel query (the chip names the host and the count reads "N of N"), and a click on the
  chip widens it again and focuses the rail's All; and on a session of its own, left unopened and idle, the menu's Mark
  read, Mark unread and Mark read again make the helm list a seen stamp, none, and one again; and with the sidebar's
  divider focused, Right makes the helm store a width 10 pixels wider and Left the starting width again, focus staying
  on the divider; and on a session of its own, a command launch declaring Muse that runs the fake agent's hook-reporting
  script, a conversation reported through the injected hook makes the helm list it resumable, and the open session's
  header's Restart relaunches it: its terminal shows the resumed launch's marker and the helm lists it live again; and
  at the host rail's foot, a click on Hosts shows host management and a second hides it, with focus on Hosts throughout,
  and a click on the gear opens Settings with focus on its first switch, and Escape closes it with focus back where it
  was before the click; and a click on the rail's Add host opens the Add host dialog, and Escape closes it with focus
  back where it was before the click; and on two sessions of its own, replayed to hold a running and an idle screen, the
  status segments' Running and Idle each list only the session in that status, with the helm's count of its sessions in
  that status against the fleet as "N of M", and All lists both again with the plain count; and on three fake SSH hosts
  of its own, a host menu's Remove asks and Cancel keeps the host with focus back where it was before the click on the
  menu toggle, while Remove, the permanent answer and then Remove without asking make the helm forget each; and on a
  fake SSH host of its own, a host menu's Update shows its held run's progress inline with the row folded, its failure
  opens the row on the failed step and the scripted backend's reason, and the menu's Re-run updates the host; and on
  three sessions of its own, once a line typed into the oldest has set the helm's activity order apart from its creation
  order, choosing Newest created and then Title A–Z from the list title's order menu makes the helm store each order and
  the window draw the three in the helm's own order for it, and Recently active is chosen again; and on a session of its
  own, open and idle, Running takes its row out of the list while the details bar still names it, and the Rename
  shortcut renames it in the helm's listing; the Help menu opens on Send feedback, has no SSH command item, and Escape
  returns focus where it was before the click; from the Help menu, Send feedback opens its dialog, a typed contact
  brings up Reuse for future feedback, and Cancel closes it with focus back where it was before the click on ?, never
  pressing Send; and a click on the session list header's Trash opens its dialog with focus on Close and, once the helm
  has read the local host's trash, says the trash is empty, and Escape closes it with focus back where it was before the
  click; and on a session of its own, the list heading's New opens the launcher, and the quick switcher's
  `New session named` row for a typed name opens it with that name in its Name field, neither starting a session; from
  Help, Welcome opens with focus on Start a session and Escape closes it with focus back where it was before the click
  on ?, leaving the helm's legacy `welcome_seen` field alone; and on a session of its own running the spawning fake
  agent, a `farhelm spawn` from inside it waits on an approval card in the window, and the card's Allow ends the request
  and the spawned session's row appears in the window; on another, the card's "Always allow on <host> only" turns on the
  local host's session grant alone, and the next spawn starts its child without a card; on another, Deny on a spawn's
  card while the quick switcher is open ends the request, keeps the switcher open, and the agent is told the user
  declined, with no child started; and from a shell session of its own, an agent's `farhelm agent host add` card opens
  the Add host dialog with the agent's destination and alias, the dialog's Add ends the request and asks before setup
  even with setup's asking turned off, and Cancel there adds no host while the agent is told its request was accepted;
  and on a fake SSH host of its own, a host menu's Uninstall opens the helm's refusal of a host it cannot check, and
  once the scripted backend reports the unit file gone, the confirmation's Uninstall starts a run the row shows, after
  which the helm forgets the host and the Hosts panel shows the removal notice until its dismiss control hides it; and
  on a session of its own, a command launch asserted YOLO, the menu's Replace and Confirm replace bring up the YOLO
  question in its row, and "Replace as YOLO anyway" makes the helm list the title under a new id and not the old one,
  with the local host still asking before YOLO launches; and on a session of its own, the Keyboard shortcuts chord from
  its focused terminal opens the overview with focus on its Close, and Escape closes it with focus back on the terminal,
  which then echoes a typed line. For a plain command, Replace says "Start a fresh session". Replace with… opens the
  launcher in its Replace with mode and the header's Clone opens it with the session's title, Escape closing each with
  nothing started; and on a session of its own in a folder of its own, the order menu's Compact makes the helm store
  compact on and the row's last line, naming the folder, leave the window, and choosing it again stores it off and
  brings the line back; and on two sessions of its own, each row menu's Pin to top makes the helm list it pinned, the
  second below the first, the second's Move up lists it above the first, and each Unpin lists both unpinned again; and
  on a session of its own, a click on a row's actions button opens its menu and Escape returns focus where it was before
  the click, and then, on Linux only (a Mac click leaves the button unfocused), Up on the closed button opens its menu
  with focus on Delete, and Escape returns focus to the button; and on two sessions of its own, a line typed into one's
  terminal, a switch to the other and back, shows that line's echo replayed and a second typed line echoed live; and on
  a session of its own, the Larger terminal text chord makes the helm store a size one point larger and the program's
  `stty size` answer fewer columns and no more rows than before, and Smaller stores the starting size again; and on a
  session of its own, resting the pointer on its row's title shows the row's summary card, and moving it off the rows
  takes the card away; on a fake SSH host of its own whose scripted setup fails while Hosts is closed, the host's rail
  avatar is named with the setup or update warning until opening Hosts acknowledges it; and on another such host, the
  Hosts attention list above the sessions shows the failed setup's row ("Setup or update needs attention"), whose
  Details opens Hosts with that host's menu toggle focused, and the row is gone once Hosts closes again; and a right
  press on the local host's rail avatar opens its host menu without choosing the host, Escape returning focus where it
  was before the press, never to the avatar, and the rail's Expand control makes the helm store `host_rail_open` true
  and the window paint the expanded foot's Collapse label, and again stores false with the label gone; and on two
  sessions of its own, pinned through the helm, a drag of the second's grip onto the first's pin glyph makes the helm
  list the second above the first. On two other sessions, dragging a loose session by its grip to the other session's
  group header makes the helm list it in that group, still unpinned. Wherever closing something a click opened returns
  focus where it was before the click (R-DK175), a step expects the clicked button on Linux, whose click focuses it, and
  what held focus before the click on a Mac, whose click focuses no button. A failed run keeps its run directory under
  `/tmp` for its logs. An interrupted one (Ctrl-C, or SIGTERM from the recorder) still stops its app run. The recorder's
  `--termination-grace 30` leaves time for app cleanup. It has 49 steps (one skipped on Linux, and one skipped partway
  on a Mac). Earlier, 46 steps took 150 s on a build worker on 2026-11-15, and 43 took 305 s on a loaded machine that
  day, when the smoke still started and stopped a second app for one step (42 took 137 s on a build worker that day; 114
  s for 39, 98 s for 37 and 91 s for 34 steps earlier, 62 s for 24 steps on 2026-11-14; 4, 18 and 23 s with fewer
  steps), plus the app's start; it builds the app first unless given `--no-build`. Linux needs headless Mutter,
  `dbus-run-session` and Mesa's software renderer (`mutter`, `dbus-daemon`, `mesa-vulkan-drivers` and `libegl-mesa0`).
  macOS needs a logged-in GUI session of the same user. The x86_64 Linux release gate runs it after the desktop tests
  with `--kind release` and the shared release evidence root. The harness builds the debug app with the automation
  bridge, `farhelm`, `farhelm-fixtures` and `gpui-agent` in the same Cargo target directory. Run it when the app's
  session list, row menu, session header, Delete, Rename, Stop, Restart, Replace (its YOLO question included), Mark read
  and Mark unread, quick switcher, host rail (Add host among its entries, an avatar's setup or update warning, an
  avatar's menu and expansion) and its foot (Hosts, the Settings gear and the Expand control), the Hosts attention list,
  status segments, host menu, Remove host, host Update and host Uninstall, Help menu or Send feedback dialog, Welcome
  from Help, Trash button and dialog, Keyboard shortcuts overview, approval cards or their region, the helm's approval
  path, sidebar width or divider, terminal attach, replay, paste, text input, scrollback or text size, the order menu
  (Compact included), compact rows, pins and the order hold, the heading's New, the row's summary card, the bridge's
  wiring, the app's startup or `scripts/gui-agent.py` change.
- `python3 scripts/record-test-run.py --kind development --selection 'Linux app lifecycle' --concurrency 'one app run, launched again in order' --termination-grace 30 -- python3 -B scripts/gui-lifecycle.py`
  — the Linux desktop app's lifecycle end to end (`scripts/gui-lifecycle.py`), on headless Mutter through
  `scripts/gui-agent.py`'s run machinery with one seeded fake-agent session, relaunching the app on one state directory,
  in order: a fresh launch draws the session's row, its helm lists the local host connected and the session live, and a
  supervisor is recorded and running; a launch whose state directory is a plain file exits 1 with one plain
  `farhelm-desktop: ` line and no panic; a launch without `WAYLAND_DISPLAY` exits 1 with the Wayland refusal and creates
  no state directory; the window frame is saved while the app runs, at the window's size; a second launch on the same
  state directory, without `WAYLAND_DISPLAY`, exits 0 saying it asked the open app to come forward, and the open app
  logs the request with its activation token; a click on the Linux title bar's Close quits the app the orderly way,
  removes the second-launch socket and leaves the supervisor running; a relaunch reuses that supervisor (same pid and
  start time), lists the session again as live and has a new helm credential, the old one refused; after SIGKILL the
  supervisor survives and the stale socket refuses connections, and a relaunch reuses the supervisor, lists the session
  as live, answers at a live socket and echoes a line typed into the session's terminal; SIGTERM quits the way Close
  does, and a 900 by 650 frame saved then reopens the window at that size; the title bar's Maximize makes the app save
  the maximized state with that ordinary frame kept, after a quit by Close the relaunched window opens maximized, and
  quit again by SIGTERM it still saves maximized with that ordinary frame; and with the app quit, a launch from a copy
  of the program in the run, and one after that copy is replaced by a new file renamed over it, each stop the app's own
  supervisor the orderly way and start one running the new file, the session kept live and taking typing; and a launch
  from a copy in a folder whose name holds `:` exits 1 with the folder's refusal while the same supervisor stays
  recorded, running and accepting at its socket. The ordinary size is written between launches because the bridge cannot
  resize a window on headless Mutter. Linux only; needs what `gui-agent.py start` needs there; it builds the app first
  unless given `--no-build`. CI does not run it. Run it when the desktop app's startup, quit, second-launch forwarding,
  Wayland refusal, supervisor decisions or replacement, window frame saving or restoring, the Linux title bar's Close or
  Maximize, or `scripts/gui-agent.py` change.
- `sh -n scripts/install.sh && shellcheck scripts/install.sh scripts/test-install-sh.sh` — the curl-installer is POSIX
  `sh` run unread on a fresh machine (`curl | sh`), so a syntax slip or a shellcheck-catchable bug in it gets caught
  before the slower Rust-side asset-table parity test in `assets.rs` would notice. `test-install-sh.sh` is bash, not
  POSIX `sh` (it is never piped into a stranger's shell, so nothing forces the same portability constraint), which is
  why only `install.sh` goes through `sh -n`.
- `cargo build -p farhelm && bash scripts/test-install-sh.sh --farhelm target/debug/farhelm` — drives the macOS-only
  installer as a real child against a fixture HTTP server, using a Darwin/arm64 `uname` shim on Linux and BusyBox. The
  installer hands its locked work to the release's own `farhelm`, so every fake release's `farhelm` is a wrapper that
  runs this tree's real binary (required; CI builds it static with musl so the Alpine/BusyBox run can use it too).
  Covers fresh install, upgrade-floor refusal of legacy layouts with their files preserved and the dedicated status
  passed through the shell, updates side by side and interrupted updates finished by a Terminal run or an older app's
  updater (the write order stopped after each step is covered by the Rust module tests of
  `farhelm_supervisor::installation::install`), the forwarder, 404, checksums, malformed archives, version
  normalization, unreachable release and checksum URLs with and without curl settings, harmless curl warnings,
  unsupported login shells, missing prerequisites, exact closing messages, same-version refreshes, compatibility with
  older scripts and binaries that only use `install-result`, terminal styling/progress and plain redirected output, app
  layout and ownership/recovery. Linux refuses before downloading or writing; old releases (without app resources, or
  from before the side-by-side layout) refuse before anything changes. Nothing outside `~/.local/bin` and
  `~/Applications/Farhelm.app` changes, and no service manager runs. Every invocation uses `env -i` with an explicit
  environment, never the harness process's own. Refused `/latest` cases attribute requests by their scenario's origin
  path and report unexpected request lines, so delayed requests from another fixture cannot silently become this
  install's request count. The forwarder fixture checks custom callbacks for busy and successful version claims, and
  agent hooks when no version can be chosen or claimed. The suite parses the installed microphone usage description on
  fresh install and after updating an app without one. It checks the location advice on fresh installs, updates and
  successful older-installer handoffs. A failed handoff prints no success report, and even a broken pipe on the advice
  leaves the older installer's exit status intact.
- `python3 scripts/record-test-run.py --kind development --selection 'installed uninstall acceptance' --concurrency 'one fixture at a time' -- python3 scripts/test-uninstall.py --binary target/debug/farhelm --installer scripts/install.sh`
  — macOS-only, after building the CLI: runs the actual installer and installed uninstaller against private fixture
  homes and release archives. Covers updates, legacy upgrade-floor refusal with the old installation preserved,
  confirmation, dry-run preservation, foreign files, native bundles and uninstall through an indirect Terminal link.
  Other platforms report a skip; Linux no longer has end-to-end coverage of installer-made installations because the
  installer refuses Linux. The focused macOS CI job and release gate also run
  `cargo nextest run -p farhelm --bin farhelm -E 'test(uninstall::)'`, the version-lock, installation-lock and session
  keeper tests
  (`cargo nextest run -p farhelm-supervisor --lib -E 'test(/installation::|version_lock::|session_hold::/)'` and
  `cargo nextest run -p farhelm --test session_hold --test version_lock_forwarder`), each through the recorder with four
  slots. Both jobs also run the supervisor's process tracking and cleanup tests through the recorder
  (`cargo nextest run -p farhelm-supervisor --lib -E 'test(/^procs::|^service::sweep::/)'`), including the stop's check
  that a process has finished exiting. The release gate uses the same filter on the supervisor library in its shared
  build. Only the focused macOS CI job runs the desktop app's supervisor record and stop tests
  (`cargo nextest run -p farhelm-supervisor --lib -E 'test(managed_supervisor::)'`). The uninstall stop's own tests are
  part of `uninstall::` above. After the uninstall acceptance, the focused job runs a separate step even if the earlier
  steps failed, so a host failure cannot hide the uninstall result. It runs the terminal host's whole test suite,
  `cargo nextest run -p terminal-host`, the host's entry test in the CLI,
  `cargo nextest run -p farhelm --test terminal_host_entry`, the agent host's whole test suite and its entry test
  (`cargo nextest run -p agent-host` and `cargo nextest run -p farhelm --test agent_host_entry`), and the supervisor's
  spawning, its client, its host terminal runtime, discovery, the test-state cleanup and the command that stops a state
  directory's hosts (the `terminal host spawning, client, discovery and cleanup` selection above with
  `--test terminal_host_runtime` and `| binary(terminal_host_runtime)` added).
- `scripts/test-provision-centos.sh` — the x86_64 Linux release gate boots a systemd CentOS Stream 9 container and makes
  the helm provision it over ssh, which is the only coverage of a helm installing onto a distribution other than its
  own. Needs docker and `musl-tools`: the payload it pushes is the release's musl-static `farhelm`, because the
  workspace's glibc debug binary cannot exec on CentOS 9. A few minutes, most of it the musl build; the container image
  is cached after the first run. The musl build uses a checkout-local target, then the ELF check and the SSH fixture
  both use the run's staged payload. The script sets `FARHELM_TEST_BINARY` so the SSH test in `farhelm`'s
  `provisioning_real` uses that payload even though Cargo also builds a local binary. Only `--kind release` builds the
  whole workspace's tests for it, to reuse what the gate has built by then; other kinds build that one test binary.
- `bash -n scripts/devbuild-mac.sh && bash -n scripts/test-provision-centos.sh` and
  `shellcheck scripts/devbuild-mac.sh scripts/test-provision-centos.sh` — syntax and shell checks for the build scripts
  that add purpose-specific Rust targets. CentOS setup installs a missing checkout pin before querying targets on older
  Rustup. Devbuild accepts both Rustup display formats for the active toolchain and names it in the printed install
  commands. The helm's `devbuild_startup_only_seeds_an_unset_remote_update_choice` test drives the helm's startup with
  the devbuild flag set. It checks the saved opt-out and preservation of an explicit choice or a regular launch's
  default. Run when either script or its corresponding startup logic changes.
- `scripts/build-desktop-binary.sh --self-test` and `shellcheck scripts/build-desktop-binary.sh` — the build command of
  the release's desktop archive (`releasing/payloads.py`). The self-test is the script's whole validation and builds
  nothing: against stand-in files it stages a good binary with the icon, and refuses a binary without `install.sh`'s
  marker, one carrying the test-automation bridge, one whose `--licenses` fails or prints other notices, notices whose
  first line is empty, an `install.sh` or a bridge protocol source in which it cannot find its text, and a build without
  `FARHELM_RELEASE_BUILD`. Run it when the script or `install.sh`'s marker line changes; seconds, no network. It is bash
  3.2-safe, so it also runs under macOS's `/bin/bash`.
- `dprint check`
- `python3 -B scripts/test-record-test-run.py` and `python3 -B deflake/test-deflake.py` cover the recorder and deflake
  tooling, including state-root ownership, sweep base ancestry and retention of a nested run after outer temporary
  directory cleanup. Changes to the deflake driver also run `deflake/EVAL.md`.
- `python3 -B scripts/test-summarize-test-runs.py` and `python3 -B scripts/test-test-run-summary.py` cover evidence
  accounting, including CLI ledger selection, separate class and cause counts and retaining valid runs when a ledger is
  unavailable. Run them when the summary command or its classifiers change.
- `python3 scripts/check-agents-md.py` and `python3 scripts/check-agents-md.py --self-test` — keeps the agent
  instructions loadable: the root `AGENTS.md` within the 28 KiB budget (Codex injects only its first 32 KiB and drops
  the rest silently) and ending with its truncation sentinel, every path an instruction file names and every
  `` `file`, "Heading" `` citation resolvable (including mixed-case specification filenames), every `.agents/` file
  reachable from the root, and no inventoried `CLAUDE.md` or `CLAUDE.local.md` (either disables default native
  `AGENTS.md` loading). Queued plans and historical records get warnings for unresolved citations. The checker also
  recognizes unambiguous path suffixes, labels and opening words there. In new work use the full repository path and
  exact heading. For a rule cite its ID. When quoting prose, introduce the quote with words like “the sentence starting
  with” so it can't be mistaken for a heading. Resolve warnings your draft introduces before submitting it. Run it
  whenever an instruction file changes or a Markdown heading is renamed or a file moved; the self-test when the script
  changes. Seconds, no network. CI runs it in the dprint job, which, unlike the formatting job, also runs for docs-only
  changes.
- `python3 -B scripts/spec-for check` — the structural checks of the module spec tree, on the checkout as it stands:
  module and manifest shape, claims that name tracked files (or, for a test fixture or asset set, a directory that holds
  no module, spec file or Rust source) and give each file one owner unless every claimer, a directory claim above it
  included, declares the sharing, every file in a `mixed` directory claimed, every `implements` or `implements_rules`
  entry, dependency and rule-ID citation resolving, explicit file and rule pairs in current rules and source comments
  naming the rule's defining file, dependencies that respect the tree's visibility, every product part implemented,
  summaries and detail sections matching one to one with unique IDs, every `enforced_by` target and every path a spec
  file names existing, byte budgets and summary caps held or carrying a recorded allowance and no allowance that waives
  nothing, shared contracts at their participants' nearest common module, every bullet of the root `AGENTS.md`
  "Instructions by path" list parsing, and no citation of the old root specs outside the material allowed to keep one.
  While a plan is queued, its report and the executor's blocked questions can cite rules its PRs introduce. The checker
  still checks the goal and answers. It checks those questions and the report when the plan leaves the queue, except for
  IDs still cited in another queued question. Those get checked when the last such question leaves the queue. History
  words in current rules, code citing a part's rules that its module does not declare, a repository file a rule names
  whose own routing does not list that rule, Rust code using a module its owner does not declare as a dependency, and
  old-citation allowlist entries whose line no longer exists are warnings (`--warnings` prints them) for the
  spec-compliance review, never failures. Seconds, no network, nothing compiled. It is a gate, not a judgment call: run
  it before creating or updating a PR that edits a spec file or manifest, adds, moves or deletes a file, or adds or
  changes a rule-ID citation, and in every landing round after the careful rebase (`plans/.agents/landing.md`, "A
  landing round", step 4). CI runs it in the dprint job with the self-test below.
- `python3 -B scripts/test-spec-for.py` — the self-test of `scripts/spec-for`, the routing tool of the module spec tree
  (each module's contract and internals files, the product parts of the root contract, the shared contracts): the spec
  file grammar, ownership by directory, claims and mixed directories, the resolution order and its two tiers, compact
  rule listings from exact test paths in `enforced_by`, base-and-head resolution in throwaway git repositories
  (including a base with no module specs), routing the retired root specs, `--part`, `--map`, `--old` (citations,
  obligations split across rules, rules' current files, and the reverse lookup by rule ID), sharding a must-read set too
  large for one reviewer (`--shard`, `--shard-target`), `new-id`, every structural check `spec-for check` runs and its
  `--warnings PATH` filter. Seconds, no network, nothing compiled. Run it when the script changes. The rule sets
  `scripts/spec-for` prints are the input of the spec-compliance review, whose charter is
  `.agents/spec-compliance-review.md`.
- `cd website && bun install --frozen-lockfile && bun run build` — the docs website (Astro + Starlight) must build; this
  is what catches a page with missing frontmatter, a sidebar slug that names no page, or a broken internal link or
  anchor. Bun is the package manager the Vercel project is configured with, so the lockfile is `bun.lock`; commit it
  with any dependency change. Vercel itself never builds on a push; see `.agents/vercel.md`. The build itself runs under
  Node (the `astro` binary's shebang), and Astro refuses Node older than 22.12; the CI job pins Node for that reason.
- `node --test website/scripts/release-notes.test.mjs` — after installing website dependencies, checks the release-notes
  generator's app feed for the version floor, draft exclusion, styled highlights, folded counts and screenshot links.
  The website build also checks the generated page against the checked-in changelog. Run both on generator changes. CI's
  website job runs this test after the website build.
- `python3 -B releasing/test-payloads.py` checks release packaging, missing files and the CLI release mark.
- `python3 -B releasing/test-candidate.py` checks release prerequisites, announcements, retries, handoff IDs and skip
  detection. Push the plain commit to `rehearsal/candidate/<unique id>` to exercise the parallel read-only gate
  separately.
- `python3 -B releasing/test-publication.py` checks exact release inventory, metadata, tag binding and publication
  arguments, listing retries, public download hashes, checksum artifact and validated release ID in the readiness
  script.
- `python3 scripts/install-pinned-cargo-deny.py`, then `<printed directory>/cargo-deny --locked check licenses sources`
  from the checkout root — the dependency policy in `deny.toml`: every crate in the graph (every workspace feature and
  dev-dependencies included) has a license expression its allowlist satisfies, so no GPL, AGPL or LGPL-only crate gets
  in, and every crate comes from crates.io, never a git repository or another registry. It reads crates' declared
  licenses only; files a crate bundles under other terms need their own look. CI's `deny` job runs the same command with
  the directory on PATH. Seconds plus `cargo metadata`'s first download of the crates, nothing compiled. Run it when a
  manifest, `Cargo.lock` or `deny.toml` changes. The advisories and bans checks are deliberately not part of it
  (`deny.toml`'s header says why), so do not run a bare `cargo deny check` as this gate.
- `python3 -B scripts/dependency-notices.py --check` and `python3 -B scripts/test-dependency-notices.py` — the
  dependency license notices `farhelm licenses` prints (`crates/farhelm/notices/dependencies.txt`; the maintainer
  decided on 2026-11-13 that every shipped binary carries them) still match the locked graph: the pinned cargo-about
  (installed by `scripts/install-pinned-cargo-about.py`) runs offline for `farhelm` and `farhelm-desktop` over every
  release target, and any difference from the committed file fails, naming `python3 scripts/dependency-notices.py` as
  the regenerate command. It also fails when an MIT, BSD, ISC, Zlib or NCSA text has no real copyright line (cargo-about
  silently prints the SPDX template, `<year> <copyright holders>`, when it cannot match a crate's own file;
  `about.toml`'s `clarify` entries and `upstream.toml`'s checked-in upstream texts cover those crates, and
  `upstream.toml` acknowledges the few whose upstream publishes no copyright line; its `[[extra]]` entries add notices
  for code a crate compiles in under a license it does not declare, such as FreeType's FTL credit in `freetype-sys`),
  and when an `upstream.toml` entry no longer matches the graph. The self-test covers the merge, filter, render, check
  and copyright-guard logic offline, and that `about.toml`'s targets and the script's binaries match
  `releasing/payloads.py`. About 45 seconds and three minutes of CPU per run (measured 2026-11-13 on an 8-core worker:
  one cargo-about run per binary, each capped at four threads through `RAYON_NUM_THREADS`), plus one
  `cargo fetch --locked`, nothing compiled. CI's `deny` job runs both, ungated, whenever CI runs. Locally and in a
  landing step, run the check gated,
  `python3 -B scripts/dependency-notices.py --check --only-if-inputs-changed-since origin/main`, which skips cargo-about
  unless `Cargo.lock`, a `Cargo.toml`, the packager, the Rust archive inventory, `deny.toml` or a file under
  `crates/farhelm/notices/` changed; and on a machine shared with other agents, run generation and the full check on a
  separate build worker where one is available, not alongside their builds.
- `python3 -B scripts/test-install-pinned-nextest.py`, `python3 -B scripts/test-install-pinned-cargo-deny.py` and
  `python3 -B scripts/test-install-pinned-cargo-about.py` — the installers that put the pinned nextest, cargo-deny and
  cargo-about binaries in place for the release build jobs, CI's `deny` job and local runs, and the checksum
  verification and atomic publication they share (`scripts/pinned_tool.py`): archive and executable digests, archive
  shape (a sole executable, or for cargo-deny an executable at a named path among plain files), cache reuse, curl's size
  limit, each tool's platform mapping. Run them when an installer, the shared module or a pins file changes; seconds, no
  network.
- `scripts/publish-docs-shots.sh --self-test` — the docs screenshot publisher's whole validation: against a bare
  repository standing in for GitHub, it checks that refused publishes push nothing, that only `refs/docs-assets/keep` is
  ever created (never a branch), that a snapshot holds exactly the shots the docs pages reference, that partial,
  incomplete, or since-modified captures are refused, that the manifest records the capture's main commit, and that a
  snapshot stays until six weeks after it was replaced (the one main pins, always). Run it, with `shellcheck`, when the
  script changes; seconds, no network, needs ImageMagick's `convert`.
- `scripts/publish-readme-hero.sh --self-test` — the README hero publisher's whole validation: against a bare repository
  standing in for GitHub, it checks that a text file, an undersized PNG, a website page without its markers, and a
  scenario the loader cannot read or whose viewport is not a size are each refused before anything is pushed, that only
  `refs/heads/readme-assets` is ever created and always holds a single root commit, that both pages' image URLs are
  rewritten to the pushed commit together or not at all, that a dry run touches nothing, and that reading the scenario
  through the loader leaves no bytecode in `scripts/`. Run it, with `shellcheck`, when the script or
  `scripts/scenario_json5.py` changes; seconds, no network, needs ImageMagick's `convert` and `identify`.
- `shellcheck scripts/readme-screenshot.sh scripts/docs-screenshots.sh scripts/readme-video.sh` and `bash -n` on each
  capture command that changes. To exercise the README hero's Mac transport itself, run
  `scripts/readme-screenshot.sh --mac <destination>` on the test Mac.
- `python3 -I scripts/test-scenario-json5.py` — the docs-media scenario loader (`scripts/scenario_json5.py`), which
  reads the subset of JSON5 the three `scenario.json5` files under `docs/` use: each of them parses into its viewport,
  hosts and sessions; line comments, unquoted keys and trailing commas are translated without touching strings holding
  `//`, `,]` or `a:`; single-quoted strings, block comments, bare words, hex numbers, JSON5-only escapes and line
  continuations, a lone comma in empty brackets, a comment between a key and its colon, `NaN` and `Infinity`, and
  duplicate keys are refused, with the file and its own line where the decoder gives one. Run it when the loader or a
  scenario file changes; seconds, no network.
- `bash scripts/test-plans-watch.sh` — drives the plans monitor's watcher (`scripts/plans-watch.sh`) against a strict
  stub `gh` that runs the watcher's own `jq` filter over GitHub-shaped tree listings: change detection, baselines read
  from a commit, the wake check that keeps claims from waking idle executors and the role it is passed (`executor`,
  `lander`, or the landing monitor's mid-round `lander-blocks`), the idle cap, retried and persistent failures, recovery
  from malformed responses, truncated responses, hung requests, argument errors, and prompt exit on SIGTERM without
  leaving children behind. Run it, with `shellcheck` on both scripts, when either changes; under a minute, no network,
  needs `jq`.
- `python3 scripts/test-plans-queue.py` — the plans queue script (`scripts/plans-queue.py`), which is the lock that
  keeps concurrent plan executors off each other's plans: its line grammar, every state transition and refusal, the
  invariants between a state and its files, the rules a planning PR must keep, the wake check for each role (the landing
  monitor's mid-round role waking for new blocks only), the claim check (exact slug and claim id, and an unreadable line
  as an error, not a lost claim), overdue pass counts, expedited claims and reservations, `status`'s flags and that it
  reads no logs and judges no claim by its age, and the compare-and-swap loop against an in-memory GitHub that injects
  racing writers and lost responses. One case runs the real `dprint` when it is on PATH, which downloads dprint's
  plugins if its cache is cold. Run it when the script changes; seconds, no other network. Changes to queue line or
  section parsing also run the TODO picker and landing Python tests below.
- `python3 -B scripts/plans-landing/test-landing.py`, `deno check scripts/plans-landing/idle-watch.ts`,
  `deno test -A scripts/plans-landing/idle-watch.ts` and `shellcheck scripts/plans-landing/notify.sh` — the landing
  monitor's round tooling (`scripts/plans-landing/README.md`): importing the landing tool with postponed dataclass
  annotations (check the Python command on 3.14 when changing its loader), the log edits a resume relies on (Status and
  entry sharing one stamp, a stopped monitor's Status refused, the claim line replaced once or refused), the monitor log
  and round files living in the agent records' `landing` and `round/<n>` records, round-end reservations, the records
  pushes before each GitHub-changing step and a failed push stopping the command before it (against an injected stand-in
  for `cargo xtask records` and the queue script, never the real tool), the round files and their `r<n> started` and
  `r<n> ended` log entries in the shape the plan-status skill parses, reading the claim check before every push and
  merge (only this landing claim passes, and a failed check stops the landing), the landing notes' placeholder and
  line-length rules, the review page's escaping, overview table, decision callouts, effort grouping after TODO removal,
  settled efforts without pickers, the consequences shown for each offered choice and for leaving it blank, the
  council's opinion staying apart from the decisions, approval card badges matching their submitted actions, and the
  plan picker's council-following choices appearing only when an available opinion exists, the idle watcher's slow-mode
  timing after an error (`--interval 1800 --max-wait 3600`, then back to the default cap), and its reading of
  `queue status` (between rounds, and in its mid-round `--blocks-only` mode, blocks alone) and of the origin remote.
  `land` runs with real jj and git against a local origin and a stand-in for GitHub's PRs: commit messages, main moving
  during the landing, a released claim, conflicts, extra commits, and running it again after a failure. The other jj and
  gh sequences are exercised only by real landings. Run them when those files change; a minute or two, no network beyond
  Deno's first fetch of its `jsr:` imports.
- `python3 scripts/record-test-run.py --kind development --selection 'xtask records tool' --concurrency 'cargo test default threads' -- cargo test --manifest-path xtask/Cargo.toml --target-dir target/xtask`
  — the agent records tool behind `cargo xtask records` (`xtask/`, its own workspace; `.agents/agent-records.md`): unit
  tests of the config, record names, push permissions, command line, git environment, git version floor, push-retry
  classification and backoff, retries of server errors (bounded, never for a refusal), mint-response parsing, the
  settings file (defaults, overrides, `all`, keys from a newer version, wrong types), and the `Host:` trailer
  (tailscale's status output, the characters allowed, the lookup's timeout), and integration tests that run the built
  tool against local bare repos with fake checkouts and a config passed with `--config` (first clone, slot detection
  from a subdirectory, absent checkouts, config and name errors, permission refusals, pushes carrying only the named
  records, nothing to push, the slot stamp, the `Host:` trailer from a stand-in `tailscale` (present with a usable name
  and login, absent when tailscale is missing, fails, hangs or prints junk, looked up once per push), two slots
  interleaving and three pushing at once without force, same-slot serialization held by the clone's lock, remote changes
  merged around local edits, stale edits from an ended claim set aside, an accepted push the client saw fail healing on
  the next call, one server error during a push or a token mint ridden out, overlaps in a pushed record refused, late
  edits staying local, errors naming no remote URL, an older git refused before any token or clone, symbolically linked
  record directories (from the remote and made locally) refused, the token only in the child environment and on the wire
  as a Bearer header, `settings` set from a checkout that is no slot and read per slot, two settings changes racing, a
  wait ending when the pause does or after an hour of failed looks in a row, a broken settings file or a deleted `main`
  refused, a settings change with a lost answer not repeated over a newer one, and `backup` against a fake HTTP server
  refusing a rewritten history and reporting a local ref lock failure as a failed fetch). Run it from the checkout root
  when anything under `xtask/` or `.cargo/config.toml` changes, with
  `cargo fmt --manifest-path xtask/Cargo.toml -- --check` and
  `cargo clippy --manifest-path xtask/Cargo.toml --target-dir target/xtask --all-targets -- -D warnings` (the root
  workspace's fmt and clippy runs do not reach `xtask/`); under 10 seconds after a 30-second first build, no
  credentials, no network beyond 127.0.0.1. Artifacts itself (its `stale ref` and busy answers to concurrent pushes, and
  that a write token can force-push) was checked by hand against throwaway repositories, not by these tests. CI does not
  run it.
- `python3 -B scripts/test-records-git-credential.py` — the attended clones' credential helper
  (`scripts/records-git-credential.py`), run as a child process: the Basic-auth answer strips `?expires=`, nothing is
  offered over plain HTTP or to any host but an Artifacts one, `store` and `erase` leave the token file alone, failures
  print no password, and a clone made with the exact command `.agents/agent-records.md` documents gets the token from it
  through real `git credential fill`. Seconds, no network. Run it when the helper changes.
- `python3 -B scripts/todo-picker.py check` checks assignments and effort links against the queue and reports.
  `python3 scripts/test-todo-picker.py` tests effort discovery, provenance, stale assignments, TODO extraction and the
  legacy standalone checklist (`scripts/todo-picker.py`): how TODO.md buckets and entries are read, that entries with a
  plan are left out, that a summaries file written against an older TODO.md is refused, and that summaries are escaped
  into the page. Run it and `python3 -B scripts/plans-landing/test-landing.py` when the picker changes. The latter
  checks how review and batch approval use effort links. Seconds, no network.
- `python3 -B scripts/test-capture-agent-screens.py` — the fixture scrubber's replacement and refusal of private IPv4
  and IPv6 proxy URLs, including authorities with multiple `@` signs, punctuation and adjacent prose. Public links still
  pass. Stand-ins also exercise the resolved executable, cleanup after startup metadata fails, shutdown after control
  socket creation fails and retaining the run directory until stop is confirmed. Run it when the scrubber or its host
  backend changes. Seconds, no network or vendor turns. A drive-failure stand-in verifies that both harnesses' frames
  are kept. Publication stand-ins check rollback after a failed write and recovery after an interrupted pair swap. The
  recorded agent screen fixtures selection independently checks the Rust guard.
- `python3 -B scripts/test-run-harness-drift.py` — isolated proof dispatch, mixed-option refusal, exit status and
  cancellation, the drift runner's build and category discovery, default base selection, refusal when any named harness
  has no matching case, removal of inherited `BROWSER` and session markers, timeouts, verdicts and evidence against
  stand-ins, including cancellation without a failing drift verdict. A Grok case needs a leading 2.x version in the
  final probe before the runner starts it. The tests also check the once-per-binary upgrade step
  (`scripts/harness_upgrades.py`), including one result per CLI shared by the terminal and direct integrations for Codex
  and Antigravity, recipes for exactly the harnesses registered across all categories, versions around each updater,
  stdin closed, the fallback installer only after a failed updater, HTTPS throughout the download, and a failed upgrade
  failing the run; and each updater's transient user scope against stand-ins whose workers detach with `setsid` (a
  worker that finishes after the updater exits waited for, one still running at the deadline or behind an overrunning
  updater stopped with it, SIGTERM stopping the scope before the cancellation ends the run, a signal as the updater
  starts, no user manager failing without running anything, a scope that cannot be confirmed stopped ending the run).
  The scope tests and the stand-in updater tests (versions around each updater, stdin closed, installer order) need a
  systemd user manager and print `SKIPPED` without one, which is missing coverage. Run it when the runner or upgrade
  recipes change. Seconds and zero vendor turns. The non-ignored e2e tests in `real_agent_capture::drift::tests` check
  the reply and recall lines, fresh accepted hook evidence, matching resume arguments, captured conversation selectors,
  and cleanup after a panicking check without starting a vendor CLI. The base module checks that only offered terminal
  agents have live profiles. The `acp_base` guard checks coverage of directly integrated agents across `acp_base`,
  `claude_direct` and `codex_direct`. The `codex_direct` tests also check that the trust evidence predates thread
  creation and that Restart names the original root. The `claude_direct` tests check that only a resume of the original
  conversation counts as Restart and that an unmet prerequisite, but not an unusable SDK or CLI, leaves the case without
  a verdict. The supervisor's status-line fixtures still exercise retired agents' permission warnings. Tests in
  `real_agent_capture::drift::private_config::tests` check the private copy of a vendor's configuration (hook files and
  the directories above them private, everything else linked, rewritten files copied back only over an unchanged
  original, unconfirmed teardown skips write-back, and a failed replacement leaves later copies eligible but fails the
  case) and guard that every agent with global hook files has a drift profile and hook paths that copy can hold. The
  `browser_opener` tests check harness coverage, URL matching and independence from an inherited `BROWSER`. The
  `credential_delivery` tests check endpoint coverage, clean-shell isolation and the local HTTP capture stub. The
  `wrapper_prefix` tests check coverage of tracked terminal agents, the full start and resume commands behind the
  wrapper and OMP's single `env` with both assignments. The `declared_command` tests check the same agent coverage,
  command validation, the `{conversation}` slot and private configuration paths. Run them with
  `cargo nextest run -p farhelm --test e2e -E 'test(/^real_agent_capture::drift::/)'` when the drift test or persistent
  hook setup changes.
- `node --test crates/farhelm-supervisor/src/direct_agent/claude-v1.test.mjs crates/farhelm-supervisor/src/direct_agent/claude-v2.test.mjs crates/farhelm-supervisor/src/direct_agent/claude-v3.test.mjs crates/farhelm-supervisor/src/direct_agent/claude-v4.test.mjs crates/farhelm-supervisor/src/direct_agent/claude-v5.test.mjs`
  checks the Claude adapter with a fake SDK. Run it when the adapter changes. No Claude installation, SDK download or
  sign-in is needed.
- `python3 -B scripts/claude-host-proof/run.py --driver` runs the Rust Claude driver through supervisor replacement,
  denial after reconnect, approval, multi-select, two interrupts and both literal `/clear` and explicit Clear between
  cold Restarts. It checks Compact, passive context estimates and continued conversation before and after Clear. A
  separate SDK control requires the result to identify a synthetic prompt. The driver reconnects during Clear with
  background work running. Same isolation as the host proof below, plus a pinned Node download. Requires separate
  opt-in. Run only through this wrapper. `scripts/claude-host-proof/macos.ts` runs the same driver on a disposable Apple
  silicon Mac. See the README beside it.
- `python3 -B scripts/run-harness-drift.py --claude-host-proof` exercises one pending Write across host client
  replacement. It checks trust and executable refusals before loading the SDK. Direct controls check a policy denial
  without a callback. Opt in separately. Requires Linux x86_64, rootless Podman, Python 3.11+, Rust and setup access to
  npm and the pinned Ubuntu image. The recorder captures both peers in a network-disabled container. No login or paid
  prompts. `--scripted-only` uses a local Deno 2.x and no SDK for recovery, eviction, bounds and helper death. Use the
  separate `python3 -B scripts/claude-host-proof/run.py --scripted-only --ssh-localhost` only on a disposable Linux
  worker with self-SSH to test client replacement across logout. Run
  `deno check --no-config --no-lock --no-npm --cached-only scripts/claude-host-proof/*.ts` after fixture changes. See
  `scripts/claude-host-proof/README.md` for limits.
- `python3 -B scripts/run-harness-drift.py` — manual, opt-in Linux checks. The default `base` category checks agent
  launch flags, conversation reports and Restart for terminal agents. Repeat `--category` to select several or pass
  `--category all`, optionally filtered by `--harness`. It upgrades each selected CLI once (`--no-upgrade` skips that).
  Tracked agents spend two real vendor turns to check recall across Restart and verify a fresh accepted hook report. The
  runner records each case it starts and reports PASSED, COULD NOT RUN or FAILED. The `grok` cases exercise Grok Build
  2.x and report COULD NOT RUN without a verified 2.x version. See `docs/harness-drift-tests.md` for credentials, and
  for the private copy of the vendor configuration that Grok's and Antigravity's cases set their hooks up in. The
  ignored cases stay out of default nextest, deflake, CI and release gates.
- `python3 -B scripts/run-harness-drift.py --no-upgrade --category wrapper_prefix` — check conversation capture and
  Restart through `env` and `bash -c` for all eight tracked terminal agents. Each case spends two vendor turns.
- `python3 -B scripts/run-harness-drift.py --no-upgrade --category declared_command` — check explicit start and resume
  commands, placeholder expansion and conversation recall. Each tracked terminal agent spends two vendor turns.
- `python3 -B scripts/run-harness-drift.py --no-upgrade --category codex_direct` — check workspace trust before thread
  creation, steering during a command and recall after Restart in Codex (Farhelm). Spends two real vendor turns using
  the existing sign-in. The harness name is `codex_direct`.
- `python3 -B scripts/run-harness-drift.py --no-upgrade --category claude_direct` — check through a private helm that
  Claude (Farhelm) refuses Start and Restart while folder trust is off, that project hooks run only once it is on, and
  recall after Restart. Spends two real vendor turns using the existing sign-in. Needs Linux x86-64, Node.js 20 or later
  and a global install of the Claude Agent SDK. The harness name is `claude_direct`.
- `python3 -B scripts/run-harness-drift.py --no-upgrade --category acp_base` — check the installed Antigravity (Farhelm)
  handshake and recall across Restart. Spends two real vendor turns using the existing login. The harness name is
  `antigravity_acp`.
- `python3 -B scripts/run-harness-drift.py --no-upgrade --category acp_mid_turn_prompt` — two YOLO sessions with two
  prompts each. Checks the first prompt's wire reply, a background command surviving into the next turn and cancellation
  stopping it. The non-ignored guard checks coverage against the supervisor's mid-turn capability.
- `python3 -B scripts/run-harness-drift.py --no-upgrade --category browser_opener` — check how the installed Codex and
  Claude Code pass their login URLs to the remote browser opener. The cases use private homes and stop before sign-in.
  No vendor turns.
- `python3 -B scripts/run-harness-drift.py --no-upgrade --category credential_delivery` — check that the installed
  Claude Code and Codex CLIs send custom-endpoint requests to a local HTTP server with the expected `Authorization`
  header (tokenized and tokenless). The cases use fresh private homes and need no login or vendor turns.
- `python3 -B scripts/run-harness-drift.py --category model_selection` — verify the agents' model selection against the
  current launcher catalog, after the same upgrade as the base category (`--no-upgrade` only to reproduce a result on
  the installed versions). Goose, Pi and OMP also check that an active model is shown when they start without a model or
  provider flag. Their named OpenRouter cases require OpenRouter credentials.
- `deno test -A scripts/serve-page.ts` — the legacy standalone static server (agent pages use the `interactive-artifact`
  skill): that it answers with `Cache-Control: no-store` and moves past a taken port. Run it, with `deno check` on the
  same file, when the script changes; seconds. Needs Deno, and fetches `jsr:@std/http` the first time.
- `deno test -A scripts/product-council.ts` — the product council's script: that a member's reply counts only when it
  answers every question in full, how it compares answers, what a debating member is shown, and which decision records
  it refuses. Run it, with `deno check` on the same file, when the script changes; seconds, no model runs. It does not
  launch or resume members. `scripts/product-council.ts check` validates the records in `product-council/decisions/`;
  run it when one is added or changed.
- `deno check scripts/plans-landing/cross-review.ts` and `deno test -A scripts/plans-landing/cross-review.ts`
  (cross-plan hunk inventory, shared paths and rules, stale and partial coverage). Run when the script changes.
- `deno check scripts/spec-review-cost.ts` and `deno test -A scripts/spec-review-cost.ts` (review accounting, cache
  reads, context resets, repeated tool output, incomplete evidence and overlapping reviewers, with no live agents). Run
  when the script changes.
- `deno test -A scripts/trailing-review.ts` — the trailing review's script: its scope rules, that a grouping covers
  every in-scope change exactly once, and its edits to the queue index, the checkpoint and the history. Run it, with
  `deno check` on the same file, when the script changes; seconds, no reviewers. It does not run `start`, `turn` or
  `publish` end to end.
- `deno test -A scripts/tensorlake/sandbox-tests.ts`, `deno test -A scripts/tensorlake/rust-tests.ts`,
  `deno check scripts/tensorlake/rust-tests.ts` and
  `shellcheck scripts/tensorlake/bootstrap.sh scripts/tensorlake/run-rust-shard.sh` — the Tensorlake harness's own
  checks (the Rust runner and its template builder): snapshot listing, archive configuration retaining the scoped
  prebuilt-Podman setup, and a local CLI stand-in for empty partitions, failed verdicts and evidence-preserving cleanup.
  Run them, with `deno check`, when the harness changes; seconds, no sandbox. Using the harness itself is described in
  `.agents/tensorlake.md`.
- `deno check scripts/boat/boat-tests.ts`, `deno test -A scripts/boat/boat-tests.ts` and
  `shellcheck scripts/boat/sandbox/*.sh` — the boat harness's own checks (its leases and `exec`, the GPUI goldens'
  command, the Rust shard, GPUI and docs screenshot runners, and the pool in `scripts/boat/pool.ts`, whose tests run
  through the import): when a lease holds its members, when release and `down` may delete them and what they then
  report, which members a renewal covers, lease durations, which members a lease prefers, member locks refusing a second
  holder, what the warm-tree sync (`sandbox/sync-tree.sh`, run locally against temporary directories) keeps, replaces
  and deletes, the shard configuration dropping only the local fixture build and keeping the scoped Podman setup, how an
  exec's output frames are read (an exec without its exit frame is never trusted, nor taken for a success) and how
  `boat new`'s are (a line that is not JSON hides no sandbox id), that a goldens run points the runner at the pictures
  it was sent, is silent about the boat's Mesa only when it is this machine's version, and names the pictures it brought
  back rather than the boat's paths, how a docs run's pages spread over its members with the same page's shots kept
  together, when a malformed count (a docs member limit, `--budget`, `--count` or `--shards`) is refused, which old
  outputs a selected docs run clears, the default sandbox name prefix, when a target directory outside the checkout is
  linked to the sandbox tree's `target/` (and which checkout and target paths are refused), and that a `--reuse-stage`
  rerun only reuses a tree its own checkout staged. Run them when the harness changes (seconds, no sandbox; needs rsync
  and git). Using the harness itself is described in `.agents/boat.md`.
- `shellcheck -x scripts/test-worker/test-worker.sh scripts/test-worker/remote/*.sh` and
  `python3 -m py_compile scripts/test-worker/lock-output.py scripts/test-worker/remote/prune.py scripts/test-worker/remote/run-workload.py scripts/test-worker/test-test-worker.py`
  — the SSH test worker harness's own checks (the driver, the worker's bootstrap, runners, lock and stop, and the sync's
  prune). Run them when the harness changes. Seconds, no worker. Run
  `python3 -B scripts/test-worker/test-test-worker.py` through the recorder on Linux to drive the real driver against
  the local SSH stand-in. It checks that a busy tree keeps the admitted run's bytes, the run survives a client
  disconnect, incremental mtimes survive, bootstrap and execution exclude each other, a second checkout's run is refused
  while one is running (even when its controller was killed), a run reclaims an idle checkout's build output when the
  disk is short, evidence belongs to one invocation even through Stop, delayed collection returns the workload's exit
  status, and pruning spares staging under an active lease. Its disk guard tests run the runners' `keep_disk_free`
  against stand-in `df`, `du` and `cargo`: a checkout within its budget and with room is left alone; one over budget or
  short of room loses its incremental caches before anything else and all of its build output (the vendored crates'
  included) only when that is not enough, never sources and without cargo; idle checkouts' output goes before this
  checkout's own, least recently used first and only as much as needed, never a locked checkout's; a disk others fill
  stops the run only after that; and a failed `df` removes nothing. The fixture allows the full Stop grace period, so it
  takes about a minute. Using the harness is described in `.agents/test-worker.md`.
- `python3 scripts/record-test-run.py --kind development --selection 'portable brick-test harness' --concurrency 'one unittest process' -- python3 -B -m unittest discover -s releasing/mac-vm-test -p 'test_*.py' -v`
  — validates owned Tart lifecycle, parallel boot and shutdown, per-guest inference forwarding, signed-out Codex
  configuration and relay teardown, quiet inventory checks, ASIF startup probe ordering, signed-input planning, shared
  guest update selection, Rust/Python upgrade-floor agreement and fixed-floor baseline selection, guest execution, model
  selection shared with Farhelm-launched Codex sessions, native-runtime attestation, fixed command operations, durable
  handoffs, compiled checkpoint contracts, fresh-versus-update installer entrypoints, fixed command-only execution and
  provenance, bounded pre-action provider recovery within the effective checkpoint budget with retained failures and no
  uncertain-action replay, bounded read-only readiness deferrals and evidence-checked retries of legacy pre-action
  sampling failures, retained unavailable-fixture retries excluding product failures and feedback, retryable P0 outcomes
  that preserve independent and legacy skips, structured native actions, native restart readiness after manual
  installation, the updater's full install message for the candidate, a new app process when switching update sources,
  durable completed-update evidence without transient progress images, exact native update-channel readouts without
  mandatory tooltip images, normal Finder readiness with verified menu dismissal, conditional product confirmations,
  terminal-host-only old-session survival and Restart, automatic remote upgrade with continuity bound to the
  pre-relaunch receipt, attempt-local exports on deferral, and reopen continuity bound to a witnessed quit and fresh app
  process across guest, import and saved verdict checks, remote menu Remove/re-add and Uninstall sequencing, independent
  resource-preservation/removal receipts, restart process handoffs, calibrated window gesture traces, bonus ordering
  with gestures after independent coverage, failure gates and evidence import with fictional fixtures, including the
  P0/P1/P2 tier order, scoped signed-announcement launch and cleanup of a prepared untested Mac pair after scope
  narrows, announcement publication absence independent of feedback, chain fences with recorded skips and stop scopes,
  independent P0 pairs, the three-stable historical upgrade cap, a prerelease plan without an updater pair, stable
  discovery failure, explicit scope restoration with feedback consent, refusal to continue runs planned under the
  earlier layout, and remote launcher visibility guidance. Formal Skydive tests cover restored guest windows, Uninstall
  notice guidance, absolute guest helper paths, operator window limits, foreground owner handoff, progress reports,
  settled window samples at every marker, historical selection, disk reservations, supervision intervals, supervised
  headless startup, parallel guest downloads, host timing, assignment counts by scope and release kind, old and new
  session identities, retained evidence, consent, interrupted imports, owner loss and the cleanup fence while a reply is
  outstanding. The operator trial tests use fictional guests to check bounded sampling, redaction, whole-pair
  assignments, ordered guest commands, one consolidated reply, independent results, failed exports and retained disks.
  Use a substrate that permits process-group inspection. Linux continuity cases skip on macOS. These tests prove harness
  contracts, not native GUI behavior or a release pass. Actual native fixture probes and release checks retain their own
  private evidence. The guest-only Swift geometry helper needs separate SDK type-check and read-only runtime validation
  in an owned disposable guest; the portable suite does not exercise that OS API. It also checks retained permission
  blocks and failure claims, release of fixtures with intact scoped evidence, a seeded Linux menu-test baseline, and
  Skydive reconnect guidance during automatic Linux updates. Formal panel tests cover assignment binding, explicit
  fallback, interruption and trigger counts. Assignment tests check deliberate center presses on the command and
  recovery buttons. Monitor tests check that warming the panel's Swift imports starts no UI and stops with the monitor.
  On macOS type-check each guest Swift file separately with `swiftc -typecheck` and run
  `/usr/bin/swift -D CHECK_INPUT releasing/mac-vm-test/skydive_control.swift` through the recorder. The latter exercises
  click ordering and distinguishes filtered clicks from stale events without opening a window. Only a supervised guest
  run can verify focus behavior. Native bridge tests check MCP metadata and input responses through both the Restart
  click and its native rebind. Guest-native tests exercise a completed HTTPS fallback and a fresh Finder preflight after
  an older executor rejected that fallback. The failed claim and evidence remain part of the verdict. The window tests
  check Finder reuse and rebinding, attempt-local geometry and a single evidence-checked retry after a stationary drag
  and two-window Finder ambiguity. They check native image and gesture provenance, measured zoom failures even on
  blocked runs, and the final panel and Terminal instructions for checking one missed double-click in Finder. Historical
  upgrade tests check that the report retains a bounded app and supervisor diagnosis after a timeout.
- `python3 releasing/check-changelog.py format` and `python3 releasing/check-changelog.py --self-test` — the changelog
  layout lint the release gate runs on every tag, and the checker's own fixtures (format variants, including v0.40.0's
  one-time notes policy section, the optional `General release commentary` category at the top of modern sections, the
  folded full list's PR coverage and the headline format for new finalized highlights, synthetic git histories for the
  fragment sweep and for reading landed plans’ release notes). Run the lint when the changelog or fragments change.
- `python3 releasing/finalize-release-notes.py --self-test` — the body swap that replaces a stable release's draft notes
  on its GitHub release with the approved text, against bodies with download tables, and the refusals that need no
  repository or release. Run it when that script or the checker's parser changes; seconds, no network.
- `python3 releasing/notes-review-page.py --self-test` — the legacy standalone notes page (stable releases use the
  `interactive-artifact` skill): entry ids, attribute escaping, HTTP(S)/relative-only link targets and PR links; under
  node, it checks that the copied feedback block carries each note and a regenerated page drops notes typed on its
  previous revision. Without node it says `SKIPPED` for the page script part. Run it when that script changes; seconds,
  no network.
- `bash -n releasing/notify.sh` and `shellcheck releasing/notify.sh` — the urgent notification a release sends whenever
  it starts waiting on the maintainer (`releasing/AGENTS.md`, "Notifying the maintainer"). The send itself is not
  exercised: it would reach the maintainer at the highest priority. Run them when the script changes; seconds, no
  network.

This inventory names the relevant local checks. The CI workflow (`ci.yml`) covers formatter, Clippy, the desktop app's
lints, the OMP reporter asset scenarios, the website build and its feedback endpoint tests, installer validation, the
dependency license and source policy, release script validation, and the agent-instructions check. The x86_64 Linux
release test job limits Cargo to three compilers and runs the workspace Rust tests, the GPUI end-to-end smoke and CentOS
provisioning. Both it and the macOS desktop test job run the desktop app's and GPUI crates' tests. The macOS CLI test
job and the focused macOS CI job both run the supervisor's process tracking and cleanup tests. If either workflow
changes, update this list in the same change.

The CI workflow runs ONLY on demand: it has no push or pull-request trigger (removed 2026-09-12), so neither a PR, a
`gh pr ready`, nor a merge to main starts a run. The release build gate is the validation that decides whether a build
ships; the local checks above are what validates a change before it lands. The focused headless macOS uninstall suite
runs with `gh workflow run ci.yml --ref <branch> -f suite=uninstall-macos`. `gh workflow run ci.yml --ref <branch>` runs
the whole baseline for any ref when a hosted verdict is wanted. PRs are still opened as drafts and marked ready when the
user asks to publish them, or as part of landing them, never on the agent's own initiative.

The RELEASE workflow is not on that list: it runs on tag pushes only, and carries its own gate, which is not something
to run locally. `releasing/.agents/workflow.md` describes it, the parts of it that CAN be checked locally (the changelog
checks above among them), and the unsigned-release recovery procedure.
