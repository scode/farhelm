# Plan: Force Tailscale CLI mode with `TAILSCALE_BE_CLI=1`

## Goal

Ensure Farhelm always runs its local Tailscale child processes in CLI mode by setting `TAILSCALE_BE_CLI=1`, and update
the specs and tests so that a macOS installation with only `/Applications/Tailscale.app` (no `tailscale` CLI wrapper on
`PATH`) is explicitly supported, without depending on terminal environment variables or login-shell `PATH` discovery.

### Acceptance criteria

1. `TailscaleSshAccess::prepare_with` in `crates/farhelm-helm/src/ssh/tailscale.rs` unconditionally sets
   `TAILSCALE_BE_CLI=1` on the `tailscale status --json` child process (whether the executable came from `PATH` or the
   macOS `/Applications/Tailscale.app/Contents/MacOS/Tailscale` fallback, and regardless of any inherited
   `TAILSCALE_BE_CLI` value or missing `TERM`/`TERM_PROGRAM`), using a single shared constant for the variable name and
   without adding an environment-injection parameter to `prepare_with`.
2. `proxy_option` in `crates/farhelm-helm/src/ssh/tailscale.rs` unconditionally sets `TAILSCALE_BE_CLI=1` (using the
   same constant) for the userspace `tailscale nc %h %p` child process when `TUN` is `false`, in a form that:
   - survives OpenSSH prepending `exec ` to `ProxyCommand`;
   - works under `bash` and `zsh` (`R-3EAYV`);
   - preserves literal executable paths containing spaces, `%`, `$`, `` ` ``, `"`, `\`, and `=`; and
   - does not rely on `PATH` to locate any wrapper utility. Direct mode (`TUN=true`) keeps `ProxyCommand=none`
     unchanged.
3. `CONTRACT/hosts-connection.md` (`R-8NGCK`) is updated per `## Spec compliance` below to state that resolving a
   Tailscale host on macOS includes a GUI-only `/Applications/Tailscale.app` installation with no `tailscale` CLI
   wrapper on `PATH` (without requiring a terminal environment or login-shell `PATH` lookup), with `enforced_by:`
   updated to cite the relevant unit tests (and `review`).
4. `crates/farhelm-helm/src/client/CONTRACT.md` (`R-4B4CD`) is updated per `## Spec compliance` below (both summary and
   detail) to state that discovery checks `PATH` and falls back to
   `/Applications/Tailscale.app/Contents/MacOS/Tailscale` on macOS, and that every Tailscale child invocation
   (`status --json` and userspace `nc`) unconditionally sets `TAILSCALE_BE_CLI=1`, with `enforced_by:` updated (keeping
   the leading `/` on `test:/crates/...`).
