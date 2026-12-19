# Drift tests for remote `BROWSER` opener integration

## Goal

Add an opt-in, zero-API-cost drift test category `browser_opener` under
`crates/farhelm/tests/e2e/real_agent_capture/drift/` verifying how real `codex` and `claude` CLIs on Linux invoke
Farhelm's remote `BROWSER` opener (`R-S89FH`, `R-B3YMF`, `R-C9DAM`), and fix `scripts/run-harness-drift.py` so drift
runs started inside a remote Farhelm session scrub ambient `BROWSER`.

Verbatim TODO entry addressed (remove from `TODO.md` in the PR):

> - **Drift tests: remote `BROWSER` opener integration.** Verify how real agent CLIs on Linux — especially Codex and
>   Claude Code, which differ in whether they accept a command template or only a single executable path — invoke
>   Farhelm's remote `BROWSER` opener.

### Acceptance criteria

- `scripts/run-harness-drift.py::child_environment` strips ambient `BROWSER` (matching `FARHELM_*`), with unit test
  coverage in `scripts/test-run-harness-drift.py`, and `.agents/validation.md` / `.agents/run-all-tests.md` updated if
  their runner descriptions change (`AGENTS.md`, "Tests and validation").
- `SupervisorClient::set_browser_forwarding` is exposed as `pub` in `crates/farhelm-helm/src/client.rs` (zero wire or
  runtime change) and `DriftEnv.sup` is widened to `&'a Arc<Supervisor>` so `browser_opener.rs` reuses
  `agent_relay::connect_helm` + `agent_relay::ScriptedHandler::answering(AgentReply::UrlOpened {})` directly without
  duplicating a relay handler.
- `crates/farhelm/tests/e2e/real_agent_capture/drift/browser_opener.rs` is registered in `drift/mod.rs` via
  `drift_cases!` for `Codex` and `Claude` and is strictly independent of any ambient `BROWSER` in the Rust test
  process's environment (honoring `R-9T9EZ`, never mutating the test process's own env vars): each session runs via a
  clean `SupervisorSeams::launch_shell` wrapper that runs `unset BROWSER` before executing the login command (so
  `farhelm internal launch` sees `BROWSER` unset and injects `LaunchSpec.browser_command`, even under direct
  `cargo test -- --ignored` inside a remote Farhelm session) and isolates `HOME` / `CODEX_HOME` / `CLAUDE_CONFIG_DIR` in
  fresh empty temp directories.
