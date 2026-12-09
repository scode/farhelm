# Goal: Isolate Codex `--no-daemon` in the drift process-tree check (`drift-codex-no-daemon-isolation`)

## Source and intent

Original `TODO.md` entry (`## Plan follow-ups`):

> **Drift tests: isolate Codex's `--no-daemon` in the process-tree check.** The base drift case now checks that a shell
> command Codex runs stays inside the session's process tree, but only for Farhelm's default launch, whose hook flags
> already keep Codex off its shared background server as a side effect (R-ZW5KV); so a Codex that ignored `--no-daemon`
> would still pass, and only the argument's presence is checked. A check that rests on `--no-daemon` alone needs a Codex
> launch with hooks off and no other `-c` overrides (the trust and effort choices are overrides too), which means
> answering Codex's own workspace trust dialog (the drift trust answerer does not recognise it today), plus a negative
> control without `--no-daemon` against a shared server started in a private `CODEX_HOME`, so the real one is never
> touched; that control must also confirm that a `!` shell-mode command (which the probe uses) reaches the shared server
> when one is in use. Left out of `drift-base-isolation-and-turns` under its complexity fallback.

### Goal and acceptance criteria

Replace the non-isolated `command_tree_probe` in `base/codex` with an isolated check that proves `--no-daemon` alone
keeps Codex's `!` shell-mode commands inside the session's process tree against a live private shared Codex background
server, paired with a negative control without `--no-daemon` that proves `!` shell-mode commands escape to that shared
server. No production code or spec files change.

Done when:

1. `base/codex` runs both probes against one live private Codex shared daemon (`codex app-server daemon start`) in a
   fresh private `CODEX_HOME` (containing dummy `auth.json` `{"OPENAI_API_KEY":"sk-farhelm-probe"}` mode `0600` and
   empty `config.toml`, never touching `~/.codex`) contained inside a transient `systemd --user` scope
   (`farhelm-<uuid>-codex-daemon.scope`) managed via `farhelm_supervisor::scope::ScopeManager::systemd()`, reporting
   `DriftError::CouldNotRun` when systemd user scopes are unavailable.
2. The negative control launches plain `codex` (via `exec` so `child_root()` is `codex`) in a fresh `git init`
   workspace, verifies `CODEX_HOME=<private>` in `/proc/<pid>/environ` and absence of `--no-daemon`, `-c`, and
   `--dangerously-bypass-hook-trust` in `/proc/<pid>/cmdline`, answers Codex's `Folder access` / `Trust this folder?`
   dialog, runs `!` shell mode, and asserts `!chain_verdict(&chain, root)`.
3. The positive check launches Farhelm's structured Codex with `AgentHooks::None` and
   `model: None, effort: None, permissions: None, workspace_trust: None` (and `wrapper_prefix` quoting
   `CODEX_HOME=<private>` after explicit UTF-8 validation per `R-039HR`) in a second fresh `git init` workspace,
   verifies `--no-daemon` present and `-c` / `--dangerously-bypass-hook-trust` absent in `/proc/<pid>/cmdline` and
   `CODEX_HOME=<private>` in `/proc/<pid>/environ`, answers Codex's trust dialog, runs `!` shell mode, and asserts
   `chain_verdict(&chain, root)`.
4. Teardown stops the private daemon (`codex app-server daemon stop`) and kills/verifies removal of its transient scope
   on normal exit, error, and panic unwind via `AssertUnwindSafe(...).catch_unwind().await` + `finish_case` +
   `after_cleanup` (`R-NVVVC`).
5. `profile(LaunchHarness::Codex).composer` in `drift/mod.rs` is tightened to `&[" · context "]` so Codex readiness does
   not prematurely match `"› 1. Trust and continue"` or pre-trust startup paint.
6. Non-ignored unit tests cover Codex trust/readiness recognition, hoisted `check_child_lacks_words` byte matching, and
   private `CODEX_HOME` quoting / non-UTF-8 refusal; `docs/harness-drift-tests.md` is updated; and the
   `## Plan follow-ups` TODO entry is removed.

## Requirement sources and settled decisions

