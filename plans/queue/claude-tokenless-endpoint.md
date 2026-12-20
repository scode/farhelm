# Goal: Fix Claude Code tokenless custom endpoints (`claude-tokenless-endpoint`)

Make tokenless Claude Code API endpoints work on clean hosts so Claude Code sends `POST /v1/messages` instead of
stopping at `Not logged in · Please run /login`, converge already-provisioned tokenless hosts on reconnect, and bring
the Claude tokenless credential-delivery drift check to passing.

## Source TODO entry (verbatim)

- **Revisit delivering the credential drift tests with Claude's tokenless check failing.** On 2026-12-19 the landing
  monitor answered a block on your behalf: on a clean host, Claude Code 2.1.353 asks for a login instead of sending a
  prompt to a custom endpoint configured with no token, so a user whose local Claude-compatible server needs no
  authentication cannot start a turn. The plan keeps its opt-in Claude tokenless drift check as written and delivers
  with that one known failure, so a full drift run stays red until Farhelm handles tokenless Claude endpoints; the other
  three credential checks must pass live. The alternatives were holding the plan until a product change for tokenless
  Claude endpoints lands, or making the check pass with a dummy key or by accepting the login prompt, which would leave
  the tokenless request untested. The product change itself is still needed. From plan `drift-credential-delivery`.

## Decisions already made