- **`drift_codex`**: Launches `codex login` (zero API cost, plain command launch without `{farhelm_args}` so
  `--no-daemon`/`app-server` probes do not interfere while exercising `R-BCPHA`'s shim `BROWSER` injection), verifies
  `ScriptedHandler` receives `AgentVerb::OpenUrl { url }` matching the authorization URL printed by `codex login`
  verbatim, and deletes the session so the local OAuth callback listener is reaped (`R-P137J`, `R-6EZDQ`).
- **`drift_claude`** (contract-verification mode against `R-C9DAM`): Launches `claude auth login` (zero API cost) in an
  isolated private `HOME` and `CLAUDE_CONFIG_DIR`:
  - Under Farhelm's shipped `BROWSER="<abs-farhelm> agent open-url -- %s"` template, if Claude Code still fails to reach
    `AgentVerb::OpenUrl`, runs a single-executable control script as `BROWSER` to prove Claude _does_ invoke `BROWSER`
    when it is a plain executable path (preventing a vacuous negative check) and passes as `R-C9DAM` still holding.
  - If a newer Claude Code honors Farhelm's `%s` template and delivers the printed authorization URL to
    `AgentVerb::OpenUrl`, fails loudly as positive drift so `R-C9DAM` can be retired.
  - Deletes every created session so any local OAuth listener is reaped.
- Non-ignored unit tests cover `HARNESSES` exhaustiveness (`R-48XTJ`), URL extraction/matching, and `R-9T9EZ` ambient
  `BROWSER` independence (proving the clean `launch_shell` `unset BROWSER` lets `LaunchSpec.browser_command` inject even
  when an outer `BROWSER` is present, without mutating test-process env).
- Live `scripts/run-harness-drift.py --no-upgrade --category browser_opener` passes for both `codex` and `claude` (or
  cleanly reports positive drift if installed Claude already honors templates; see Unattended fallback).
- `docs/harness-drift-tests.md` documents `browser_opener` and `nt-15` is removed from `TODO.md`.

## Decisions already made

Settled with the maintainer on 2026-12-19:

1. **Claude Code oracle (`R-C9DAM`):** Contract-verification mode — verify current `R-C9DAM` behavior (using a
   single-executable control script so the negative check is non-vacuous) and fail loudly on positive drift if Claude
   starts honoring `%s` templates. Do **not** expand scope to change Farhelm's `BROWSER` mechanism to a wrapper shim.
2. **Harness scope:** Cover **Codex and Claude Code** only (matching the TODO).
3. **No `xdg-open` sanity check:** Omitted (unrequested and fragile under desktop `DISPLAY` / `XDG_CURRENT_DESKTOP`).
4. **Per-PR review gate:** Fresh-context **Opus 5.5 at high effort** with the general review charter below.
5. **Release note:** `No release note needed.`

## Implementation outline and requirement sources

Requirements come from three distinct sources: (a) the maintainer's verbatim TODO entry and 2026-12-19 settled decisions
above, (b) binding repository constraints in `CONTRACT/`, `INTERNALS.md`, `crates/SHARED/agent-relay.md`, and module
contracts listed under `## Spec compliance`, and (c) planner-proposed implementation choices below.

Reuse existing mechanisms rather than duplicating them:

- Reuse `crates/farhelm/tests/e2e/agent_relay.rs::connect_helm` and
  `agent_relay::ScriptedHandler::answering(AgentReply::UrlOpened {})` directly (by widening `DriftEnv.sup` from
  `&'a Supervisor` to `&'a Arc<Supervisor>` — 1 line — and making `SupervisorClient::set_browser_forwarding` `pub` — 1
  token — instead of adding a raw-frame helper or duplicate recording handler).
- Use a clean `SupervisorSeams::launch_shell` wrapper that runs `unset BROWSER` before executing `-c` (satisfying
  `R-9T9EZ` on direct `cargo test` runs without modifying test-process env vars or adding a new `SupervisorSeams` field;
  note that `agent_command_with_browser` runs inside `farhelm internal launch` after login-shell startup per `R-BCPHA`,
  so unsetting `BROWSER` in the clean `launch_shell` guarantees `std::env::var_os("BROWSER")` is `None` when
  `LaunchSpec.browser_command` is applied). If a helper for clean `-l -i -c` `launch_shell` already exists in
  `drift/mod.rs` (for example, if `drift-credential-delivery` landed first), reuse it rather than duplicating it.

### Single PR (`plan/drift-browser-opener/01-browser-opener-drift`)

Touched paths: `scripts/run-harness-drift.py`, `scripts/test-run-harness-drift.py`, `crates/farhelm-helm/src/client.rs`
(1-token `pub` visibility on `set_browser_forwarding`), `crates/farhelm/tests/e2e/real_agent_capture/drift/mod.rs`,
`crates/farhelm/tests/e2e/real_agent_capture/drift/browser_opener.rs` (new, automatically owned by `crates/farhelm` —
non-`mixed` directory), `docs/harness-drift-tests.md`, `.agents/validation.md` and `.agents/run-all-tests.md` (if runner
change updates their descriptions), and `TODO.md`.

- **Runner scrub (`scripts/run-harness-drift.py`, `scripts/test-run-harness-drift.py`):**
  - Strip `BROWSER` in `child_environment` and add a unit test in `scripts/test-run-harness-drift.py`.
- **Test-harness seam (`crates/farhelm-helm/src/client.rs`, `drift/mod.rs`):**
  - Change `SupervisorClient::set_browser_forwarding` from `pub(crate)` to `pub` (matching sibling e2e-used methods like
    `start_for_host`; zero wire or runtime change).
  - Widen `DriftEnv.sup` to `&'a Arc<Supervisor>` so `browser_opener.rs` can call
    `agent_relay::connect_helm(env.sup, handler)` and `helm.set_browser_forwarding(true).await` before creating
    sessions.
- **`browser_opener` drift category (`drift/browser_opener.rs`):**
  - Build isolated fresh `HOME` + `CODEX_HOME` (no `auth.json`) / `CLAUDE_CONFIG_DIR` via `farhelm_teststate::tempdir()`
    and a clean `seams.launch_shell` that unsets `BROWSER` (for template runs) or sets `BROWSER` explicitly to a single
    executable control script (for Claude's control check, honoring `R-PN7QM` precedence).
  - `drift_codex`: run `codex login` as a plain command launch (no `{farhelm_args}`), wait for `ScriptedHandler` to
    capture `AgentVerb::OpenUrl { url }` (do not wait for `codex login` to exit per `R-B3YMF`), assert exact equality
    with the URL printed by `codex login`, and delete the session to reap the OAuth callback listener.
  - `drift_claude`: run `claude auth login` in isolated `HOME` + `CLAUDE_CONFIG_DIR`. Under Farhelm's template, verify
    against `R-C9DAM`: if no `OpenUrl` arrives within a short bounded wait after Claude prints its authorization URL,
    run the single-executable control script to confirm Claude invokes a single-path `BROWSER` with the authorization
    URL and pass; if Farhelm's template _does_ reach `AgentVerb::OpenUrl`, fail loudly as positive drift reporting the
    observed Claude version so `R-C9DAM` can be retired. (Note: if live verification during execution discovers that
    currently installed Claude Code on this host already honors `%s` templates, do not silently rewrite `R-C9DAM` or
    weaken the test — report that finding cleanly and block under step 10 so the maintainer decides whether to retire
    `R-C9DAM`.)
  - Add non-ignored unit tests covering `HARNESSES` exhaustiveness (`R-48XTJ`), URL extraction, and `R-9T9EZ` ambient
    `BROWSER` independence.
  - Note on `spec-for check --warnings`: do **not** add `open-url-and-tunnels`, `harness-claude`, or `harness-codex` to
    `crates/farhelm/CONTRACT.md`'s `implements` (`crates/farhelm` tests rather than implements them).
- **Docs & TODO:**
  - Document `browser_opener` in `docs/harness-drift-tests.md`, update `.agents/validation.md` and
    `.agents/run-all-tests.md` if needed for the runner change, and remove `nt-15` from `TODO.md`. Never edit
    `website/src/content/docs/` or `scripts/docs-shots/`.

## Scope reassessment

Before implementing a substantial departure from the outline, run a fresh-context review at the executing agent's own
model and effort using the following charter verbatim, supplying the original request, settled decisions, outline,
current diff, and proposed departure (what changed, why it is necessary, and which simpler alternative was ruled out):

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

Repeated corrective reviews of the same component also require reassessing its necessity before another repair round.
Give any same-model sub-agents bounded units within the outline; unapproved new mechanisms are outside their task.

## The checkout

This goal runs inside the checkout the executing session runs in, identified by the GitHub repository `scode/farhelm`
(never by local path). The checkout is the nearest Git worktree or jj workspace containing the session's working
directory. Confirm first that the nearest checkout has a remote pointing to `scode/farhelm`; if not, stop before the
resume protocol, write nothing, and report the mismatch. Every project path in this goal is relative to that checkout's
root.

## Resume protocol

Right after confirming the checkout and claiming the plan per `plans/.agents/executing.md`, "Executing one plan", step
5, resolve the plan's record directory via `cargo xtask records path plan/drift-browser-opener`
(`plans/.agents/outside-files.md`, "Files outside the repository") and invoke the `agent-resumeable` skill with that
record's `log.md`. If `log.md` already exists or open `plan/drift-browser-opener/*` PRs exist on GitHub, read the entire
log, open PRs, and any `## Decisions` section and complete step 7's resume check before working; otherwise start fresh.

## Execution mode

This goal runs in explicit **no-workhorse mode**. No unit of the executing agent's own decomposition may go to a weaker
model or a lower effort than the executing session's own. Invoking, loading, or following `scode-galaxy-brain` or
`scode-model-routing` is forbidden at any point (if `scode-galaxy-brain` is already active, stop it immediately).
Same-model, same-effort sub-agents are allowed at the executing agent's judgment when likely to finish sooner without
costing quality; concurrent writers may use separate worktrees or jj workspaces merged back by the executing agent,
which owns the `jjstack` stack and every PR. Launch any model unavailable natively via `scode-harness-shellout`.

The required sub-agents listed in `plans/AGENTS.md`, "Sub-agents this file requires" (resume check, cold reads of
Blocked questions and reports, spec-compliance review, and the holistic step-11 user-facing text review when
user-visible in-app wording changes), are explicitly exempt from any delegation restriction and are never routed through
galaxy-brain.

## PR discipline

Follow the `jjstack` skill and `plans/.agents/executing.md`, "Executing one plan":

- Build on the step-6 base (`main@origin`, or the plan's own open PRs when resuming — never another plan's PRs), and do
  not rebase onto `main@origin` mid-stack or before delivery (`plans/.agents/executing.md`, steps 6, 8, and 11).
- Use bookmark `plan/drift-browser-opener/01-browser-opener-drift`. Keep the PR as a draft; never mark it ready and
  never merge.
- Restructure the PR cleanly instead of stacking fixup commits on top. Never edit `plans/`.
- Follow `AGENTS.md`, "Conventional Commits" (use `test:` type — no changelog fragment needed since internal drift tests
  only), "Changelog fragments", and "Tests and validation" (plus `.agents/test-authoring.md`,
  `.agents/test-evidence.md`, `.agents/validation.md`, and `docs/harness-drift-tests.md`).

## Review gate

Before finishing the PR, run a fresh-context review at **Opus 5.5 at high effort** (explicit model and effort demand,
launched natively if available or via `scode-harness-shellout`; do not hardcode a launch command here) with this
complete general review charter:

> Review the PR's changes for general correctness (bugs, unhandled cases, broken invariants, wrong behavior against the
> goal's acceptance criteria), design (whether the shape of the change fits the codebase and the goal, and whether a
> simpler shape would), and idiomatic code for the languages involved. Report findings to the named output file, most
> severe first, with the file, the quoted code, what is wrong, and the smallest fix. Edit nothing and touch no VCS
> state.

Supply the full charter, the checkout root (resolved at run time), the commit range or bookmark, the output findings
file path in the executor's scratch directory, and the full verbatim text of `.agents/test-authoring.md`. Address
findings before running the PR's spec-compliance review (for a genuine one-PR plan, one spec review commissioned for
both step 8 and step 11 scopes satisfies both steps per `plans/.agents/executing.md`, step 8).

