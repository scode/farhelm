# Run all tests and fix

NOTE: This is not a finishing gate and not something to start on your own initiative. It is what an explicit "run all
tests and fix" request means: local checks (including live agent drift), one deflake sweep for the runtime batteries,
then the release gate in GitHub, with straightforward fixes validated and landed along the way. Expect it to take
several hours, most of it the sweep.

The point is to find, before a release is cut, what the release process would otherwise find: deterministic failures
that crept in because no ordinary gate runs a suite, and failures that only happen on GitHub's runners. It was first
done by hand on 2026-10-09, and that run found one of each: a browser test (from the since-removed browser suite) whose
cleanup broke when hosts started refusing more than eight concurrent session operations (#1740), and clippy failing in
CI because CI's floating Rust stable had moved to 1.99 while the local machine was on 1.98.1 (#1742).

## Reading list

Before starting, read these in full, and again after any compaction or resume:

- this file
- `deflake/AGENTS.md` (the sweep's protocol, which this flow runs and whose flake record it uses)
- `.agents/validation.md` (the check inventory step 2 is defined against)
- `.agents/test-evidence.md` (the recorder and retained runs)
- `.agents/machine.md` (scratch environments, `CARGO_TARGET_DIR`, what stays where it goes)
- `docs/test-sleep-check.md` (the sleep checker's isolated interpreter)
- `docs/harness-drift-tests.md` (the live agent suite and its prerequisites)

> NOTE: In an unattended run (plan executor, landing monitor, delegate), an instruction here to ask, confirm with, or
> propose to the maintainer follows `AGENTS.md`, "Unattended runs".

## Ground rules

- Nothing runs twice locally. The deflake sweep owns the routine runtime batteries. The tooling checks and live agent
  suite below have their own commands. Do not "warm up" by running a battery the sweep will run anyway.
- Fix what is straightforward, on one linear jjstack stack, one draft PR per fix, with the per-PR gates from
  `AGENTS.md`, "Tests and validation", and `.agents/validation.md`. Straightforward means a clear cause and a small,
  low-risk fix inside the existing design: a test that assumes an old limit, a lint, a renamed symbol. Anything that
  grows scope, adds complexity, or needs a design or product decision is not fixed here: record it where the deflake
  protocol says (a `TODO.md` bucket, with the evidence) and list it in the final report for the maintainer to decide.
- Act on failures as they arrive: investigate and make reasonable fixes proactively, without waiting for the sweep or
  the whole flow to finish, or for another request from the maintainer. During the sweep, defer only runtime validation
  that would compete with its timing-sensitive phases, as step 3 describes; that is not a reason to postpone the fix.
- Flakes are recorded, not chased: the deflake protocol's record (a `TODO.md` Deflake entry, a dated `FLAKES.md` entry
  and a `deflake/known-flakes.txt` line), one PR per flake, no narrow-test ladder.
- Land each straightforward fix as soon as its relevant validation and review pass, using normal jjstack landing. Do not
  wait for the sweep or the hosted rehearsal to finish when the fix already has adequate evidence. This flow authorizes
  marking ready and merging its fix and record PRs by default; no separate landing request is needed. Record-only PRs
  are ready once their document checks pass. A fix that needs a design decision, adds non-trivial complexity, or expands
  scope stays unimplemented and recorded for the maintainer, as above. Do not turn an uncertain fix into a merge merely
  to clear a failure.
- Keep ready, independent fixes below unfinished fixes in the linear stack so unrelated work cannot delay their landing.
  Reorder only when the changes are independent, preserving their diffs and validation coverage; an unready prerequisite
  still blocks its dependents.
- Keep a working log from the start in the records, at `farhelm/flows/run-all-tests/<checkout>/log.md` in the checkout's
  attended clone, where a compacted session can find it again (a scratch directory can be lost track of). Record in it
  this flow's name, the reading list above, and your scratch directory (`/tmp/farhelm-tmp/<id>/`, per `AGENTS.md`,
  "Agent scratch space"); then every check with its result and recorder run id, the sweep's run id and events, every
  decision and why, PRs, and GitHub run URLs. Name its path in the final report. The log is what lets the maintainer ask
  afterwards what ran and what failed, including after a context compaction. Before creating or writing it, read
  `.agents/agent-records.md`, "Attended flows' logs", which says how to set up the clone, when to push, and what to do
  when either fails.
- The machine is shared. Do not run `rustup update` (other agents share the default toolchain), and leave the live
  install alone as `AGENTS.md`, "The live install is off-limits", requires.

## 1. Start

Start on a clean working copy of the latest `main` (`jj git fetch`, then a new change on `main@origin`). Prepare the
pinned nextest once (`python3 scripts/install-pinned-nextest.py`); fix verification later needs it. Make sure the
machine has the distribution's tmux installed: the one test that starts a real tmux server (a user's own tmux under a
session's scope) prints `SKIPPED` without it, which loses its coverage, so the sweep's preparation stops at its tmux
check when there is none.

Check that no other deflake sweep holds the machine: `deflake/bin/deflake start` refuses while another daemon lives, but
finding out now avoids running static checks under someone else's sweep. If another checkout's sweep is running, tell
the user. When that sweep is on the same `main` commit, offer to use its results (its run directory under
`/tmp/farhelm-tmp/deflake/runs/` has `status.json` and `events/`) instead of waiting for the lock; its own session
records its flakes. Coordinate with that session before fixing a failure it reported, so the two of you do not open
duplicate PRs.

## 2. Static and tooling checks

Run these before the sweep: several of them compile, and the sweep's timing-sensitive tests assume a quiet machine. This
is the inventory in `.agents/validation.md` minus every battery the sweep runs, plus two checks the inventory does not
name (the CI job's Alpine/BusyBox installer run and the rehearsal generator's self-test). Recorder wrapping is optional
for static and tooling checks. Use the recorder for runtime test entries, including the ignored terminal emulator tests,
and record each result in the log. Rust commands use `rust-toolchain.toml`, the same pin CI and release builds use; no
second clippy run on floating stable is needed.

- `cargo fmt --all -- --check`
- `python -B scripts/check-test-sleeps.py`, with the isolated interpreter from `docs/test-sleep-check.md` (create its
  venv in your scratch directory)
- `cargo clippy --all-targets -- -D warnings` and `cargo clippy -p farhelm --bins -- -D warnings`
- `cargo clippy -p farhelm-desktop --all-targets -- -D warnings`, and the same with `--features agent`
- `python3 -B scripts/check-gui-lints.py` and `python3 -B scripts/test-check-gui-lints.py` (every GUI lint ban fires,
  only its owners switch one off, and no crate switches one off as a whole)
- `python3 -B scripts/check-crate-layering.py` and `python3 -B scripts/test-check-crate-layering.py` (the GUI crates
  never reach the helm, the helm and the supervisor never link each other, the shared crate and the host crates link no
  workspace crate)
- `sh -n scripts/install.sh && shellcheck scripts/install.sh scripts/test-install-sh.sh`
- `bash -n scripts/devbuild-mac.sh && bash -n scripts/test-provision-centos.sh`, and `shellcheck` on both scripts. The
  scripts handle an absent pin in the CentOS setup and multiline active-toolchain output in Mac devbuild. The workspace
  Rust selection covers the devbuild's remote-update startup preference. The CentOS script selects the SSH test in
  `farhelm`'s `provisioning_real` and supplies the musl binary via `FARHELM_TEST_BINARY`.
- `scripts/build-desktop-binary.sh --self-test` and `shellcheck scripts/build-desktop-binary.sh` (the desktop archive's
  build command; the self-test builds nothing)
- `bash -n scripts/build-podman-test-payloads.sh` and `shellcheck scripts/build-podman-test-payloads.sh` (the focused
  nextest producer with a checkout-local build). Its payload/install contract runs in the sweep's real Podman selection.
- The CI install-script job's Alpine/BusyBox run (the `docker run ... alpine:3` step in `.github/workflows/ci.yml`, with
  a static musl `farhelm` from `cargo build -p farhelm --target x86_64-unknown-linux-musl` passed as `--farhelm`; the
  sweep runs `test-install-sh.sh` only under the host's GNU userland). Both runs include the installer's scenario-scoped
  request counts and diagnostics for unexpected requests in refused `/latest` cases, plus legacy upgrade-floor refusal,
  dedicated status propagation, preservation of the old app and command files, and a start witness for custom report
  forwarding after the version claim succeeds. Both check the microphone usage description and location advice on fresh
  install and update. They also check the advice after an older installer succeeds and verify its exit status survives a
  failed handoff or a broken pipe. Both cover unreachable release and checksum URLs, harmless curl warnings and the
  closing note for unsupported login shells. Both check the original update marker and the closing message when the
  previous version is missing or malformed.
- `dprint check`
- `python3 -B deflake/test-deflake.py` (deflake tooling, including state-root ownership and sweep base ancestry). The
  recorder's own tests are listed below.
- `python3 scripts/check-agents-md.py` and `python3 scripts/check-agents-md.py --self-test` (includes both Claude
  instruction-file names in the repository inventory, mixed-case specification pointers and the distinction between
  exact instruction citations and shorthand in plans and historical records)
- `python3 -B scripts/spec-for check` (the module spec tree's structural checks, including explicit file and rule pairs
  in current rules and source comments) and `python3 -B scripts/test-spec-for.py` (routing, including rules found by
  test path, and structural checks including citations in questions and reports when plans land out of order)
- `cd website && bun install --frozen-lockfile && bun run build`, and `cd website/feedback-tests && node --test`
- `node --test website/scripts/release-notes.test.mjs` after installing website dependencies
- `python3 scripts/install-pinned-cargo-deny.py`, then `<printed directory>/cargo-deny --locked check licenses sources`
  (the dependency license and source policy in `deny.toml`)
- `python3 -B scripts/dependency-notices.py --check` and `python3 -B scripts/test-dependency-notices.py` (the generated
  dependency license notices are current)
- `python3 releasing/check-changelog.py format` and `python3 releasing/check-changelog.py --self-test` (release-note
  format, including the v0.40.0 policy section, optional `General release commentary`, folded PR coverage and headlines
  in finalized highlights, and fragment and announcement checks)
- `python3 -B releasing/test-payloads.py`
- `python3 -B releasing/test-candidate.py` checks release prerequisites, announcements, retries, handoff IDs and skip
  detection. Push the plain commit to `rehearsal/candidate/<unique id>` to exercise the parallel read-only gate
  separately.
- `python3 releasing/finalize-release-notes.py --self-test`
- `python3 releasing/notes-review-page.py --self-test` (legacy standalone page; includes link attribute escaping and
  HTTP(S)/relative-only targets)
- `python3 -B releasing/test-publication.py` checks the GitHub writer, listing retries, public hashes, checksum artifact
  and release ID in the readiness script offline.
- `scripts/publish-docs-shots.sh --self-test`
- `scripts/publish-readme-hero.sh --self-test` and `shellcheck scripts/publish-readme-hero.sh`, and
  `python3 -I scripts/test-scenario-json5.py` (the scenario loader the hero publisher reads its size through)
- `shellcheck scripts/readme-screenshot.sh scripts/docs-screenshots.sh scripts/readme-video.sh` and `bash -n` on each
  capture command
- `bash scripts/test-plans-watch.sh` and `python3 scripts/test-plans-queue.py` (including expedited admission), with
  `shellcheck` over `scripts/plans-watch.sh`, `scripts/test-plans-watch.sh` and `scripts/publish-docs-shots.sh`
- `python3 -B scripts/plans-landing/test-landing.py`, `deno check` and `deno test -A` on
  `scripts/plans-landing/idle-watch.ts`, and `shellcheck scripts/plans-landing/notify.sh` (the landing monitor's round
  tooling, including the Python module import, round safeguards, priority reservations, review page approval cards and
  optional effort questions with consequences)
- `python3 scripts/record-test-run.py --kind development --selection 'xtask records tool' --concurrency 'cargo test default threads' -- cargo test --manifest-path xtask/Cargo.toml --target-dir target/xtask`,
  with `cargo fmt --manifest-path xtask/Cargo.toml -- --check` and
  `cargo clippy --manifest-path xtask/Cargo.toml --target-dir target/xtask --all-targets -- -D warnings` (the agent
  records tool, its own workspace that the root fmt and clippy runs do not reach), and
  `python3 -B scripts/test-records-git-credential.py` (the attended clones' credential helper)
- `python3 -B scripts/todo-picker.py check` and `python3 scripts/test-todo-picker.py` (TODO assignments, provenance,
  effort discovery, extraction and legacy standalone checklist). Queue grammar changes also need these picker tests, and
  queue grammar or picker changes need the landing Python tests for effort review and approval.
- `python3 -B scripts/test-capture-agent-screens.py` (fixture URL privacy, terminal host ownership and cleanup when the
  control socket cannot be created, frame retention on drive failure, and rollback and recovery after a partial pair
  swap, using stand-ins with zero vendor turns)
- `python3 -B scripts/test-run-harness-drift.py` (runner stand-ins verify isolated proof dispatch, mixed-option refusal,
  exit status and cancellation, category selection, refusal of unmatched named harnesses, removal of inherited `BROWSER`
  and session markers, Grok Build's 2.x prerequisite, upgrade recipes matching the live cases, one upgrade per binary
  across both Codex and both Antigravity integrations, HTTPS installer downloads, timeouts, cancellation and verdict
  retention without vendor turns, and each updater's transient user scope stopping detached workers. The upgrade tests
  need a systemd user manager and print `SKIPPED` without one.)
- `deno test -A scripts/serve-page.ts` (legacy standalone server; agent pages use the `interactive-artifact` skill)
- `deno check scripts/plans-landing/cross-review.ts` and `deno test -A scripts/plans-landing/cross-review.ts`
  (cross-plan hunk inventory, shared paths and rules, stale and partial coverage). Run when the script changes.
- `node --test crates/farhelm-supervisor/src/direct_agent/claude-v1.test.mjs crates/farhelm-supervisor/src/direct_agent/claude-v2.test.mjs crates/farhelm-supervisor/src/direct_agent/claude-v3.test.mjs crates/farhelm-supervisor/src/direct_agent/claude-v4.test.mjs crates/farhelm-supervisor/src/direct_agent/claude-v5.test.mjs`
  (Claude adapter with a fake SDK, no vendor turns)
- `deno check --no-config --no-lock --no-npm --cached-only scripts/claude-host-proof/*.ts` (types of the isolated Claude
  host fixture, without running it. The experiment itself stays out of this sweep.)
- `deno check scripts/spec-review-cost.ts` and `deno test -A scripts/spec-review-cost.ts` (review accounting, cache
  reads, context resets, repeated tool output, incomplete evidence and overlapping reviewers, with no live agents). Run
  when the script changes.
- `deno check scripts/trailing-review.ts` and `deno test -A scripts/trailing-review.ts` (the trailing review's script:
  scope rules, group coverage, and its edits to the queue index, checkpoint and history)
- `deno test -A scripts/tensorlake/sandbox-tests.ts`, `deno test -A scripts/tensorlake/rust-tests.ts`,
  `deno check scripts/tensorlake/rust-tests.ts` and
  `shellcheck scripts/tensorlake/bootstrap.sh scripts/tensorlake/run-rust-shard.sh` (the Tensorlake harness's own
  checks, including snapshot listing, the archive configuration preserving scoped Podman payload setup, and a local CLI
  stand-in for shard verdicts and retained evidence). Run the harness only on the maintainer's request, per
  `.agents/tensorlake.md`.
- `deno check scripts/boat/boat-tests.ts`, `deno test -A scripts/boat/boat-tests.ts` and
  `shellcheck scripts/boat/sandbox/*.sh` (the boat harness's own checks, including `scripts/boat/pool.ts`'s through the
  import: lease, renew, release and `down` decisions and what they report, reading `boat new`'s output, member locks,
  the goldens command, its renderer version note and its publish advice, the warm-tree sync, the shard configuration
  preserving the scoped Podman payload setup while removing the local fixture build, grouping docs shot selectors by
  page, rejecting malformed counts (docs member limits, `--budget`, `--count`, `--shards`), clearing only the selected
  docs outputs, linking a target directory outside the checkout to the sandbox tree's `target/`, and reusing only a
  stage its own checkout made). Run the harness only on the maintainer's request, per `.agents/boat.md`.
- `shellcheck -x scripts/test-worker/test-worker.sh scripts/test-worker/remote/*.sh` and
  `python3 -m py_compile scripts/test-worker/lock-output.py scripts/test-worker/remote/prune.py scripts/test-worker/remote/run-workload.py scripts/test-worker/test-test-worker.py`
  (the SSH test worker harness's checks, including the evidence-copy driver). On Linux, run
  `python3 -B scripts/test-worker/test-test-worker.py` through the recorder for local stand-in coverage of staging,
  bootstrap, detachment, evidence ownership and collected exit status. Use the worker only on the maintainer's request,
  per `.agents/test-worker.md`.
- `python3 scripts/test-record-test-run.py` and `python3 scripts/test-test-run-traces.py` (the runtime recorder,
  including nested failure evidence, and trace tooling)
- `python3 -B scripts/test-summarize-test-runs.py` and `python3 -B scripts/test-test-run-summary.py` (ledger selection,
  flake counts and partial run discovery)
- `python3 -B scripts/test-install-pinned-nextest.py`, `python3 -B scripts/test-install-pinned-cargo-deny.py` and
  `python3 -B scripts/test-install-pinned-cargo-about.py`
- The vendored terminal crates' three recorded test commands from `.agents/validation.md` (`vendor/vte`,
  `vendor/alacritty_terminal`, and both together in `vendor/pair-tests`), which the sweep's workspace batteries never
  reach
- The vendored GPUI core's recorded native-key, driver record, hitbox occlusion, accessibility press, interrupted press,
  motion preference, activation token, mixed-font ellipsis and right-to-left wrap tests from `.agents/validation.md`
  (`vendor/gpui`), which the workspace batteries never reach either
- The vendored Linux tree's recorded Wayland clipboard, native key, drop position and click timing tests from
  `.agents/validation.md` (`gpui_platform_linux`, not a workspace member either)
- The GPUI app's screenshot goldens from `.agents/validation.md` (`scripts/check-gui-goldens.py`), ignored in the
  workspace batteries because they need the software renderer the script selects, and needing read access to the storage
  repository that holds their references (or a fetched copy in `FARHELM_GOLDENS_DIR`). The development profile optimizes
  their PNG, rendering and UI dependencies, so the first build with that profile can take longer. This sweep uses the
  full comparison and the runner's default of four processes (capped at available CPUs). When the maintainer gave the
  sweep boats, run them there (`.agents/boat.md`, "GPUI goldens on a boat"). While iterating on a particular view, use
  `--scene PATTERN` (repeatable). `--jobs 1` runs only one renderer process.
- `python3 -B scripts/test-check-gui-goldens.py` (private comparison outputs, the update lock, focused update isolation,
  render completeness and cancellation against a stand-in, the render deadline and the partial output of a timed-out or
  stopped render, missing and failed appearances on the changes page with or without differences, and the page's native
  review requests. The GUI unit tests cover the native highlight and resize calculations, and the render budget that
  fails a scene whose fixture redraws forever.)
- `python3 -B scripts/gui-goldens.py --self-test` (fetching and publishing the golden references)
- `python3 -B scripts/test-gui-agent.py` (including shared launch program wrappers, both Codex wire names, refusal of
  Cursor and old Grok in staged history, both Claude wire names and the Node wrapper, startup dialog override, bounded
  automatic parking report and retained rejection frames), and one end-to-end run of the GPUI app harness from
  `.agents/validation.md` (`scripts/gui-agent.py <run dir> start`, a `snapshot` and a `screenshot`, then `stop`), which
  needs `mutter` and lavapipe
- `python3 -B scripts/test-gui-screenshot-batch.py` (the screenshot batch page and manifest-derived golden sections)
- `python3 -B scripts/test-docs-shots.py` (repeatable page and shot selection, draft output boundaries, frozen release
  shots and launcher recapture controls, crop geometry, and cleanup after a release shot's steps fail against a stand-in
  harness); one live `scripts/docs-screenshots.sh --local` run on Linux, checking the images at 2x and the full capture
  record
- The recorded demo-video checks from `.agents/validation.md`: recorder unit tests, the capture-build overlay test, and
  a live `scripts/readme-video.sh` run on Linux with its marked stills checked.
- `python3 -B scripts/test-gui-e2e-smoke.py` (the end-to-end smoke's check that every step is in its `Smoke` class,
  under a number and a name no other step uses)
- The GPUI app's end-to-end smoke test from `.agents/validation.md` (`scripts/gui-e2e-smoke.py`, through the recorder),
  which checks the Replace menu heading for a plain command, the row's "Replace as YOLO anyway" answer, text input in
  the focused terminal, Stop confirmation for a working agent without tabs, the feedback contact reuse choice, opening
  Welcome from Help, Escape focus return, reordering pins and moving an unpinned session into a group by its grip. It
  needs what the harness's end-to-end run needs.
- The Linux app's lifecycle check from `.agents/validation.md` (`scripts/gui-lifecycle.py`, through the recorder), which
  needs the same
- The terminal emulator's ignored tests from `.agents/validation.md`, in release: the snapshot spike's full round-trip
  configuration, the review's short scripts and hostile blobs, and the per-terminal memory measurement (on Linux), whose
  assertions fail when an emulator exceeds the crate's stated budget; the workspace batteries skip ignored tests
- The snapshot encoder benchmark from `.agents/validation.md`, in release, recording machine load and its five-sample
  medians and spreads for typical, true-color and image-like output. It asserts fixture shape and repeated bytes, not
  speed; the workspace batteries skip this ignored measurement too.
- The transcript benchmarks from `.agents/validation.md`, in release. They assert that each conversation is what it is
  meant to be, not a speed; the workspace batteries skip these ignored measurements too.
- The long comparison of a transcript drawn whole with one that leaves rows out, from `.agents/validation.md`, in
  release. The workspace batteries skip it and run its short version.
- The recorded portable brick-test helper suite from `.agents/validation.md`, including parallel boot and shutdown,
  per-guest inference forwarding, signed-out Codex configuration and relay teardown, quiet inventory checks, ASIF
  startup probe ordering, Skydive historical selection, disk reservations and headless peers, operator window limits,
  foreground owner handoff, progress reports, host and supervision timing, concurrent release input downloads,
  native-runtime and Codex model selection, shared guest update selection, manual restart readiness and automatic remote
  upgrade continuity, with process-group inspection available; this exercises Rust/Python upgrade-floor agreement,
  fixed-floor baseline selection, compiled task contracts, fixed operations, fresh-versus-update installer entrypoints,
  fixed command-only execution and provenance, bounded pre-action provider recovery with checkpoint floors,
  attempt-local continuity exports on deferral, same-attempt quit and launch evidence for reopen continuity, bounded
  read-only readiness deferrals and evidence-checked retries of legacy pre-action sampling failures, retained
  unavailable-fixture retries excluding product failures and feedback, retryable P0 outcomes that preserve independent
  and legacy skips, structured native actions, restart handoff failures, rejection of skipped installs and unchanged app
  processes when switching update sources, durable update evidence, exact native update-channel readouts, normal Finder
  readiness, conditional product confirmations, remote menu Remove/re-add and Uninstall with independent effect
  receipts, old-session survival and Restart onto a new terminal host, calibrated window gesture traces, settled Skydive
  samples at every marker, bonus ordering with gestures after independent coverage, RC and dev discovery skip
  continuation, stable discovery failure, consent-checked scope restoration, signed-announcement launch isolation and
  missing-feed reporting, remote launcher visibility, retained permission blocks and scoped cleanup evidence, including
  cleanup of the prepared untested remote Mac pair after stopping at P0. The same suite checks restored guest windows,
  Uninstall notice guidance, absolute guest helper paths and formal Skydive assignment counts across scopes and
  releases, evidence and feedback gates, owner loss, interrupted collection, cleanup refusal during an assignment and
  the separate operator trial with fictional guests, including bounded monitoring, redaction, whole-pair assignments,
  ordered guest commands, consolidated replies, failed exports and retained disks. The guest-only Swift helper
  separately needs SDK type-check and read-only runtime validation in an owned disposable guest. None establishes live
  release product checks. Report platform skips. Check Skydive reconnect guidance during automatic Linux updates with
  the same suite. Include the panel tests for assignment binding, explicit fallback, center press instructions,
  interruption and trigger counts, monitor tests for warming Swift imports without UI, and the macOS Swift type checks
  and recorded `CHECK_INPUT` test for click rejection from the validation inventory. Check MCP metadata and client input
  responses through both the Restart click and its native rebind. Include completed HTTPS fallback and the one-time
  Finder preflight retry with retained failure evidence. Check Finder reuse and rebinding, independent frame histories
  and the duplicate-window retry. Include zoom verdicts on incomplete runs and the final Finder prompt in both the panel
  and Terminal. Verify the saved report explains historical upgrade timeouts without exposing guest output.
- Terminal host and agent host coverage and mutation testing from `.agents/validation.md`
  (`cargo +nightly llvm-cov -p terminal-host --branch -- --test-threads=1`, and
  `RUST_TEST_THREADS=1 cargo mutants -p terminal-host` run the contained way that entry gives; the same with
  `-p agent-host`, whose mutation run also takes `MemoryMax=8G`, `TasksMax=512`, `OOMPolicy=continue` and the
  `libc::kill` exclusion that entry names, checked against `cargo mutants -p agent-host --list` first; all on one test
  thread, since neither crate's fixtures support parallel libtest threads), compared with the baseline in each crate's
  `TESTING.md`: a drop in line coverage below 95% or a new surviving mutant is a finding.

Deliberately not here: everything the sweep runs (workspace nextest including the e2e suite, desktop nextest, both
doctest runs, the OMP reporter's JS harness, `test-install-sh.sh`, CentOS provisioning), the GPUI host text tests on a
Mac from `.agents/validation.md` (CoreText shaping, which a Linux machine cannot run; the rehearsal's macOS leg runs
them in step 4 with the rest of the GUI crates' and the desktop app's tests), and the macOS-only uninstall acceptance
(the rehearsal's macOS leg runs it in step 4 too, including legacy upgrade-floor refusal with the old installation
preserved and uninstall through an indirect Terminal link). The focused macOS CI job's terminal host step (the host
crate, its entry test in the CLI, the agent host crate and its entry test, and the supervisor's spawning, its client,
its host terminal runtime, discovery, the test-state cleanup and the stop command) runs only with
`gh workflow run ci.yml --ref <branch> -f suite=uninstall-macos`; its Linux side is part of the sweep's workspace
nextest. The same goes for that job's desktop supervisor record and stop tests (`managed_supervisor::`). Both the
focused job and the rehearsal's macOS leg run the supervisor's process tracking and cleanup tests (`procs::` and
`service::sweep::`) through the recorder, including the stop's process-exit check. The focused job also checks the
updater's installed, symlinked and moved app cases on macOS. The sweep and rehearsal already include those tests in
desktop nextest.

The workspace nextest selection includes `scoped_podman` lifecycle coverage with a real systemd user manager and fake
Podman and conmon. Read any `SKIPPED` output as missing scope coverage. The ignored `scoped_podman_real` test runs when
explicitly selected on Linux with rootless Podman, systemd user scopes and static BusyBox. It uses its own Podman store
and requires no base image or payload.

The workspace nextest selection includes historical `containerized_sessions` compatibility and the real Linux
`podman_environments` managed-checkout and lifecycle fixture. It covers credential delivery and ordinary tab, file,
transfer and TCP-relay protocols with a stand-in agent. Its ignored SSH acceptance variant runs only when explicitly
selected on a preconfigured owned localhost SSH substrate. Historical coverage uses stored rows without creating a
container or image and keeps them readable with Delete only. Real coverage requires rootless Podman at least 4.9.3,
cgroup v2, the systemd cgroup manager, a usable user manager and engine events, plus the cached exact production Ubuntu
base `docker.io/library/ubuntu@sha256:fe81560990fae86dc4743202b2cb4d3df98d0bcf949173cecef15ce1127ef852`. The fixture
requires that image to be present before it starts. The production recipe then uses network apt and official agent
installers, and the managed checkout clones a public GitHub repository. Its focused nextest setup automatically builds
the matching static native-musl CLI payload once per selected suite, using `musl-tools`, `file` and binutils. It exposes
the staged path only to that module, which reserves four slots and has a 40-minute nextest limit. An explicit
`FARHELM_HELM_PAYLOAD_DIR` override is kept through the recorder by name. Automatic setup supplies the payload variable
by default. Tensorlake Rust packs stage matching payloads locally and pass the private staged path through the worker
recorder. Cargo is unavailable on clones. An intentional opt-out uses `FARHELM_TEST_SKIP_PODMAN=1` retained through the
recorder's `--keep-farhelm-env FARHELM_TEST_SKIP_PODMAN` option. Setup then skips the payload build. Read and report
explicit SKIPPED output as missing real-environment coverage and exclude it from runtime pass evidence.
`.agents/validation.md` gives focused selections.

A failure here is fixed or recorded per the ground rules before going on. Static fixes can be verified at once by
rerunning the check.

### Real agent drift

The isolated Claude host experiment has its own opt-in. Leave it out of this sweep. With separate authorization run
`python3 -B scripts/run-harness-drift.py --claude-host-proof` on Linux x86_64 with Python 3.11+, rootless Podman and
setup access to npm and the pinned Ubuntu image. It checks fixture trust before importing the SDK. Direct controls check
a policy denial without a callback. The scripted recovery, journal loss, input limits and helper death tests also run
with `--scripted-only` and Deno 2.x. Use `python3 -B scripts/claude-host-proof/run.py --scripted-only --ssh-localhost`
only for logout and adoption on a disposable Linux worker with self-SSH.

Also excluded from this sweep is `python3 -B scripts/claude-host-proof/run.py --driver`. It requires separate opt-in,
the same Linux isolation and a pinned Node download. It exercises the supervisor and Rust driver across replacement,
denial after reconnect, approval, multi-select, interruption and both literal `/clear` and explicit Clear between cold
Restarts. It checks Compact, passive context estimates and continued conversation before and after Clear. It also checks
synthetic prompt attribution in a separate SDK control and reconnect during Clear with a running background command.
Never run the ignored test directly.

The `acp_mid_turn_prompt` category uses two Antigravity (Farhelm) YOLO sessions with two prompts each. It checks that a
background command survives the second prompt and that cancelling the new turn stops it.

Run `python3 -B scripts/run-harness-drift.py --category all` on Linux as part of this explicitly requested flow, before
the sweep. That selects every drift category, including `model_selection`, `acp_base`, `claude_direct`, `codex_direct`,
`browser_opener` and `credential_delivery`. The latter two run in private homes with no login or vendor turns
(`browser_opener` checks Codex and Claude Code login URLs; `credential_delivery` checks custom-endpoint auth headers
against a local HTTP server). The bare command runs only the terminal agents' `base` cases. Antigravity (Farhelm) checks
the handshake, a real turn and Restart. Codex (Farhelm) checks trust before thread creation, steering and recall across
Restart in two turns. Claude (Farhelm) checks through a private helm that Start and Restart are refused while folder
trust is off, and recall across Restart once it is on, in two turns. It reports COULD NOT RUN without a global install
of the Claude Agent SDK; don't install one to get past that. The direct and terminal integrations share one update per
CLI (`agy`, `claude` or `codex`). The runner upgrades each CLI to its vendor's latest release before running the cases
(`docs/harness-drift-tests.md`, "Upgrading the agents first"). The `base`, `wrapper_prefix` and `declared_command` cases
each spend two turns per tracked terminal agent to check Restart. Record PASSED, COULD NOT RUN and FAILED separately
with the version each ran against and the recorder run IDs, and report any UPGRADE FAILED line. Grok cases require Grok
Build 2.x. If the version probe can't confirm that, they report COULD NOT RUN without a recorder run ID. Leave the
channel alone. Missing credentials leave coverage unknown for that agent; never sign in to get past them, and never
write an agent's real hook files (the cases set hooks up in a private copy of its configuration). A FAILED case is
handled like any other failure under the ground rules: fixed when the fix is straightforward, otherwise recorded in
`TODO.md` with its evidence (it is drift in a vendor's CLI, not a flake), and either way it does not hold back the sweep
or the release gate. Keep going through the rest of this flow and preserve the evidence for any failures.

## 3. Deflake sweep

Run one sweep with `deflake/AGENTS.md`'s waiting, classification and event-handling protocol, including its rule that
you take no turn until `wait` returns. Its outstanding PRs stay on the same linear stack as the fixes from step 2. This
parent flow's eager-landing policy overrides the standalone deflake flow's prohibition on marking ready or merging those
PRs. Handle and acknowledge an event in the same turn, including any landing for which the evidence is ready.

A fix for a deterministic failure needs a runtime check of its own (usually the failing test, through the recorder).
Running it in the middle of the sweep competes with the sweep for the machine; prefer to run it once the sweep is past
its timing-sensitive phases (the nextest phases come first) or after it finishes, and do not count the sweep's own
pre-fix result as evidence for the fix. A fix waiting for that required check is not ready to land; once the check
passes, land it without waiting for unrelated work.

## 4. Release gate and CI in GitHub

The x86_64 Linux job limits Cargo to three compilers and runs the release gate on `boat-xlarge`. The ARM64 Linux build
runs on Ubicloud. Check the runner labels in the rehearsal jobs when changing providers.

The gate includes the full farhelm integration selection as well as the other workspace targets. Its setup prepares
rootless Podman, starts the runner's systemd user manager, exports its bus environment and verifies a transient user
scope before caching the exact Ubuntu digest. Loopback SSH, the distribution's tmux, musl build tools and the GPUI app's
build packages are also ready before the workspace selection, and the desktop app's tests run after it. The GPUI
end-to-end smoke follows the desktop tests on x86_64 Linux. It builds the app with the automation bridge and runs under
headless Mutter with software rendering, recording evidence alongside the other release tests. The focused nextest setup
builds the same-source installer payload independently of the release builders. The real recipe's network bootstrap is
part of the gate.

Only once the static checks pass and the sweep has finished with every failure fixed or recorded. On top of the stack
(or of `main` when all fixes have already landed):

1. Push the tip to a fresh bookmark `rehearsal/candidate/<uuid>` using `uuidgen`. No extra commit or PR.
2. Run `gh workflow run ci.yml --ref <that bookmark>` for the same commit.
3. Wait for both Rehearse release and CI and inspect every job conclusion. The candidate includes ARM execution and
   assembly. It has no publisher or public read-back.
4. Validate and land fixes under the same readiness rule. Push the updated tip and repeat both runs.
5. Once both pass, delete only the rehearsal bookmark locally and remotely. Keep the underlying commit.

## 5. Report

Report, in product terms per `AGENTS.md`, "Talking to the user": the checks run in step 2 and their results, including
the live agent verdicts and recorder run IDs; the sweep's run id and its events; each flake recorded; the fix stack
bottom-up with each PR's link, landing status and the failure it fixes; anything recorded for the maintainer's judgment
instead of fixed; the GitHub run URLs and their verdicts; what was skipped and why; and the working log's path.

## Keeping this file honest

The step 2 list is defined against two other lists: the check inventory in `.agents/validation.md` and the phases in
`deflake/bin/deflake`. When either changes, update the list here in the same change, so nothing falls between them and
nothing runs twice.