1. **Tokenless Claude placeholder (`ANTHROPIC_AUTH_TOKEN = "farhelm-tokenless"`):** Settled with the maintainer
   (2026-12-19) after live probing Claude Code 2.1.353 in both headless (`-p`) and interactive TUI
   (`--permission-mode auto`) modes. Claude Code treats unset, empty (`""`), or whitespace-only `ANTHROPIC_AUTH_TOKEN`
   as signed out and prompts for `/login`; `ANTHROPIC_API_KEY` triggers an interactive custom-key confirmation dialog in
   TUI mode; and Claude Code has no flag to omit `Authorization` for direct `ANTHROPIC_BASE_URL` endpoints. Setting
   `ANTHROPIC_AUTH_TOKEN` to the fixed non-empty placeholder `farhelm-tokenless` skips both prompts and sends
   `POST /v1/messages` with `Authorization: Bearer farhelm-tokenless` and no `x-api-key`. Endpoints configured as
   tokenless must ignore that `Authorization` header (accepted caveat, unlike Codex's `R-0ZXXC`).
2. **Spec rule updates confirmed with the maintainer:** Updating `R-ZCNA5` in `crates/SHARED/agent-credentials.md` and
   adding the new tokenless-Claude rule in `CONTRACT/harness-claude.md` were explicitly approved on the planning
   questions page (2026-12-19). Record both maintainer confirmations in `spec-lore/crates/HISTORY.md` and
   `spec-lore/HISTORY.md` (`R-SMCM7`).
3. **No extra bearer-token TODO:** Confirmed with the maintainer that named user-provided bearer tokens via
   `Settings → Credentials` → `ANTHROPIC_AUTH_TOKEN` already work today, so no additional TODO entry is filed.
4. **Per-PR review gate:** Single fresh-context **Opus 5.5** agent at **high** effort with the general review charter
   below.
5. **Delegation mode:** Explicit no-workhorse mode.

## Implementation outline and requirement sources

### Requirement sources

- **User request & settled decisions:** Probe and fix Claude Code refusing turns on clean hosts with tokenless custom
  endpoints by sending `ANTHROPIC_AUTH_TOKEN = "farhelm-tokenless"`, update the credential drift check so all 4 checks
  pass live, and remove the covered `TODO.md` entry.
- **Binding repository constraints:** `R-RCF9H` (no vendor OAuth/subscription credentials), `R-4GJDX` & `R-WTKZZ`
  (recipes and ordinary SSH hosts keep optional tokenless API endpoints), `R-4Z3DG` (never read/log/argv credentials),
  `R-Q5FB2` / `R-WPGZ2` / `R-5XH5Y` (private 0600 `agent-credentials` snapshot), `R-27A42` (`farhelm-common` boundary:
  keep helm-only constants out of `farhelm-common`), `R-FZTH7` & `R-D550Q` (schema stamp-invalidation migrations on
  `hosts.tensorlake_credential_delivery`), `R-0ZXXC` (Codex tokenless continues omitting `Authorization`), `R-48XTJ`
  (exhaustive per-harness dispatch), `R-J8PDG` (drift tests never mutate user vendor config).
- **Planner-proposed implementation choices:**
  - Define `pub const CLAUDE_TOKENLESS_AUTH_TOKEN: &str = "farhelm-tokenless";` in
    `crates/farhelm-helm/src/provisioning/agent_endpoints.rs` and re-export it under `#[cfg(feature = "test-seams")]` in
    `crates/farhelm-helm/src/lib.rs` (keeping `crates/farhelm-common/src/recipe_credentials.rs` untouched per `R-27A42`,
    since the supervisor never inspects `ANTHROPIC_AUTH_TOKEN`).
  - Converge existing already-stamped tokenless Claude hosts (both recipe hosts and ordinary SSH hosts) via a small
    `helm.db` schema migration step in `crates/farhelm-helm/src/store.rs` (taking the next `SCHEMA_VERSION` above
    `main@origin` — currently 111, renumbered cleanly at rebase if `main` advances), setting `$.claude_environment` to
    `NULL` only where `json_valid(tensorlake_credential_delivery)` and
    `json_type(tensorlake_credential_delivery, '$.claude_environment.Endpoint') IS NOT NULL` and
    `json_extract(tensorlake_credential_delivery, '$.claude_environment.Endpoint.credential') IS NULL` (without
    filtering on `tensorlake_sandbox IS NOT NULL`, so ordinary SSH hosts converge too). This reuses the exact Schema 109
    stamp-invalidation pattern (`R-FZTH7` / `R-D550Q`) and leaves `EndpointStamp` and `Record` free of permanent
    migration flags.

### Planned work (1 PR)

- **PR 1 (`plan/claude-tokenless-endpoint/01-claude-tokenless-placeholder`):**
  1. In `crates/farhelm-helm/src/provisioning/agent_endpoints.rs`, define
     `CLAUDE_TOKENLESS_AUTH_TOKEN = "farhelm-tokenless"` (re-exported from `crates/farhelm-helm/src/lib.rs` under
     `#[cfg(feature = "test-seams")]`) and update `claude_environment()` to emit
     `("ANTHROPIC_AUTH_TOKEN", CLAUDE_TOKENLESS_AUTH_TOKEN)` when `endpoint.token` is `None`. Update the stale local
     docstrings in `agent_endpoints.rs` to cite `R-ZCNA5`.
  2. In `crates/farhelm-helm/src/store.rs` (plus historical schema fixture/migration tests per store rules), add the
     next append-only schema step invalidating `$.claude_environment` on any host whose `tensorlake_credential_delivery`
     holds a tokenless `Endpoint` stamp (`credential` is JSON `null`), so existing recipe hosts and ordinary SSH hosts
     re-deliver the placeholder snapshot on next connect. Add unit tests in `crates/farhelm-helm/src/store.rs` and
     `crates/farhelm-helm/src/provisioning/credential_delivery_tests.rs` proving convergence for both recipe hosts and
     ordinary SSH hosts.
  3. Update `crates/farhelm-helm/src/provisioning/agent_endpoints.rs::claude_environment_carries_only_the_selected_mode`
     to assert `CLAUDE_TOKENLESS_AUTH_TOKEN` when `token` is `None`.
  4. Update `crates/farhelm/tests/e2e/real_agent_capture/drift/credential_delivery.rs` so `Endpoint::Messages` with
     `token: None` uses `CLAUDE_TOKENLESS_AUTH_TOKEN` in its snapshot and expects
     `Authorization: Bearer <CLAUDE_TOKENLESS_AUTH_TOKEN>` (no `x-api-key`, never the previous real bearer, no `/login`
     refusal), removing the 2026-12-19 known-failure branch/comment. Update `docs/harness-drift-tests.md` to remove both
     known-failure notes for Claude's tokenless credential check.
  5. Apply every spec and manifest edit in `## Spec compliance` `### Must change` below (`R-ZCNA5` + `parts` in
     `crates/SHARED/agent-credentials.md`, the new rule in `CONTRACT/harness-claude.md`, `R-FZTH7`, `R-D550Q`, and
     `website/CONTRACT.md`), record the maintainer confirmations in `spec-lore/crates/HISTORY.md` and
     `spec-lore/HISTORY.md` (`R-SMCM7`), and run `python3 -B scripts/spec-for check`.
  6. Remove the covered `TODO.md` entry in `## Plan decisions to revisit`, add a `releasing/changelog.d/` fragment per
     `AGENTS.md` ("Changelog fragments"), and optionally leave a brief factual pointer note in `website/docs-notes.d/`
     noting the `Authorization: Bearer farhelm-tokenless` caveat for the next docs refresh (do **not** edit
     `website/src/content/docs/`).
  7. Verify live via
     `python3 -B scripts/run-harness-drift.py --no-upgrade --category credential_delivery --harness claude --harness codex`
     that all 4 checks (Claude token + tokenless, Codex token + tokenless) pass, alongside the non-ignored unit and
     drift tests (`cargo nextest run` via `scripts/record-test-run.py`), `cargo clippy`, `cargo fmt`,
     `python -B scripts/check-test-sleeps.py`, `dprint check`, `python3 releasing/check-changelog.py format`, and
     `python3 -B scripts/spec-for check` per `.agents/test-evidence.md` and `.agents/validation.md`.

### Scope reassessment

Before implementing a substantial departure from the outline above, run a fresh-context review at the executing
session's own model and effort with this exact charter:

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

Supply the request, decisions, outline, current diff, and proposed departure (what changed, why it is necessary, and
which simpler alternative was ruled out). Apply the unattended fallback boundary below.

## The checkout

This goal runs inside the checkout the executing session runs in — the nearest Git worktree or jj workspace containing
the session's working directory. First confirm that a remote of that nearest checkout points at GitHub repository
`scode/farhelm`. If not, stop before the resume protocol, write nothing, and report the mismatch. Every project path in
this goal file is relative to that checkout's root.

## Resume protocol

Right after confirming the checkout, obtain the plan's record directory with
`cargo xtask records path plan/claude-tokenless-endpoint` (`plans/.agents/outside-files.md`, "Files outside the
repository") and invoke the `agent-resumeable` skill with that record's `log.md`. If `log.md` already exists, read all
of it and cross-check it against GitHub's open `plan/claude-tokenless-endpoint/*` PRs and any `## Decisions` appended to
this file before continuing; if it does not exist, this is a fresh start. Follow `plans/.agents/executing.md`,
"Executing one plan", for claim setup, base setup, resume check, pushes, blocking, finishing, and closing.

## Execution mode

This goal runs in explicit **no-workhorse mode**: do not send any unit of the executing agent's own decomposition to a
weaker model or lower effort than the executing session's own, and do not invoke, load, or follow `scode-galaxy-brain`
or `scode-model-routing` at any point (if `scode-galaxy-brain` is already active, this goal is the user's explicit
instruction to stop it). Same-model sub-agents at the executing session's own model and effort are allowed at the
executing agent's judgment (using separate worktrees or jj workspaces if concurrent writers would otherwise conflict,
merged back by the executing agent, which owns the `jjstack` stack and every PR). The sub-agents required by
`plans/AGENTS.md`, "Sub-agents this file requires" (resume check, cold reads, spec-compliance review, user-facing text
review) and the per-PR review gate below are explicitly exempt from the no-delegation demand. Launch any sub-agent whose
demanded model is not available natively via `scode-harness-shellout`.

## PR discipline

Build a linear stack of draft PRs on the step-6 base (`main@origin`, or this plan's own open PRs on resume, never
rebasing onto `main@origin` mid-stack or before delivery per `plans/.agents/executing.md`, "Executing one plan", steps
6, 8, and 11) using `jjstack`. Name bookmarks `plan/claude-tokenless-endpoint/<nn>-<short-name>`. Never mark a PR ready
and never merge. Restructure PRs cleanly in place instead of stacking fixups on top. Never edit anything under `plans/`
or user-facing docs under `website/src/content/docs/`. Follow `AGENTS.md` ("Conventional Commits", "Changelog
fragments", "TODO.md and FLAKES.md", "Tests and validation") and `.agents/test-evidence.md` / `.agents/validation.md`.

## Review gate

Before finishing any PR, run a single fresh-context **Opus 5.5** agent at **high** effort (explicit model and effort
demand; launched natively if available or via `scode-harness-shellout`, never pasting launch commands here) with this
complete charter:

> Review the PR's changes for general correctness (bugs, unhandled cases, broken invariants, wrong behavior against the
> goal's acceptance criteria), design (whether the shape of the change fits the codebase and the goal, and whether a
> simpler shape would), and idiomatic code for the languages involved; report findings to the named findings file, most
> severe first, with the file, the quoted code, what is wrong, and the smallest fix; edit nothing and touch no VCS
> state.

Pass the repo root of the executing checkout, the PR's commit range or bookmark, this goal file with any `## Decisions`,
and a private findings file path in your scratch directory. Address every valid finding before running the
step-8/step-11 spec-compliance review.

## Resource watchdog

Right after the resume protocol and before the first delegation, start `scode-build-goal`'s Deno `scripts/watchdog`
(resolved with `realpath` at run time). Place its status file at `farhelm-plan-claude-tokenless-endpoint-watchdog.json`
in the parent directory of the executing checkout (never inside the `plan/claude-tokenless-endpoint` record directory).
Watch `--path` for the executing checkout root, `$HOME`, `/tmp`, the parent directory holding the status file, your
`/tmp/farhelm-tmp/<id>/` scratch directory, and any worktree/build directory on another filesystem, at a 60-second
interval with default alert thresholds. Verify the mechanism on throwaway scratch status files (`--interval 5`,
`--synthetic-alert`, kill test, `--stall-after 2`) before starting the real monitors, run `watchdog check` before
launches and at natural boundaries, act immediately on `ALERT`/`WORSE`/`STALE`/`ERROR`, and stop owned monitors on close
(`plans/.agents/executing.md`, step 12). On harnesses without Claude Code Monitor or Codex wake-on-exit, use the plain
background sampler + `check` fallback per `scode-build-goal`.

## Decision logging and unattended fallback

Log major implementation decisions in the plan's working log (`log.md`) with a scannable `DECISION` label and
alternatives considered. Per `plans/AGENTS.md`, "Unattended means no questions", never ask the maintainer anything in
conversation — not even an optional question, a menu of next steps, or an offer of extra work. Resolve routine
implementation forks within the agreed scope, log them as `DECISION`, and carry on. If a material scope expansion,
weakened guarantee, omitted required behavior, or unlisted maintainer-gated spec change arises without an agreed
decision, push consistent work and block via `queue block` (`plans/.agents/executing.md`, "Executing one plan", step
10). Put things the maintainer should know and optional follow-ups into the final report as statements.

## Done criterion

Every PR in the stack exists as a draft, passes its Opus 5.5 high review gate, passes the combined step-8/step-11
spec-compliance review (and user-facing text review if any user-visible in-app wording changes; none is planned here),
passes all required checks (including the live `credential_delivery` drift run for Claude and Codex), removes the
covered `TODO.md` entry, and satisfies the latest `## Decisions` entry if any. Delivering the report is the executor's
closing step, not part of this goal.

## Spec compliance

This section governs execution-time spec-compliance review (`plans/.agents/executing.md`, "Executing one plan", steps 8
and 11) and `.agents/spec-compliance-review.md`, "Repeating a review". Any rule change not listed below that qualifies
under `.agents/spec-compliance-review.md`, "Rules that need the maintainer", is a block (`plans/.agents/executing.md`,
step 10). Verified local text and spec corrections do not restart ordinary code review, scope reassessment, or
unaffected runtime checks.

### Must honor

- `R-RCF9H` (`CONTRACT/global.md`): Never store or ship vendor OAuth or consumer subscription credentials; Claude launch
  credentials carry only API endpoint keys (`ANTHROPIC_BASE_URL`, `ANTHROPIC_AUTH_TOKEN`).
- `R-4GJDX`, `R-WTKZZ` (`CONTRACT/environments-credentials.md`): Recipes and ordinary SSH hosts keep
  `None | API endpoint (base URL + optional named endpoint token)` for Claude and Codex.
- `R-MQEMM`, `R-GGTZ5`, `R-D20J7`, `R-4Z3DG`, `R-8SJ0X`, `R-JABXZ` (`CONTRACT/environments-credentials.md`): Launch
  credentials live in the supervisor's private state file, never alter running processes, clear on `None`, are never
  read from agent configs, proxied, logged, or passed on argv, and never reach the preparer.
- `R-Q5FB2`, `R-WPGZ2`, `R-5XH5Y` (`crates/SHARED/agent-credentials.md`): `agent-credentials` stays one mode-0600
  atomically replaced JSON file bounded to 1 MiB, extended format still waits for protocol-87 supervisors, and empty
  snapshots unlink the file.
- `R-0ZXXC` (`CONTRACT/harness-codex.md`): Tokenless Codex endpoints continue sending no `Authorization` header.
- `R-7GQP7` (`CONTRACT/harness-claude.md`): Claude consumer subscriptions stay unmodified.
- `R-Q15H7`, `R-0FYHC` (`crates/farhelm-helm/src/credentials/CONTRACT.md` & `INTERNALS.md`): Legacy cleanup
  authorization and per-slot stamp commits stay intact.
- `R-27A42` (`crates/farhelm-common/INTERNALS.md`): Keep helm-only `CLAUDE_TOKENLESS_AUTH_TOKEN` out of
  `farhelm-common`.
- `R-48XTJ` (`INTERNALS.md`): Exhaustive per-harness dispatch only.
- `R-J8PDG`, `R-TX2BM`, `R-7241Y` (`crates/farhelm/INTERNALS.md`): Drift tests never mutate user vendor config.
- `R-3F6RH` (`crates/farhelm-helm/src/store/INTERNALS.md`): `hosts.tensorlake_credential_delivery` remains
  `Reset("NULL")` in configuration bundles.

### Must change

1. **`R-ZCNA5` (`crates/SHARED/agent-credentials.md`) — Confirmed with maintainer (2026-12-19, record in
   `spec-lore/crates/HISTORY.md` per `R-SMCM7`):**
   - **Current (detail):**
     `- Claude API endpoint supplies ANTHROPIC_BASE_URL and ANTHROPIC_AUTH_TOKEN (empty for a tokenless endpoint).`
   - **Planned new (detail):**
     `- Claude API endpoint supplies ANTHROPIC_BASE_URL and ANTHROPIC_AUTH_TOKEN (the fixed non-empty placeholder farhelm-tokenless for a tokenless endpoint, so Claude Code sends turns without prompting for sign-in; endpoints receive Authorization: Bearer farhelm-tokenless and must ignore it).`
     (Also add
     `test:crates/farhelm-helm/src/provisioning/agent_endpoints.rs::claude_environment_carries_only_the_selected_mode`
     to `enforced_by`.)
   - **Manifest fix (follows directly from settled behavior):** Update front-matter
     `parts = ["environments-credentials"]` to `parts = ["environments-credentials", "harness-claude"]` so
     `scripts/spec-for --part harness-claude` routes `R-ZCNA5`.
2. **New rule in `CONTRACT/harness-claude.md` (Launch and credentials, parallel to Codex's `R-0ZXXC`) — Confirmed with
   maintainer (2026-12-19, mint fresh ID during execution and record in `spec-lore/HISTORY.md` per `R-SMCM7`):**
   - **Current:** No current rule.
   - **Planned new (summary):**
     `A tokenless Claude API endpoint supplies a fixed non-empty placeholder in ANTHROPIC_AUTH_TOKEN so Claude Code sends turns without prompting for sign-in; the endpoint receives Authorization: Bearer farhelm-tokenless and must ignore it (accepted caveat; unlike Codex's R-0ZXXC).`
   - **Planned new (detail):**
     `When a recipe or ordinary SSH host selects Claude API endpoint with no named token, Farhelm sets ANTHROPIC_AUTH_TOKEN to the fixed non-empty placeholder farhelm-tokenless (R-ZCNA5) rather than leaving it empty or setting ANTHROPIC_API_KEY. Why: Claude Code treats an empty or unset ANTHROPIC_AUTH_TOKEN as signed out and refuses turns with a login prompt, while ANTHROPIC_API_KEY triggers an interactive custom-key confirmation dialog in TUI mode; Claude Code offers no flag to omit Authorization for direct ANTHROPIC_BASE_URL endpoints. Accepted caveat: the endpoint receives Authorization: Bearer farhelm-tokenless and must ignore it; a gateway that rejects that header or requires custom headers belongs under None (R-WFWGH).`
     (Include
     `enforced_by: test:crates/farhelm-helm/src/provisioning/agent_endpoints.rs::claude_environment_carries_only_the_selected_mode, review`.)
3. **`R-FZTH7` (`crates/farhelm-helm/src/credentials/CONTRACT.md`) & `R-D550Q`
   (`crates/farhelm-helm/src/store/INTERNALS.md`) — Follows directly from settled behavior:**
   - **Current:** `R-FZTH7` and `R-D550Q` (summary and detail) list only Schemas 107 and 109 as rewriting
     `hosts.tensorlake_credential_delivery`.
   - **Planned new:** Add the new schema step (next `SCHEMA_VERSION`, currently 111) to `R-FZTH7` and both `R-D550Q`'s
     summary and detail, setting `$.claude_environment` to `null` on every host row whose
     `tensorlake_credential_delivery` holds a tokenless `Endpoint` stamp (`credential` is JSON `null`), so existing
     recipe hosts and ordinary SSH hosts re-deliver the placeholder token on next connect (noting its `json_valid` guard
     and that replay is not a no-op on current tokenless stamps, same as Schema 109).
4. **`website/CONTRACT.md` `[[docs]]` entry for `website/src/content/docs/docs/using/tensorlake-sandboxes.md` — Manifest
   honesty (follows directly from settled behavior):**
   - **Current:**
     `parts = ["tensorlake-hosts","environments-recipes","environments-credentials","environments-sandbox-sessions","agent-cli-environments","durability-and-upgrades","harness-codex"]`
   - **Planned new:** Add `"harness-claude"` to that page's `parts` list so `--part harness-claude` maps it for the next
     docs refresh.

### Planning checklist of concerns

- `R-3BX7G` (supervisor wire): No — wire protocol and framing unchanged (`agent-credentials` JSON `env` map already
  accepts any non-NUL string on protocol 85+ supervisors).
- `R-6D400` (terminal/agent host wire): No.
- `R-RDJKN` (release site/web): No.
- `R-ZM4W8` (persisted state): Yes — opened `crates/SHARED/agent-credentials.md`,
  `crates/farhelm-helm/src/credentials/CONTRACT.md`, `crates/farhelm-helm/src/store/CONTRACT.md`,
  `crates/farhelm-helm/src/store/INTERNALS.md`, `CONTRACT/durability-and-upgrades.md`. Handled by the append-only schema
  migration invalidating old tokenless `$.claude_environment` stamps while keeping `tensorlake_credential_delivery` as
  `Reset("NULL")` in bundles.
- `R-QMPWJ` (running sessions): No — running sessions keep their launch env (`R-GGTZ5`).
- `R-C5698` (installer/updater): No.
- Outbound connection / credential flow / trust / destructive action: Yes (credential flow) — opened
  `CONTRACT/environments-credentials.md`, `CONTRACT/harness-claude.md`, `CONTRACT/security.md`,
  `crates/SHARED/agent-credentials.md`, `CONTRACT/global.md`. Fixed non-secret placeholder sent by Claude Code to the
  user's configured endpoint; no new Farhelm outbound connection.
- Per-harness/provider branch: Stays inside `agent_endpoints.rs::claude_environment()` and exhaustive `Endpoint`
  dispatch in `drift/credential_delivery.rs`.

## Release note

No release note needed.