## Resource watchdog

Right after the resume protocol and before any delegation, start the `scripts/watchdog` Deno script bundled next to the
`scode-build-goal` skill's `SKILL.md` (resolve its path with `realpath` at run time; do not write a custom watchdog).
Place its status file at `farhelm-plan-drift-browser-opener-watchdog.json` in the parent directory of the executing
checkout (never inside the `plan/drift-browser-opener` record directory, per `plans/.agents/outside-files.md`).

- **Watched paths (`--path`):** the executing checkout root, `$HOME`, `/tmp`, the parent directory holding the status
  file, the executing session's scratch directory, and any worktree or build directory created on another filesystem.
  Interval: 60 seconds; use the script's default alert thresholds.
- **Verification and harness mode:** Follow `scode-build-goal`'s "Resource watchdog" verification, Claude Code / Codex /
  Fallback wiring, alert handling, and lifecycle rules (`watchdog check` before every workload launch and at natural
  boundaries; stop owned monitors at close).

## Decision logging

Log major design and implementation decisions (including the observed Claude Code 2.1.x behavior on template vs single
executable `BROWSER`) in the `plan/drift-browser-opener` working log with a scannable `DECISION` label.

## Unattended fallback

The executor runs unattended and never asks the maintainer anything in conversation — no questions, no harness question
prompts, no offers of extra work, and no turns waiting for confirmation (`plans/AGENTS.md`, "Unattended means no
questions"). Resolve routine implementation forks within the agreed scope and log consequential choices as `DECISION`.
If live execution discovers that currently installed Claude Code now honors Farhelm's `%s` template (positive drift
against `R-C9DAM`), or if a material scope expansion, weakened guarantee, omitted requirement, or unlisted
maintainer-gated rule change arises without an agreed fallback, push consistent work and block per
`plans/.agents/executing.md`, "Executing one plan", step 10. Record things the maintainer should know and possible
follow-ups in the final report.