1. **Maintainer request and settled decisions** (do not silently reverse):
   - **Placement:** Replace the non-isolated probe inside `base/codex` and tighten `wait_for_chain` timeout to 30s.
   - **Private `CODEX_HOME` auth:** Write dummy `auth.json` (`{"OPENAI_API_KEY":"sk-farhelm-probe"}`, mode `0600`) and
     empty `config.toml` — zero real credentials, zero vendor turns, works on hosts without `~/.codex/auth.json`.
   - **Private daemon lifecycle:** Require a transient `systemd --user` scope and report `COULD NOT RUN` when
     unavailable, guaranteeing cleanup on exit, error, and panic unwind.
   - **Review gate:** Fresh-context Opus 5.5 agent at high effort with the general review charter below.
2. **Binding repository constraints:**
   - `AGENTS.md` ("The live install is off-limits", "Sharing the machine with other agents", "Code rules", "Conventional
     Commits", "Changelog fragments", "TODO.md and FLAKES.md", "Tests and validation"), `plans/AGENTS.md` ("Unattended
     means no questions", "Public-repo hygiene", "Editing rules"), `plans/.agents/executing.md` ("Executing one plan"),
     `.agents/spec-compliance-review.md`, `.agents/validation.md`, `.agents/test-evidence.md`,
     `.agents/test-authoring.md` (apply to all test edits and supply verbatim to the reviewer),
     `.agents/real-agent-tui.md`, and `R-RA9ED` / `R-ZW5KV` / `R-NQHRB` / `R-J8PDG` / `R-48XTJ` / `R-AZJV7` / `R-NVVVC`
     / `R-7NVTN` / `R-039HR` / `R-B7SE2` / `R-WKWRY`.
3. **Planner-proposed implementation choices** (from fresh-context scope review):
   - Reuse `farhelm_supervisor::scope::ScopeManager::systemd()` directly (`launch_prefix`, `exists`, `kill`) rather than
     hand-rolling `systemd-run`/`systemctl` calls; leave `scope.rs` and `persistent_hooks.rs` untouched.
   - Reuse `drift/mod.rs`'s `AssertUnwindSafe` + `finish_case` + `after_cleanup` async cleanup rather than a custom
     `Drop` helper.
   - Tighten `profile(LaunchHarness::Codex).composer` to `&[" · context "]` (do **not** add
     `"Ask Codex to do anything"`, which `workspace_trust.rs` proved can paint before `Folder access` settles).
   - Reuse `check_child_words` as-is for `"environ"` and hoist `check_child_lacks_words` from `capture_timing_hooks.rs`
     to `drift/mod.rs` with a neutral error message and pure `bytes_lack_words` helper; keep
     `persistent_hooks::check_outside_environ` separate (it also forbids `FARHELM_*`).
   - Run both probes under one `with_drift_supervisor_hooks(..., AgentHooks::None)` call using a 3-line
     `DriftEnv::in_work(&self, work: &Path)` helper and two sibling `git init` subdirectories, factoring the shared
     inner probe (`record-tree.sh` → `run_in_shell_mode` → `wait_for_chain` → `chain_verdict`) into one helper in
     `base.rs`.
   - Keep the clean throwaway private `CODEX_HOME` helper separate from `drift/private_config.rs` (`PrivateConfig`
     mirrors real vendor configs with copy-back, the opposite contract).
   - Do not duplicate `chain_verdict` unit tests already covered by
     `base.rs::a_command_is_inside_only_through_the_root_and_no_session_leader`.

## Implementation outline

### Single PR — `plan/drift-codex-no-daemon-isolation/01-codex-no-daemon-probe`

- `crates/farhelm/tests/e2e/real_agent_capture/drift/mod.rs`:
  - Tighten `profile(LaunchHarness::Codex).composer` to `&[" · context "]`.
  - Hoist `check_child_lacks_words` beside `check_child_words` with a neutral error message and pure `bytes_lack_words`
    helper.
  - Add `DriftEnv::in_work(&self, work: &Path) -> DriftEnv<'_>` (3 lines).
  - Add non-ignored unit tests for Codex `Folder access` / `Trust this folder?` / `› 1. Trust and continue` recognition
    (and non-collision with `profile(Codex).composer`) and for `bytes_lack_words`.
- `crates/farhelm/tests/e2e/real_agent_capture/drift/capture_timing_hooks.rs`:
  - Remove local `check_child_lacks_words` and call the hoisted `drift/mod.rs` version (wrapping context if desired).
- `crates/farhelm/tests/e2e/real_agent_capture/drift/base.rs`:
  - Replace `command_tree_probe` with a single `with_drift_supervisor_hooks(..., AgentHooks::None)` run (using
    `LaunchSelection` with `model: None, effort: None, permissions: None, workspace_trust: None` and `wrapper_prefix`
    quoting `CODEX_HOME=<private>` after explicit `to_str()` UTF-8 validation per `R-039HR`).
  - Prepare a fresh `farhelm_teststate::tempdir()` for `CODEX_HOME` (`auth.json` mode `0600` containing
    `{"OPENAI_API_KEY":"sk-farhelm-probe"}` + empty `config.toml`), and two sibling `git init` subdirectories under
    `env.work` (`negative/` and `positive/`).
  - Add local `with_private_codex_daemon(codex_home, body)` using `ScopeManager::systemd()`:
    - Mint `farhelm-<uuid>-codex-daemon.scope`, call `scopes.launch_prefix(&unit).await` (return
      `DriftError::CouldNotRun` on `None`), start `codex app-server daemon start` inside that scope with
      `CODEX_HOME=<private>`, verify the daemon answers (`codex app-server daemon version`) and `scopes.exists(&unit)`.
    - Wrap `body` in `AssertUnwindSafe(...).catch_unwind().await` and tear down through `finish_case` + `after_cleanup`:
      run `codex app-server daemon stop`, then if `scopes.exists(&unit)` is still true, call
      `scopes.kill(&unit, "SIGTERM")` / `"SIGKILL"` and confirm `!scopes.exists(&unit)`.
  - Factor the shared inner probe (`probe_shell_tree`) and run:
    - Negative control via `env.in_work(&neg).with_plain_session(...)` using `exec` so `child_root()` is `codex`,
      checking `check_child_lacks_words(&term, &["--no-daemon", "-c", "--dangerously-bypass-hook-trust"])`,
      `check_child_words(&term, "environ", &[&codex_home_env])`, and asserting `!chain_verdict`.
    - Positive check via `env.in_work(&pos).with_session(launch, ...)` checking
      `check_child_words(&term, "cmdline", &["--no-daemon"])`,
      `check_child_lacks_words(&term, &["-c", "--dangerously-bypass-hook-trust"])`,
      `check_child_words(&term, "environ", &[&codex_home_env])`, and asserting `chain_verdict`.
  - Tighten `wait_for_chain` timeout to 30s and replace the obsolete `NOTE: This does not isolate --no-daemon...`
    comment (citing `R-RA9ED` / `R-ZW5KV`).
  - Add non-ignored unit tests for the private `CODEX_HOME` plain command / `wrapper_prefix` builder (shell quoting and
    non-UTF-8 refusal).
- `docs/harness-drift-tests.md` & `TODO.md`:
  - Update the `base/codex` description (`docs/harness-drift-tests.md`, lines 40–48) to describe the isolated
    `--no-daemon` check and private shared-daemon negative control.
  - Remove the resolved `## Plan follow-ups` entry from `TODO.md`.
  - Leave `persistent_hooks.rs`, `private_config.rs`, `workspace_trust.rs`, and `scope.rs` untouched.

## Scope reassessment

Before implementing a substantial departure from the outline above — or after repeated corrective reviews of the same
component — run a fresh-context review at the executing session's own model and effort with this exact charter:

> Identify where this plan does more than the user needs, and where it duplicates a mechanism the repository already
> has. For each substantial new mechanism, explain which requirement makes it necessary and whether an existing facility
> or narrower supported behavior would suffice. Where the plan builds something that does substantially the same job as
> an existing mechanism, say whether that mechanism could be reused as it stands or generalized to serve both uses, or
> whether keeping them separate is better because sharing would blur two different contracts, and what generalizing
> would cost; never propose generalizing beyond the uses the plan actually has. Weigh the two against each other: a plan
> is not simpler for copying a mechanism, and not better for generalizing one nobody else needs. Propose the smallest
> coherent design that avoids needless duplication. Challenge planner-authored requirements; identify any simplification
> that would change an explicit user requirement or repository constraint, and mark any reuse-versus-duplication choice
> that is a close judgment call rather than clear-cut. Report concrete findings and alternatives, or say no unnecessary
> complexity or duplication was found. Do not manufacture objections, add safeguards to justify an unnecessary
> subsystem, or add abstraction to justify a generalization. Write findings to the supplied private file; change no
> product files or VCS state.

Supply the original request, settled decisions, outline, current diff, and proposed departure. Apply the unattended
decision boundary below.

## Checkout, resume protocol, execution mode, and watchdog

### Checkout check (first action)

This goal runs inside the checkout the executing session runs in — the nearest Git worktree or jj workspace containing
the session's working directory. Confirm that one of its remotes points at GitHub repository `scode/farhelm` (comparing
host, owner, and name, SSH or HTTPS, with or without `.git`). If not, stop before the resume protocol, write nothing
(the log included), and report the error. All repository paths in this file are relative to that checkout's root.

