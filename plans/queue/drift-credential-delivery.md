# Drift tests for Claude and Codex HTTP endpoint credential delivery

## Goal

Add an opt-in, zero-API-cost drift test category `credential_delivery` under
`crates/farhelm/tests/e2e/real_agent_capture/drift/` that uses fresh isolated temporary directories (`CLAUDE_CONFIG_DIR`
and `CODEX_HOME`) and a local loopback HTTP/1.1 capture stub (`127.0.0.1:0`) to verify that real `claude` and `codex`
CLIs still honor Farhelm's generated API-endpoint credential configuration (both tokenized and tokenless) and send
requests to the configured `base_url` with the expected auth header (or no `Authorization` header when tokenless).
Strictly no OAuth or consumer subscription credential delivery or testing (`R-RCF9H`, `R-VRQS8`).

Verbatim TODO entry addressed (remove from `TODO.md` in the PR):

> - **Drift tests: environment and recipe credential delivery.** Using isolated Claude (`CLAUDE_CONFIG_DIR`) and Codex
>   (`CODEX_HOME`) directories and a local loopback stub HTTP endpoint (zero API cost), verify real Claude and Codex
>   CLIs still honor Farhelm's generated credential configuration and send requests to the configured `base_url` with
>   the expected auth header.

### Acceptance criteria

- New drift category `crates/farhelm/tests/e2e/real_agent_capture/drift/credential_delivery.rs` is registered in
  `drift/mod.rs` via `drift_cases!` for `Claude` and `Codex` and discovered by `scripts/run-harness-drift.py`.
- Both `drift_claude` and `drift_codex` run in fresh, empty temporary `HOME` and vendor config directories
  (`CLAUDE_CONFIG_DIR`, `CODEX_HOME`) using a clean `SupervisorSeams::launch_shell` wrapper that does not source user
  login-shell rc files (and **never** mirrors the maintainer's real `$HOME` or `~/.claude/` credentials, honoring
  `R-8SJ0X` and `R-7GQP7`).
- Both cases populate `<state_dir>/agent-credentials` (`recipe_credentials::host_file(env.state)`, mode `0600`) with
  Farhelm's `RecipeCredentials` snapshot format (`R-Q5FB2`, `R-ZCNA5`) and exercise the supervisor's real
  spawn/injection path through `DriftEnv` against a private loopback `127.0.0.1:0` HTTP/1.1 capture stub (zero upstream
  network / zero API cost):
  - `drift_claude`: seeds `{"hasCompletedOnboarding": true}` in `$CLAUDE_CONFIG_DIR/.claude.json` (`0600`), verifies
    tokenized delivery sends a request to `base_url` with the expected auth header for `ANTHROPIC_AUTH_TOKEN`, and
    verifies tokenless delivery (`ANTHROPIC_AUTH_TOKEN=""`) hits `base_url` cleanly without leaking a prior token.
  - `drift_codex`: uses an isolated `CODEX_HOME` **without `auth.json`** (confirming `requires_openai_auth = false`
    works on a clean host), exercises the real `codex app-server --listen stdio://` home probe + per-session
    `--profile farhelm-<session>-<generation>` TOML + `FARHELM_CODEX_ENDPOINT_TOKEN` env injection, verifies tokenized
    delivery sends a Responses API request (`wire_api = "responses"`) with `Authorization: Bearer <token>`, and verifies
    tokenless delivery (`has_token: false`, `R-0ZXXC`) sends a request with **no** `Authorization` header.
- Non-ignored unit tests cover `HARNESSES` exhaustiveness (`R-48XTJ`), the clean isolated launch-shell helper
  (preserving supervisor-injected `ANTHROPIC_BASE_URL`/`ANTHROPIC_AUTH_TOKEN`/`FARHELM_CODEX_ENDPOINT_TOKEN` while
  preventing inherited/rc-file `ANTHROPIC_API_KEY`/`OPENAI_API_KEY` leakage), and the loopback HTTP/1.1 stub (tokenized,
  tokenless, clean listener drop).
- Live `scripts/run-harness-drift.py --no-upgrade --category credential_delivery` passes for both `claude` and `codex`
  with zero upstream API calls.
- `docs/harness-drift-tests.md` documents `credential_delivery`, `scripts/run-harness-drift.py` (and
  `scripts/test-run-harness-drift.py`, plus `.agents/validation.md` and `.agents/run-all-tests.md` if runner behavior or
  tests change) is updated, and `nt-12` is removed from `TODO.md`.