## Done criterion

The goal is achieved when the draft PR exists on GitHub, has passed its Opus 5.5 high review gate, Python runner tests,
non-ignored Rust unit tests, live zero-cost `browser_opener` drift verification on Codex and Claude, and spec-compliance
review, and satisfies the acceptance criteria and any `## Decisions` entries. Delivering the report is the executor's
closing step (step 11–12), not part of the goal.

## Spec compliance

Reviewed at planning across Group A (lead: planned paths) and Group B (non-lead: `--part open-url-and-tunnels`,
`--part harness-claude`, `--part harness-codex`); joined lists below. Follow `plans/.agents/executing.md`, "Executing
one plan", steps 8 and 11, and `.agents/spec-compliance-review.md`, "Repeating a review" during execution. An unlisted
rule change that qualifies under `.agents/spec-compliance-review.md`, "Rules that need the maintainer" is a block (step
10). Verified local text and spec corrections do not restart ordinary code review, scope reassessment, or unaffected
runtime checks.

### Must honor

- `R-9T9EZ` (`crates/farhelm-supervisor/src/launch/INTERNALS.md`, not routed): Rust tests in `browser_opener.rs` must
  stay independent of any ambient `BROWSER` in the test process's environment without mutating process env (using the
  clean `launch_shell` `unset BROWSER` wrapper before `farhelm internal launch`).