### Resume protocol

Right after the checkout check, resolve the plan's record directory with
`cargo xtask records path plan/drift-codex-no-daemon-isolation` (`plans/.agents/outside-files.md`, "Files outside the
repository"). Its `log.md` is the working log. Invoke the `agent-resumeable` skill with that resolved `log.md` path: if
`log.md` already exists, read all of it, cross-check against GitHub (`plan/drift-codex-no-daemon-isolation/*` PRs are
authoritative for what was pushed) and local jj state, and run the resume check (`plans/.agents/executing.md`,
"Executing one plan", step 7); if it does not exist, this is a fresh start.

### Execution mode

Explicit **no-workhorse mode** (if `scode-galaxy-brain` is active, this goal file is the express instruction to stop
it):

- Never send any unit of the executing agent's own decomposition to a weaker model or lower effort than its own, and
  never invoke, load, or follow `scode-galaxy-brain` or `scode-model-routing` at any point.
- Same-model, same-effort sub-agents are allowed at the executing agent's judgment when likely to finish sooner without
  costing quality (launch via native sub-agent or `$scode-harness-shellout`).
- Exempt from any no-delegation rule: the per-PR review gate (demanded model/effort below), the scope reassessment
  review (executing session's own model and effort), and every fresh-context read-only native sub-agent required by
  `plans/AGENTS.md`, "Sub-agents this file requires" (resume check, cold reads, and spec-compliance reviews).

### Resource watchdog

Right after the resume protocol and before the first delegation, start the `scode-build-goal` resource watchdog (script
at `scripts/watchdog` inside the `scode-build-goal` skill directory, resolved with `realpath` at run time; requires
`deno` — without `deno`, launches pause as a dead monitor). Put its status file at
`farhelm-plan-drift-codex-no-daemon-isolation-watchdog.json` in the parent directory of the executing checkout (derived
per `scode-build-goal`, "Placing the files", never inside the `plan/drift-codex-no-daemon-isolation` record directory).
Watch the executing checkout root, home directory, `/tmp`, parent directory holding the status file, executing session's
scratch directory, and any worktree/build directory on another filesystem, at a 60-second interval with default alert
thresholds (filesystem under 5 GiB free, or under a quarter if smaller than 20 GiB, or under 10% while under 20 GiB;
memory including cgroup limit under 10% available while under 4 GiB). Verify the mechanism on throwaway `--interval 5`
status files in the scratch directory before arming the real monitors (Claude Code paired Monitors, Codex
`skillette-codex-wake-on-exit`, or background fallback with `check` before launches/boundaries), act on `ALERT`/`WORSE`/
`STALE`/`ERROR`, reconcile any earlier session's sampler on resume, log handles/paths/mechanism, and stop owned monitors
at close.

## PR discipline, validation, and review gate

- **Stack and bookmarks:** Base on `main@origin` (or the plan's own open PR on resume, per `plans/.agents/executing.md`,
  step 6), never on another plan's PRs. Use `jjstack` with bookmark
  `plan/drift-codex-no-daemon-isolation/01-codex-no-daemon-probe`. Keep the PR as a draft; never mark ready and never
  merge. Restructure commits instead of stacking corrections on top. Never edit anything under `plans/`. Follow the
  `queue status` claim-id fence before every bookmark push (`plans/.agents/executing.md`, step 9).
- **Conventions:** Follow `AGENTS.md` ("Conventional Commits" — use `test:` since this changes only opt-in drift tests
  and their docs, "Changelog fragments" — no fragment needed for `test:` with no user-facing effect, "TODO.md and
  FLAKES.md", "Tests and validation"), `.agents/validation.md`, `.agents/test-evidence.md`, and
  `.agents/test-authoring.md` (supplying `.agents/test-authoring.md` verbatim to the reviewer). Run `dprint check`,
  `python -B scripts/check-test-sleeps.py`, `cargo clippy --all-targets -- -D warnings`, non-ignored drift unit tests,
  and the live `base/codex` drift case (`--ignored`, which uses the dummy `auth.json` and spends zero vendor turns;
  verify with `codex` on `PATH` and systemd user scopes available, recording the run via
  `python3 scripts/record-test-run.py`).
- **Review gate (explicit demand):** Before finishing the PR, launch a fresh-context **Opus 5.5** reviewer at **high**
  effort (natively or via `$scode-harness-shellout`; do not hardcode a launch command) with no other context besides the
  repo root, commit range/bookmark, private findings file in the executor's scratch directory,
  `.agents/test-authoring.md` verbatim, and this charter:
  > Review the PR's changes for general correctness (bugs, unhandled cases, broken invariants, wrong behavior against
  > the goal's acceptance criteria), design (whether the shape of the change fits the codebase and the goal, and whether
  > a simpler shape would), and idiomatic code for the languages involved; report findings to the named file, most
  > severe first, with the file, the quoted code, what is wrong, and the smallest fix; edit nothing and touch no VCS
  > state. Address what it finds before moving on.

## Decision logging, unattended fallback, and done criterion

- Log consequential implementation decisions in the working log with a scannable `DECISION` label and the alternatives
  considered.
- **Unattended means no questions (`plans/AGENTS.md`):** Never ask the maintainer anything in conversation — no direct
  questions, no harness question tool, no optional menus or offers. Decide routine implementation forks within agreed
  scope and log them as `DECISION`. Any material scope expansion, weakened guarantee, omitted required behavior, or
  unlisted rule change that needs the maintainer blocks per `plans/.agents/executing.md`, "Executing one plan", step 10.
  Things the maintainer should know and optional follow-ups go into the delivery report as statements.
- **Done criterion:** The PR exists as a draft on `plan/drift-codex-no-daemon-isolation/*` and has passed its Opus 5.5
  high review gate, the execution-time spec-compliance review passes with no unresolved findings, and the latest
  `## Decisions` entry (if any) is satisfied. Delivering the report is the executor's closing step
  (`plans/.agents/executing.md`, step 11), not part of this goal.

## Spec compliance

Run the execution-time spec-compliance review (`.agents/spec-compliance-review.md`) per `plans/.agents/executing.md`,
"Executing one plan", step 11 (whole stack before delivery; and step 8 if any spec edit ever becomes needed). Any rule
change not listed below that needs the maintainer (`.agents/spec-compliance-review.md`, "Rules that need the
maintainer") is a block (step 10).

### Must honor

- `CONTRACT/harness-codex.md`: `R-RA9ED`, `R-0VWHZ`.
- `crates/farhelm-supervisor/src/agent_kind/CONTRACT.md`: `R-ZW5KV`, `R-V7NRR`.
- `crates/farhelm-proto/src/launch/CONTRACT.md`: `R-NQHRB` (quote `CODEX_HOME=<private>` as a raw shell word),
  `R-4W7XQ`, `R-MH24P`.
- `crates/farhelm/INTERNALS.md`: `R-J8PDG` (never touch `~/.codex`), `R-TX2BM`.
- `INTERNALS.md`: `R-48XTJ` (exhaustive `LaunchHarness` dispatch; no `kind == X`, `matches!`, or `_` arm in shared
  code), `R-JZ3D1`, `R-6HKFY`, `R-AZJV7`, `R-CH45P`, `R-NVVVC` (stop daemon + transient scope on exit, error, and panic
  unwind), `R-7NVTN` (no startup sweep or locking/ownership markers).
- `CONTRACT/global.md`: `R-039HR` (refuse non-UTF-8 paths explicitly with `to_str()`, never lossy conversion).
- `crates/INTERNALS.md`: `R-B7SE2`, `R-TPVZ8`, `R-WKWRY`.

### Must change

None. Planning-stage spec-compliance review is `clean`; no spec files change.

### Planning checklist of concerns

- **`R-3BX7G` (supervisor wire):** No.
- **`R-6D400` (terminal host wire):** No.
- **`R-RDJKN` (release site and web):** No.
- **`R-ZM4W8` (persisted state):** No.
- **`R-QMPWJ` (running sessions):** No.
- **`R-C5698` (installer and updater layout):** No.
- **Path-independent checklist:** All six questions are **no** (test- and doc-only change; no production wire,
  persistence, restart, packaging, CLI, network, credential, trust, or per-harness-branch change).

## Release note

No release note needed.