## Decisions already made

Settled with the maintainer on 2026-12-19:

1. **Scope (OAuth removed; HTTP endpoints only):** Confirmed OAuth/consumer subscription login delivery is gone
   (`R-RCF9H`, `R-VRQS8`); test Claude and Codex HTTP endpoint forwarding only.
2. **Tokenized + tokenless coverage:** Test both tokenized and tokenless API endpoints for Claude Code and Codex.
3. **Per-PR review gate:** Fresh-context **Opus 5.5 at high effort** with the general review charter below.
4. **Release note:** `No release note needed.`

## Implementation outline and requirement sources

Requirements come from three distinct sources: (a) the maintainer's verbatim TODO entry and 2026-12-19 settled decisions
above, (b) binding repository constraints in `CONTRACT/`, `INTERNALS.md`, `crates/SHARED/agent-credentials.md`, and
module contracts listed under `## Spec compliance`, and (c) planner-proposed implementation choices below.

Reuse existing mechanisms without blurring contracts:

- Do **not** use `drift/private_config.rs::PrivateConfig::prepare_claude_trust` (it symlink-mirrors the maintainer's
  real `$HOME`/`~/.claude/` logins, conflicting with `R-8SJ0X`). Instead, use fresh `farhelm_teststate::tempdir()`
  directories and extract a tiny clean `-l -i -c` `launch_shell` wrapper helper (following `claude_trust_shell` without
  sourcing user rc files) in `drift/mod.rs` (or local to `credential_delivery.rs`).
- Split `prepare_private_codex_home_without_auth` (~3 lines) out of existing `drift/mod.rs::prepare_private_codex_home`
  so `DAEMON_SETTINGS` / `config.toml` setup is reused without duplicating it or planting a fake `auth.json`, and reuse
  `codex_home_launch_env`.
- Keep the minimal `tokio::net::TcpListener` HTTP/1.1 request-capture stub private inside `credential_delivery.rs` (no
  new third-party crate dependencies).

### Single PR (`plan/drift-credential-delivery/01-credential-delivery-drift`)

Touched paths: `crates/farhelm/tests/e2e/real_agent_capture/drift/credential_delivery.rs` (new, automatically owned by
`crates/farhelm` — non-`mixed` directory), `crates/farhelm/tests/e2e/real_agent_capture/drift/mod.rs`,
`scripts/run-harness-drift.py` (if budget entry added), `scripts/test-run-harness-drift.py` (if runner changed),
`.agents/validation.md` and `.agents/run-all-tests.md` (only if runner script/tests change, per `AGENTS.md`),
`docs/harness-drift-tests.md`, and `TODO.md`.

- **Loopback HTTP/1.1 capture stub (`drift/credential_delivery.rs`):**
  - Bind `127.0.0.1:0` with `tokio::net::TcpListener`, accept connections in a background task dropped cleanly on guard
    drop (`R-NVVVC`), read HTTP request line + headers (handling case-insensitive headers and bounded body/header
    sizes), record each captured request, and reply promptly with a small deterministic HTTP response (e.g.
    `401 Unauthorized` JSON or minimal error so the CLI stops quickly without retrying upstream or spending tokens).
- **Clean login-shell isolation (`drift/mod.rs` / `drift/credential_delivery.rs`):**
  - Validate UTF-8 temp paths (`R-039HR`). Construct a clean `seams.launch_shell` that pins `HOME`, `CLAUDE_CONFIG_DIR`
    or `CODEX_HOME`, and `DISABLE_AUTOUPDATER=1` without sourcing user rc files, unsets `ENV`, `BASH_ENV`, and
    potentially conflicting ambient vars (`ANTHROPIC_API_KEY`, `OPENAI_API_KEY`, `OPENAI_BASE_URL`), and **preserves**
    the supervisor-injected `ANTHROPIC_BASE_URL`, `ANTHROPIC_AUTH_TOKEN`, and `FARHELM_CODEX_ENDPOINT_TOKEN` (note:
    `RecipeCredentials::inject` runs into `ChildSpec.env` before the login shell spawns, so the clean shell must NOT
    unset those three managed variables).