- `R-S89FH`, `R-PN7QM`, `R-EEXD3`, `R-BYMTZ`, `R-B3YMF`, `R-P137J`, `R-VNDSJ`, `R-5Q2Z8`, `R-WD0ER`, `R-V3N05`,
  `R-6D18Q` (`CONTRACT/open-url-and-tunnels.md`): Exercise the shipped remote-only `BROWSER` forwarding and
  `farhelm agent open-url` without relaxing URL validation, inherited-`BROWSER` precedence, path-safety rejection,
  approval/opener boundaries, or non-forwarding of localhost login callbacks; intercept `OpenUrl` at `ScriptedHandler`
  without opening any real browser.
- `R-C9DAM` (`CONTRACT/harness-claude.md`): Verify Claude Code's Linux `BROWSER`-as-executable known gap with a
  single-executable control script and fail loudly as positive drift if Claude starts honoring Farhelm's `%s` template.
- `R-7GQP7` (`CONTRACT/harness-claude.md`) and `R-RA9ED`, `R-07Q6M`, `R-T7RS3` (`CONTRACT/harness-codex.md`): Keep
  Claude and Codex launch/auth contracts unchanged and isolate private temp homes so real user credentials are never
  touched.
- `R-BCPHA`, `R-KG8T1`, `R-RRG5H`, `R-ZBF29`, `R-6G6MQ`, `R-EMBB6` (`crates/farhelm-supervisor/src/launch/CONTRACT.md`),
  `R-65KE4` (`crates/farhelm-supervisor/src/launch/INTERNALS.md`), and `R-C1KZ2`
  (`crates/farhelm-supervisor/src/service/core/host_launch/CONTRACT.md`): Preserve final-assembly `BROWSER` injection,
  inherited-`BROWSER` precedence (including empty values), path filtering, and child env layering.
- `R-B9GGV`, `R-F2WFM`, `R-M1XH1`, `R-HEM2F`, `R-Z1YHJ`, `R-J8ZYZ`, `R-SJNQK` (`crates/farhelm-proto/CONTRACT.md`) and
  `R-7MK1E`, `R-3Y589`, `R-FVFYT`, `R-96PYD`, `R-AHEN3` (`crates/SHARED/agent-relay.md`): Keep `SetBrowserForwarding` /
  `BrowserForwardingSet` wire semantics, handshake ordering, and upward `AgentRequest` relay unchanged when exposing
  `SupervisorClient::set_browser_forwarding`.
- `R-J8PDG`, `R-TX2BM`, `R-7241Y` (`crates/farhelm/INTERNALS.md`), `R-DCQ1C`, `R-FYA95`, `R-GPRZM`
  (`crates/farhelm-supervisor/src/service/sweep/CONTRACT.md`), and `R-6EZDQ`, `R-690V3` (`CONTRACT/process-cleanup.md`):
  Keep all test files in isolated private temp homes, never modify real user vendor config, and delete every created
  session (even on panic/unwind) so OAuth callback listeners are reaped.
- `R-B7SE2`, `R-8F135`, `R-1W173`, `R-WKWRY` (`crates/INTERNALS.md`), `R-48XTJ` (`INTERNALS.md`), `R-RCF9H`, `R-X654M`
  (`CONTRACT/global.md`), `R-QR62Q` (`crates/farhelm-helm/CONTRACT.md`), and `R-ZZXEG`
  (`crates/farhelm/src/agent/CONTRACT.md`): Keep helm/supervisor decoupled over `farhelm-proto`, match `LaunchHarness`
  exhaustively in `browser_opener.rs`, ship no OAuth credentials, add no outbound connections or HTTP openers, keep
  `farhelm agent open-url` CLI unchanged, and keep `cargo clippy --all-targets -- -D warnings` green.

### Must change

None.

### Planning concern answers

- Root `INTERNALS.md` concern triggers (`R-3BX7G`, `R-6D400`, `R-RDJKN`, `R-ZM4W8`, `R-QMPWJ`, `R-C5698`): All **No**
  (making existing `SupervisorClient::set_browser_forwarding` `pub` changes zero wire messages, frames, or runtime
  behavior; everything else is opt-in drift test tooling and runner scrubbing).
- Path-independent checks: All **No** for product code.

## Release note

No release note needed.