5. Deterministic unit tests in `crates/farhelm-helm/src/ssh/tailscale.rs` (without modifying the test process's own
   environment variables) cover:
   - `prepare_with` passing `TAILSCALE_BE_CLI=1` to the `status --json` executable, using a fake executable that prints
     the macOS GUI-already-running error and exits `0` unless `TAILSCALE_BE_CLI=1` (ignoring `TERM`/`TERM_PROGRAM`);
   - `proxy_option` running the executable with `TAILSCALE_BE_CLI=1` and `nc <host> <port>` when executed the way
     OpenSSH runs `ProxyCommand` (`exec <proxy_command>` after expanding `%%`, `%h`, `%p`), with the spawned child shell
     given `TAILSCALE_BE_CLI=0` and with `TERM` and `TERM_PROGRAM` removed, covering an executable path containing
     spaces, `%`, `=`, and at least one shell-special character (`$`, `` ` ``, `"`, `\`, or `'`), probing available
     supported shells (`sh`, `bash`, and `zsh` if installed on the host, inline without extracting a cross-crate
     helper);
   - existing `prepares_private_key_snapshots` updated for the new `proxy.proxy` shape, and `discovers_executable_cli`
     retained for fallback discovery with no `tailscale` wrapper on `PATH`.
6. The PR removes the `Force Tailscale CLI mode with TAILSCALE_BE_CLI=1` entry from `TODO.md` (leaving the login-shell
   `PATH` lookup recovery entry and the GUI host-connection failure debuggability entry untouched) and adds a
   `releasing/changelog.d/` fragment with `kind: fixed` per `AGENTS.md`, "Changelog fragments".
7. Validation passes: `python3 -B scripts/spec-for check`, `dprint check` on touched Markdown files,
   `python3 releasing/check-changelog.py format`, `python -B scripts/check-test-sleeps.py` (with the isolated
   interpreter prepared per `docs/test-sleep-check.md`), `cargo clippy --all-targets -- -D warnings` (or targeted crate
   clippy per `.agents/validation.md` plus `R-WKWRY`), and the `farhelm-helm` Tailscale unit tests run through
   `python3 scripts/record-test-run.py` per `.agents/test-evidence.md`.

### Explicitly out of scope

- Recovering from login-shell `PATH` lookup failures or timeouts (`crates/farhelm-desktop/src/lib.rs`, `login_path.rs`).
- Surfacing local-command stdout/stderr or richer failure details in the GUI.
- Editing user-facing docs pages under `website/src/content/docs/` (`website/AGENTS.md`, "Regular changes do not edit
  docs pages").

## Decisions already made

- **Scope:** Narrow fix limited to unconditionally setting `TAILSCALE_BE_CLI=1` on Tailscale child invocations and
  documenting GUI-only macOS `Tailscale.app` support in the specs and tests. Login-shell `PATH` recovery and GUI
  debuggability remain separate `## Immediate` entries in `TODO.md`.
- **Execution mode:** Explicit no-workhorse mode (`plans/.agents/planning.md`).
- **PR shaping:** One PR (`plan/force-tailscale-cli-mode/01-force-tailscale-cli-mode`).
- **Review gate:** Single fresh-context agent on `gpt-6.3-astra` at `medium` reasoning effort with the general review
  charter below (chosen by the maintainer on the planning questions page).
- **Release note:** Maintainer-supplied entry recorded verbatim in `## Release note`.

## Implementation outline and requirement sources

### Requirement sources

1. **Maintainer's request and decisions (verbatim):**
   - "In particular, by the way, note that in this case there was no Tailscale binary except for the GUI app that
     requires the environment variable. Make sure that the existing to-do item doesn't make the assumption that both of
     them are needed, because the past issue happened when we had a login shell path discovery timeout. We want to make
     sure that, by spec and implementation, we actually support running it even if you only have the GUI Tailscale
     installed. The existing to-do entry must be read in such a way that we always add the environment variable, and we
     don't just paper anything over by just fixing that login shell timeout issue."
   - "Just pick the narrow fix of fixing this environment variable with Tailscale. I just want that one thing to get
     fixed with minimal other unrelated complexity. If that means you have to split some existing to-do or whatever, do
     it. The point is, I don't want to lose anything from the to-do item except for what we're actually fixing, and I
     want to fix the environment variable being set."
   - Planning questions page picks: review gate `GPT 6.3 Astra Medium`; release note wording in `## Release note`.
2. **Binding repository constraints:**
   - `CONTRACT/hosts-connection.md` (`R-8NGCK`, `R-FQ3VN`, `R-HG9BC`, `R-8VFFN`), `CONTRACT/global.md` (`R-3EAYV`,
     `R-039HR`, `R-EF0DR`), `crates/farhelm-helm/src/client/CONTRACT.md` (`R-4B4CD`, `R-B9B3D`, `R-07TAA`, `R-J37MS`),
     `crates/farhelm-helm/src/client/INTERNALS.md` (`R-8MSQJ`, `R-NT5TW`, `R-725N9`, `R-SC3MG`), `crates/INTERNALS.md`
     (`R-WKWRY`), `AGENTS.md`, `plans/AGENTS.md`, `website/AGENTS.md`, and `.agents/test-authoring.md`.
   - Tests must never modify process-wide environment variables of the test process.
3. **Planner-proposed implementation choices (with rationale):**
   - Keep all production code edits inside `crates/farhelm-helm/src/ssh/tailscale.rs`, the sole site that discovers
     `tailscale`, runs `status --json`, and constructs the userspace `ProxyCommand`.
   - Define one constant `const TAILSCALE_CLI_MODE_ENV: &str = "TAILSCALE_BE_CLI";` and use it in both `prepare_with`
     (`.env(TAILSCALE_CLI_MODE_ENV, "1")`) and `proxy_option`.
   - In `proxy_option`, emit:
     `ProxyCommand=/bin/sh -c 'export TAILSCALE_BE_CLI=1; exec "$1" nc "$2" "$3"' sh {word}" %h %p` (interpolating
     `TAILSCALE_CLI_MODE_ENV`).
     - Bare `TAILSCALE_BE_CLI=1 {word}" nc %h %p` fails because OpenSSH executes `ProxyCommand` as
       `$SHELL -c "exec <command>"`, where `exec VAR=1 cmd` fails with `exec: VAR=1: not found`.
     - `/usr/bin/env TAILSCALE_BE_CLI=1 {word}" nc %h %p` fails on executable paths containing `=` because both GNU and
       BSD/macOS `env` parse leading `name=value` operands as environment assignments even after `--`.
     - Threading `.env(...)` into every `ssh` spawn site (`access.rs`, `transport.rs`, `ssh_sign_in.rs`, `provisioning`)
       touches multiple modules and leaks the variable into `ssh`, askpass helpers, and potentially `SendEnv`.
     - Reusing `ssh.rs::escape_config_path`, `ssh.rs::shell_quote`, or `access.rs::CLEAN_PLACE_EXEC` is deliberately
       avoided because each serves a different quoting grammar or contract.
   - Keep `prepare_with`'s signature unchanged (no env-injection parameter); test `TAILSCALE_BE_CLI=1` via the fake
     executable and test inherited `TAILSCALE_BE_CLI=0` / unset `TERM` / `TERM_PROGRAM` on the child shell spawned by
     the `proxy_option` test.
   - No ControlMaster socket migration code is needed: `socket_scope` hashes `contents` and `proxy` (`R-8MSQJ`), so
     `TUN=false` naturally derives a new master socket name while `shared_sockets` (`R-725N9`) still retires earlier
     generations, and `TUN=true` keeps `ProxyCommand=none`.

### Outline of steps (PR 1)

1. Edit `crates/farhelm-helm/src/ssh/tailscale.rs`:
   - Add `TAILSCALE_CLI_MODE_ENV` and pass `.env(TAILSCALE_CLI_MODE_ENV, "1")` in `prepare_with`.
   - Update `proxy_option` to wrap the invocation with
     `/bin/sh -c 'export TAILSCALE_BE_CLI=1; exec "$1" nc "$2" "$3"' sh` using `TAILSCALE_CLI_MODE_ENV` and the existing
     double-quoted percent/shell-escaped `{word}"` plus `%h %p`.
   - Update docstrings/comments on `prepare_with` and `proxy_option` (citing `R-4B4CD`, `R-8NGCK`, `R-3EAYV` instead of
     restating cross-cutting contracts; follow `scode-voice` and the documentation pass rule).
   - Update `prepares_private_key_snapshots` and add unit tests for `prepare_with` and `proxy_option` per Acceptance
     criterion 5 (applying `.agents/test-authoring.md`).
2. Update `CONTRACT/hosts-connection.md` (`R-8NGCK`) and `crates/farhelm-helm/src/client/CONTRACT.md` (`R-4B4CD`) per
   `## Spec compliance` → `### Must change`, naming the final unit tests in `enforced_by:`.
3. Remove the `Force Tailscale CLI mode with TAILSCALE_BE_CLI=1` entry from `TODO.md` (preserving the login-shell `PATH`
   recovery entry and the GUI debuggability entry).
4. Add a `releasing/changelog.d/` fragment (`kind: fixed`) per `AGENTS.md`, "Changelog fragments", and
   `releasing/EDITORIAL_GUIDANCE.md`.

## Scope reassessment

Before implementing a substantial departure from the outline above, run a fresh-context review at the executing
session's own model and effort with the following charter verbatim. Supply the original request, decisions, outline,
current diff, and proposed departure (what changed, why it is necessary, and which simpler alternative was ruled out). A
new parser, installation registry, recovery protocol, or compatibility layer can signal such a departure, and so can a
new mechanism that does the job of an existing one or a generalization the outline did not plan; these are examples, not
a blacklist. A close reuse-versus-duplication call that planning did not foresee is a routine fork under the decision
boundary when every option stays within agreed scope: decide it after the reassessment and log it as `DECISION`.
Repeated corrective reviews of the same component also require reassessing its necessity before another repair round.
Reuse an existing review or checkpoint that can answer this question rather than scheduling periodic swarms or reviewing
every helper. Give any same-model sub-agents bounded units within the outline; unapproved new mechanisms are outside
their task, and if discovered mid-unit they leave that part unimplemented and report the dependency honestly at the
checkpoint.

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

## The checkout

This goal runs inside a checkout of the GitHub repository `scode/farhelm` (never identified by path). The checkout is
the nearest Git worktree or jj workspace containing the executing session's working directory (a `.git` file counts as
well as a `.git` directory or `.jj` directory); never fall back to an enclosing checkout. A checkout matches when any of
its remotes points at `scode/farhelm` on GitHub (compared by host, owner, and repository name, SSH or HTTPS, with or
without `.git`).

Your first action is to confirm that the nearest checkout is `scode/farhelm`. If it is not, stop before the resume
protocol, write nothing (not even a log file), and report that the goal must be started from a checkout of
`scode/farhelm`. Every project file path in this goal file is relative to the root of the checkout the executing session
runs in.

## Resume protocol

Right after confirming the checkout, resolve the plan's working log directory with
`cargo xtask records path plan/force-tailscale-cli-mode` per `plans/.agents/outside-files.md`, "Files outside the
repository". The working log is `log.md` inside that directory. Invoke the `agent-resumeable` skill with that resolved
`log.md` path.

If `log.md` already exists, read it in full and resume where the previous session left off — cross-checking the log
against reality (VCS state, open `plan/force-tailscale-cli-mode/*` PRs on GitHub, and any `## Decisions` appended to
this file on `main@origin`) per `plans/.agents/executing.md`, "Executing one plan", step 7 — rather than starting over.
If `log.md` does not exist, this is a fresh start.

## Execution mode

Explicit **no-workhorse** mode:

- Never send any unit of your own decomposition to a weaker model or a lower effort than your own. (The per-PR review
  gate keeps its demanded model and effort below, while scope reassessment runs at your own model and effort.)
- Never invoke, load, or follow `scode-galaxy-brain` or `scode-model-routing` at any point. If `scode-galaxy-brain` is
  already active when this run starts, this explicit no-workhorse choice is the maintainer's instruction to stop it.
- Same-model, same-effort sub-agents are allowed at your judgment when they are likely to finish the work sooner without
  costing quality (in separate worktrees or jj workspaces if concurrent writers might conflict), while you remain in
  charge of the `jjstack` stack and every PR.
- The sub-agents required by `plans/AGENTS.md`, "Sub-agents this file requires" (the resume check, cold reads of Blocked
  questions and reports, the spec-compliance review, and the user-facing text review if triggered) are explicitly exempt
  from any delegation restriction and are never routed through galaxy-brain.
- Launch any sub-agent whose demanded model is not available natively (including the `gpt-6.3-astra` medium review gate)
  through `scode-harness-shellout`.

## Resource watchdog

Right after the resume protocol and before the first delegation, start the `scode-build-goal` skill's Deno watchdog
(`scripts/watchdog` next to `scode-build-goal`'s `SKILL.md`, with symlinks resolved via `realpath` at run time) to watch
memory and disk for the rest of the run:

- **Status file and watched paths:** Place the status file at `farhelm-plan-force-tailscale-cli-mode-watchdog.json` in
  the parent directory of the executing checkout (derived per `scode-build-goal`, "Placing the files"), never inside the
  `plan/force-tailscale-cli-mode` record directory. Pass `--path` to `sample` for: the root of the executing checkout,
  `$HOME`, `/tmp`, the parent directory holding the status file, your own scratch directory, and any worktree or build
  directory you later create on another filesystem (restart the sampler with it added). Use a 60-second interval and the
  script's default alert thresholds.
- **Claude Code:** Run `watchdog observe --status <file>` under one Monitor tool and
  `watchdog sample --status <file> --path <dir>...` under a second Monitor, both at the maximum timeout (30 minutes).
  Keep the two in step: whenever either is re-armed or restarted, stop the other and arm both again, observer first,
  then run `check`.
- **Codex:** Arm `watchdog observe --status <file> --exit-on-event` first, then `watchdog sample ...`, as two separate
  runs through `skillette-codex-wake-on-exit`, then run `check`. Acknowledge callbacks, re-arm a fresh observer (and
  after `STALE`, stop the hung sampler, act on any alert in its `stdout.log`, and arm a new sampler), then run `check`.
- **Verification:** Before starting the real monitors in each session, verify the mechanism on new throwaway status
  files in your scratch directory with `--interval 5` (`--synthetic-alert` delivers `ALERT`, killing a sampler via its
  status file `pid` reports an exit, and `--stall-after 2` with an observer armed first delivers `STALE` within two
  intervals), then stop the throwaway runs.
- **Fallback:** If the harness has neither mechanism or verification fails, record that in `log.md`, run `sample` as a
  plain background process, and rely on `watchdog check --status <file>` before every workload launch and at natural
  boundaries (never poll on a timer, never lengthen the interval, and never treat exit notifications as intermediate
  alerts). Without `deno`, pause launches until it is available.
- **Acting on alerts and lifecycle:** On `ALERT`, `WORSE`, or a failing `check`, pause launches, clean up owned
  worktrees and build caches, wait for or stop the responsible delegate, and resume only once `check` passes (blocking
  if nothing you own can free enough). On `STALE`, `ERROR`, monitor exit, or heartbeat/read failure, pause launches and
  restore monitoring before resuming. Record monitor handles, status/watched paths, and delivery mechanism in `log.md`;
  on resume with a fresh heartbeat, stop the earlier session's monitors before starting yours; stop all owned monitors
  when the plan closes.

## PR discipline

- Build as a single linear PR using the `jjstack` skill on bookmark
  `plan/force-tailscale-cli-mode/01-force-tailscale-cli-mode`, based on `main@origin` (or the plan's own open PR when
  resuming), never on another plan's PRs, set up per `plans/.agents/executing.md`, "Executing one plan", step 6. Stay on
  the step-6 base without rebasing onto `main@origin` mid-run or before delivery.
- Keep the PR a draft; never mark it ready and never merge it.
- Restructure the PR in place rather than stacking fixup commits on top (including across resumed runs).
- Never edit anything under `plans/`.
- Never edit user-facing docs pages under `website/src/content/docs/` or `scripts/docs-shots/` (`website/AGENTS.md`,
  "Regular changes do not edit docs pages").
- Follow `AGENTS.md`, "Conventional Commits" (for commit/PR titles), "Changelog fragments" (for
  `releasing/changelog.d/`), and "Tests and validation" (reading `.agents/test-evidence.md` and the applicable sections
  of `.agents/validation.md`).
- Follow `.agents/test-authoring.md` when authoring tests and supply its full text verbatim to the independent code
  reviewer below.
- Before every push of a plan bookmark, follow `plans/.agents/executing.md`, "Executing one plan", step 9 (confirm
  `queue status` still carries your claim id, push records, then push the bookmark).

## Review gate

Before finishing the PR, commission one fresh-context code review on **`gpt-6.3-astra` at `medium` reasoning effort**
(explicit demand; launch natively if available or via `scode-harness-shellout`; do not substitute another model or
effort). Do not invoke `pre-pr-review-swarm`. Give the reviewer no conversation context — only the root of the checkout
you run in, the commit range or bookmark to review, the path to a private findings file in your scratch directory, the
full verbatim text of `.agents/test-authoring.md`, and this charter:

> Review the PR's changes for general correctness (bugs, unhandled cases, broken invariants, wrong behavior against the
> goal's acceptance criteria), design (whether the shape of the change fits the codebase and the goal, and whether a
> simpler shape would), and idiomatic code for the languages involved, checking modified or added tests against the
> supplied `.agents/test-authoring.md` checklist; report findings to the named file, most severe first, with the file,
> the quoted code, what is wrong, and the smallest fix; edit nothing and touch no VCS state.

Address all valid findings in the PR before commissioning the spec-compliance review (per `plans/.agents/executing.md`,
"Executing one plan", step 8).

## Decision logging

Log major implementation or design decisions in `log.md` as they happen with a scannable `DECISION` label, including the
alternatives considered and why the chosen option fits the goal and specs.

## Unattended fallback

Follow `plans/AGENTS.md`, "Unattended means no questions": never ask the maintainer anything in conversation — no direct
questions, no harness question-tool prompts, no offers of optional work, and no turns waiting for confirmation. Resolve
routine implementation forks within the agreed scope and log consequential choices as `DECISION` with alternatives
considered. Remove unnecessary planner-invented machinery when the requested behavior and repository constraints still
hold.

If remaining work requires a decision only the maintainer can make (a material scope expansion, weakened guarantee,
omitted required behavior, or an unlisted rule change that qualifies under `.agents/spec-compliance-review.md`, "Rules
that need the maintainer"), push everything consistent and block per `plans/.agents/executing.md`, "Executing one plan",
step 10 (cold-read Blocked question, `queue block`). A review finding or decision log is never authorization for a
maintainer-gated change. Put things the maintainer should know and optional follow-ups into the closing report as
statements, never as questions or blocks.

## Done criterion

The goal is achieved when `plan/force-tailscale-cli-mode/01-force-tailscale-cli-mode` exists as an open draft PR on
GitHub, satisfies every acceptance criterion above and the latest `## Decisions` entry (if any), and has passed its
`gpt-6.3-astra` medium review gate, the spec-compliance review, and the required validation checks. Delivering the
report (`plans/.agents/executing.md`, "Executing one plan", step 11) is the executor's closing step, not part of this
goal.

## Spec compliance

Reviewed at planning against `main@origin` (`2e8cca508698d4a7717e9fa8f7920d5d01cb91f5`) via
`scripts/spec-for crates/farhelm-helm/src/ssh/tailscale.rs` and `scripts/spec-for --part hosts-connection` (unsharded;
one draft `R-4B4CD` summary repair applied verbatim below). During execution, run the spec-compliance review per
`plans/.agents/executing.md`, "Executing one plan", steps 8 and 11 (for this one-PR plan, one review commissioned for
both scopes satisfies both steps) and handle any follow-up strictly under `.agents/spec-compliance-review.md`,
"Repeating a review". Any rule change not listed under `### Must change` below that qualifies under
`.agents/spec-compliance-review.md`, "Rules that need the maintainer", is a block (step 10). Verified local text and
spec corrections do not restart ordinary code review, scope reassessment, or unaffected runtime checks.

### Must honor

- `R-FQ3VN` (`CONTRACT/hosts-connection.md`): Keep Tailscale SSH host-key verification pinned to Tailscale-advertised
  keys without touching user `known_hosts` files.
- `R-B9B3D` (`crates/farhelm-helm/src/client/CONTRACT.md`): Keep stopping before SSH runs when Tailscale cannot resolve
  a peer or advertised host key.
- `R-8MSQJ` (`crates/farhelm-helm/src/client/INTERNALS.md`): Keep distinct Tailscale supervisor and provisioning master
  names incorporating address, advertised keys, and network path (`proxy` in `socket_scope`).
- `R-NT5TW`, `R-725N9`, `R-SC3MG` (`crates/farhelm-helm/src/client/INTERNALS.md`): Keep private control-directory
  allocation, basename record validation, and published-socket retirement compatible across `socket_scope` generations.
- `R-HG9BC`, `R-HMDVC` (`CONTRACT/hosts-connection.md`, `crates/farhelm-helm/src/provisioning/CONTRACT.md`): Keep
  Uninstall peer comparison (`same_peer`) consistent across planning and confirmation.
- `R-07TAA`, `R-J37MS`, `R-R70J7` (`crates/farhelm-helm/src/client/CONTRACT.md`, `CONTRACT/security.md`): Keep all SSH
  connection overrides and `--` before the destination intact.
- `R-3EAYV`, `R-8VFFN` (`CONTRACT/global.md`, `CONTRACT/hosts-connection.md`): Ensure the emitted `ProxyCommand` works
  under OpenSSH 7.6+ (`exec <command>`) in both `bash` and `zsh` login shells without relying on `PATH` for a wrapper
  utility.
- `R-039HR`, `R-EF0DR` (`CONTRACT/global.md`): Continue refusing non-UTF-8 Tailscale executable paths, `${`, and control
  characters in `proxy_option`.
- `R-WKWRY` (`crates/INTERNALS.md`): Keep `cargo clippy --all-targets -- -D warnings` green.

### Must change

Both edits below follow directly from the maintainer's settled behavior and require no separate maintainer confirmation
under `.agents/spec-compliance-review.md`, "Rules that need the maintainer". Both are carried in PR 1 alongside the code
and test changes.

1. **`R-8NGCK`** (`CONTRACT/hosts-connection.md`) — follows directly from settled behavior:
   - **Current summary:**
     `The helm resolves a Tailscale host's node through Tailscale on its own machine; the destination is a node name, Tailscale DNS name or Tailscale IP, with an optional SSH login.`
   - **Planned summary:**
     `The helm resolves a Tailscale host's node through Tailscale on its own machine (including a macOS Tailscale.app install with no CLI wrapper on PATH); the destination is a node name, Tailscale DNS name or Tailscale IP, with an optional SSH login.`
   - **Current detail:** _(empty body;
     `enforced_by: test:crates/farhelm-helm/src/ssh/tailscale.rs::finds_peers_by_ip_and_name`)_
   - **Planned detail:**
     `On macOS, a GUI-only /Applications/Tailscale.app installation with no tailscale CLI binary or wrapper on PATH works without a terminal environment or login-shell PATH lookup.`
     (formatted with backticks on `/Applications/Tailscale.app`, `tailscale`, `PATH`), with `enforced_by:` updated to
     list `test:crates/farhelm-helm/src/ssh/tailscale.rs::finds_peers_by_ip_and_name`,
     `test:crates/farhelm-helm/src/ssh/tailscale.rs::discovers_executable_cli`, the new `TAILSCALE_BE_CLI=1` unit tests,
     and `review`.

2. **`R-4B4CD`** (`crates/farhelm-helm/src/client/CONTRACT.md`) — follows directly from settled behavior:
   - **Current summary:**
     `With Tailscale on, each SSH boundary resolves the peer with a bounded local tailscale status --json, and OpenSSH verifies the host key against a private known-hosts snapshot under the helm's state directory.`
   - **Planned summary:**
     `With Tailscale on, each SSH boundary resolves the peer with a bounded local tailscale status --json and reaches userspace peers via tailscale nc (falling back to /Applications/Tailscale.app/Contents/MacOS/Tailscale on macOS and unconditionally setting TAILSCALE_BE_CLI=1 on every Tailscale child), and OpenSSH verifies the host key against a private known-hosts snapshot under the helm's state directory.`
   - **Current detail:**
     `Beyond R-8NGCK and R-FQ3VN (the helm resolves a Tailscale host through Tailscale on its own machine and checks its key against Tailscale's advertised keys): enabling the bit makes each SSH boundary prepare its access from a bounded local tailscale status --json request. OpenSSH receives the resolved address and verifies the host key against an immutable, private known-hosts snapshot under the helm's state directory. OpenSSH still reads its config for credentials and ports. In Tailscale's userspace networking mode, OpenSSH reaches the peer through tailscale nc.`
   - **Planned detail:**
     `Beyond R-8NGCK and R-FQ3VN (the helm resolves a Tailscale host through Tailscale on its own machine and checks its key against Tailscale's advertised keys): enabling the bit makes each SSH boundary prepare its access from a bounded local tailscale status --json request. Discovery checks PATH for tailscale and, on macOS, falls back to /Applications/Tailscale.app/Contents/MacOS/Tailscale. OpenSSH receives the resolved address and verifies the host key against an immutable, private known-hosts snapshot under the helm's state directory. OpenSSH still reads its config for credentials and ports. In Tailscale's userspace networking mode, OpenSSH reaches the peer through tailscale nc. Every Tailscale child invocation (status --json and nc) unconditionally sets TAILSCALE_BE_CLI=1, regardless of whether the executable came from PATH or the macOS app-bundle fallback and independent of login-shell PATH discovery, so a unified macOS Tailscale.app binary runs in CLI mode without a wrapper or terminal variables.`
     (with backticks matching the file's style), and `enforced_by:` updated (keeping leading `/` on `test:/crates/...`)
     to include `finds_peers_by_ip_and_name`, `discovers_executable_cli`, `prepares_private_key_snapshots`, the two new
     `TAILSCALE_BE_CLI=1` unit tests, and `review`.

### Concern answers

- **`R-3BX7G` (supervisor wire):** no — only local `tailscale` child env and local OpenSSH `ProxyCommand` change.
- **`R-6D400` (terminal/agent hosts & snapshots):** no — neither host crate is touched.
- **`R-RDJKN` (release site & feedback):** no — no network endpoint changes.
- **`R-ZM4W8` (persisted state / restart survival):** no — no schema, file format, or state-directory layout changes; in
  userspace mode (`TUN=false`), `socket_scope` hashes `proxy` into a fresh master socket name inside the unchanged
  control-directory layout, and `sockets_in` (`R-725N9`) still retires earlier masters.
- **`R-QMPWJ` (older sessions / resumed conversations):** no — no session or conversation path changes.
- **`R-C5698` (installer / updater / release layout):** no — no packaging or release-site changes.
- **Older/newer component wire/persisted format/default:** no.
- **Survives restart of helm/supervisor/desktop or running session after update:** no (userspace master retirement stays
  compatible via `R-725N9`).
- **Installer/updater layout, Mac bundle, or release site:** no.
- **CLI surface agents are taught or what an agent sees in its terminal:** no.
- **Outbound connection, credential flow, trust decision, or destructive action:** no — invokes the same local
  `tailscale` binary with `TAILSCALE_BE_CLI=1`; host-key verification (`R-FQ3VN`) and SSH overrides (`R-07TAA`,
  `R-J37MS`) are unchanged.
- **Per-harness or per-provider branch outside `AGENTS.md` Code rules:** no.

## Release note

Tailscale hosts now work even if the desktop app is the only Tailscale you have installed on your laptop. Previously, it
would only work if you had the Tailscale CLI on PATH.