- **`drift_claude` and `drift_codex` cases (`drift/credential_delivery.rs`):**
  - `drift_claude`: fresh `HOME` + `CLAUDE_CONFIG_DIR`, seed `$CLAUDE_CONFIG_DIR/.claude.json` (`0600`) with
    `{"hasCompletedOnboarding": true}`, write `recipe_credentials::host_file(env.state)` (`0600`), run a short prompt
    through `DriftEnv::with_session`, assert the stub receives the request at `base_url` with the expected auth header
    (tokenized sub-check) and without a stale token on empty `ANTHROPIC_AUTH_TOKEN=""` (tokenless sub-check).
  - `drift_codex`: fresh `HOME` + `CODEX_HOME` via `prepare_private_codex_home_without_auth` (no `auth.json`), write
    `recipe_credentials::host_file(env.state)` (`0600`) with
    `codex_endpoint: Some(CodexEndpoint { base_url, has_token: true })` and `FARHELM_CODEX_ENDPOINT_TOKEN`, launch via
    `DriftEnv::with_session`, submit a short prompt, assert a Responses API request with
    `Authorization: Bearer <token>`, then run the tokenless sub-check (`has_token: false`, no
    `FARHELM_CODEX_ENDPOINT_TOKEN`) asserting the stub receives a request with **no** `Authorization` header
    (`R-0ZXXC`).
  - Note on `spec-for check --warnings`: do **not** add `environments-credentials`, `harness-claude`, or `harness-codex`
    to `crates/farhelm/CONTRACT.md`'s `implements` (`crates/farhelm` tests rather than implements them).
- **Non-ignored unit tests, docs, and TODO:**
  - Add non-ignored unit tests for `HARNESSES` coverage (`R-48XTJ`), the clean `launch_shell` helper (`R-8SJ0X`), and
    the loopback HTTP stub.
  - Document `credential_delivery` in `docs/harness-drift-tests.md`, update `scripts/run-harness-drift.py` (and
    `.agents/validation.md` / `.agents/run-all-tests.md` if changed), and remove `nt-12` from `TODO.md`. Never edit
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
5, resolve the plan's record directory via `cargo xtask records path plan/drift-credential-delivery`
(`plans/.agents/outside-files.md`, "Files outside the repository") and invoke the `agent-resumeable` skill with that
record's `log.md`. If `log.md` already exists or open `plan/drift-credential-delivery/*` PRs exist on GitHub, read the
entire log, open PRs, and any `## Decisions` section and complete step 7's resume check before working; otherwise start
fresh.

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
- Use bookmark `plan/drift-credential-delivery/01-credential-delivery-drift`. Keep the PR as a draft; never mark it
  ready and never merge.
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
Place its status file at `farhelm-plan-drift-credential-delivery-watchdog.json` in the parent directory of the executing
checkout (never inside the `plan/drift-credential-delivery` record directory, per `plans/.agents/outside-files.md`).

- **Watched paths (`--path`):** the executing checkout root, `$HOME`, `/tmp`, the parent directory holding the status
  file, the executing session's scratch directory, and any worktree or build directory created on another filesystem.
  Interval: 60 seconds; use the script's default alert thresholds.
- **Verification and harness mode:** Follow `scode-build-goal`'s "Resource watchdog" verification, Claude Code / Codex /
  Fallback wiring, alert handling, and lifecycle rules (`watchdog check` before every workload launch and at natural
  boundaries; stop owned monitors at close).

## Decision logging

Log major design and implementation decisions (including the exact header observed from real Claude Code on tokenized
and tokenless endpoints) in the `plan/drift-credential-delivery` working log with a scannable `DECISION` label.

## Unattended fallback

The executor runs unattended and never asks the maintainer anything in conversation — no questions, no harness question
prompts, no offers of extra work, and no turns waiting for confirmation (`plans/AGENTS.md`, "Unattended means no
questions"). Resolve routine implementation forks within the agreed scope and log consequential choices as `DECISION`.
If a material scope expansion, weakened guarantee, omitted requirement, or unlisted maintainer-gated rule change arises
without an agreed fallback, push consistent work and block per `plans/.agents/executing.md`, "Executing one plan", step
10. Record things the maintainer should know and possible follow-ups in the final report.

## Done criterion

The goal is achieved when the draft PR exists on GitHub, has passed its Opus 5.5 high review gate, non-ignored unit
tests, live zero-cost `credential_delivery` drift verification on Claude and Codex, and spec-compliance review, and
satisfies the acceptance criteria and any `## Decisions` entries. Delivering the report is the executor's closing step
(step 11–12), not part of the goal.

## Spec compliance

Reviewed at planning across Group A (lead: planned paths + `--part environments-credentials`) and Group B (non-lead:
`--part harness-claude` + `--part harness-codex`); joined lists below. Follow `plans/.agents/executing.md`, "Executing
one plan", steps 8 and 11, and `.agents/spec-compliance-review.md`, "Repeating a review" during execution. An unlisted
rule change that qualifies under `.agents/spec-compliance-review.md`, "Rules that need the maintainer" is a block (step
10). Verified local text and spec corrections do not restart ordinary code review, scope reassessment, or unaffected
runtime checks.

### Must honor

- `R-RCF9H` (`CONTRACT/global.md`) and `R-VRQS8` (`CONTRACT/environments-credentials.md`): Never store, ship, or test
  agent vendor OAuth or consumer subscription login credentials; test API endpoint forwarding only with synthetic opaque
  test tokens.
- `R-8SJ0X` (`CONTRACT/environments-credentials.md`) and `R-7GQP7` (`CONTRACT/harness-claude.md`): Keep `drift_claude`
  and `drift_codex` strictly isolated in fresh empty temp `HOME` / `CLAUDE_CONFIG_DIR` / `CODEX_HOME` directories with a
  clean `launch_shell` (never mirroring real `$HOME`/`~/.claude` or sourcing user rc files) so host credentials never
  collide with Farhelm-supplied `agent-credentials`.
- `R-Q5FB2`, `R-ZCNA5` (`crates/SHARED/agent-credentials.md`): Write `<state_dir>/agent-credentials` via
  `recipe_credentials::host_file(env.state)` with mode `0600` and exact managed env names/shapes (`ANTHROPIC_BASE_URL` +
  `ANTHROPIC_AUTH_TOKEN` with `""` when tokenless for Claude; `codex_endpoint: { base_url, has_token }` +
  `FARHELM_CODEX_ENDPOINT_TOKEN` iff `has_token` for Codex).
- `R-MQEMM` (`CONTRACT/environments-credentials.md`), `R-QRTWV` (`CONTRACT/harness-codex.md`), `R-ZVWEX`, `R-SQYV8`,
  `R-FXQYA` (`crates/farhelm-supervisor/src/launch/CONTRACT.md`), and `R-C1KZ2`
  (`crates/farhelm-supervisor/src/service/core/host_launch/CONTRACT.md`): Exercise the supervisor's real
  `agent-credentials` snapshot read and env injection through `DriftEnv` unmodified.
- `R-RA9ED`, `R-T7RS3`, `R-V0VJX`, `R-0ZXXC`, `R-ZED3J` (`CONTRACT/harness-codex.md`), `R-ZW5KV`, `R-46AQ9`
  (`crates/farhelm-supervisor/src/agent_kind/CONTRACT.md`), and `R-R2YMX`, `R-JNRYZ`
  (`crates/farhelm-supervisor/src/launch/CONTRACT.md`): Exercise Codex's `--no-daemon`, real `codex app-server` home
  probe, per-session `0600` profile (`farhelm` provider, `wire_api = "responses"`, `requires_openai_auth = false`), and
  tokenless no-`Authorization`-header behavior without modifying `config.toml`.
- `R-BEPWX`, `R-DJAXT`, `R-3TB7V`, `R-83Q6H`, `R-H5FQP`, `R-40REP`, `R-AMEWY`, `R-7B6RE` (`CONTRACT/harness-claude.md`),
  `R-A1G8J`, `R-V7NRR` (`crates/farhelm-supervisor/src/agent_kind/CONTRACT.md`), `R-ZBF29`, `R-0FF8E`, `R-EMBB6`
  (`crates/farhelm-supervisor/src/launch/CONTRACT.md`), and `R-3BGMC`, `R-TD045`
  (`crates/farhelm-helm/src/credentials/CONTRACT.md`): Keep production onboarding seeding, trust rules, launch assembly,
  and secret-free diagnostics unchanged; place the test onboarding seed in `$CLAUDE_CONFIG_DIR/.claude.json` (`0600`).
- `R-4Z3DG` (`CONTRACT/environments-credentials.md`): Keep tokens out of command-line arguments and never read real user
  credentials from agent config files.
- `R-J8PDG`, `R-TX2BM`, `R-7241Y` (`crates/farhelm/INTERNALS.md`) and `R-039HR` (`CONTRACT/global.md`): Never write into
  or modify real user vendor config, delete every session via `DriftEnv::with_session`, and refuse non-UTF-8 paths.
- `R-48XTJ` (`INTERNALS.md`): Keep every `match` over `LaunchHarness` in `drift/credential_delivery.rs` exhaustive (no
  `_` arm) and touch no shared production code.
- `R-X654M` (`CONTRACT/global.md`), `R-MX8V1`, `R-2CQ24` (`CONTRACT/security.md`), `R-NVVVC`, `R-WT484`
  (`INTERNALS.md`), and `R-B7SE2`, `R-WKWRY` (`crates/INTERNALS.md`): Bind the test stub only on `127.0.0.1:0` inside
  the test harness with zero upstream calls, clean up sessions/tempdirs/listeners on exit and unwind, add no third-party
  dependencies, and keep `cargo clippy --all-targets -- -D warnings` green.

### Must change

None.

### Planning concern answers

- Root `INTERNALS.md` concern triggers (`R-3BX7G`, `R-6D400`, `R-RDJKN`, `R-ZM4W8`, `R-QMPWJ`, `R-C5698`): All **No**
  (opt-in drift tests and runner/docs only; zero production wire, schema, host, or installer changes).
- Path-independent checks: All **No** for product behavior (opened `CONTRACT/security.md` and
  `CONTRACT/environments-credentials.md` to confirm loopback stub and synthetic test tokens stay strictly inside test
  code).

## Release note

No release note needed.

## Decisions

### 2026-12-19: answer to a blocked question

The question, as the executor put it:

> Blocked on 2026-12-19 (claim ac8305).
>
> ### Claude Code asks for a login when the endpoint has no token
>
> A recipe can give Claude Code a custom API endpoint with no token. On a clean host, Claude Code 2.1.353 then shows
> “Not logged in · Please run /login” instead of sending the prompt to that endpoint. There is no request whose headers
> we can check. A user with a local server that needs no authentication cannot start a turn this way.
>
> The plan requires a request without an Authorization header from both agents. The new test uses the supervisor's
> normal launch path with a private home, no login and a loopback server. Claude sent the expected bearer token when
> configured. With an empty token it stopped before the Messages request, both after a tokenized launch and on a fresh
> first launch (runs `41b9a200-8502-4c73-901a-61b3af757963` and `1a070fec-42eb-4a97-bc7a-b00a8a17052e`). Codex 0.179.0
> sent both expected requests (run `38d573bb-fa5c-47ff-bef1-d06d64c2d1f2`). All 104 ordinary drift tests passed.
>
> Should the opt-in Claude check keep reporting this failure while a separate product change addresses tokenless
> endpoints, or should this plan wait for that change? I recommend keeping the failing check and allowing delivery with
> that one known failure. That gives us coverage now, but a full drift run will stay red until the issue is resolved.
> Waiting keeps the suite green and delays the other three checks. Supplying a dummy key or accepting the login prompt
> as success would leave the tokenless request untested.

The maintainer's answer:

### Answered by the landing monitor (2026-12-19)

The landing monitor answered this block on the maintainer's behalf under its standing delegation for blocks that are not
huge (`plans/.agents/landing.md`, "Answering blocks"). A later change of mind is a follow-up, not a reason to stop the
plan.

Keep the opt-in Claude tokenless check as written and deliver with that one known failure. The check is right: Farhelm
promises that a recipe can point Claude Code at an endpoint that needs no token, and on a clean host Claude Code 2.1.353
asks for a login instead. Reporting that is exactly what a drift test is for. Do not make the check pass by supplying a
dummy key or by treating the login prompt as success, and do not wait for a product fix.

What this means for the plan:

- The acceptance criterion that the live `credential_delivery` run passes for both agents is waived for the Claude
  tokenless case only. Every other case (Claude tokenized, both Codex cases) must still pass live.
- Make the failure easy to recognize for whoever runs the drift suite next: the test's documentation and its failure
  message say that a login prompt with an empty token is the known Claude Code behavior found on 2026-12-19, not a
  harness fault.
- The report's "things you should know" states the product gap in user terms (a user whose local Claude-compatible
  server needs no authentication cannot start a turn on a clean host), with the run ids, and its open questions say that
  a product change for tokenless Claude endpoints is still needed. The monitor records this decision for the maintainer
  to revisit.
