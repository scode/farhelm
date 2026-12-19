# Recognize Muse Code questions and approval prompts

## Goal

Teach Farhelm's Muse Code screen reader (`MuseReader`) to recognize real in-conversation approval dialogs and
`request_user_input` question dialogs as `Waiting` (and recognized non-waiting overlays such as `/model` as `Unknown` so
the prior status stands), promote Muse to full Waiting sounds and ntfy waiting alerts alongside Claude Code and Codex,
add live Muse waiting checks to `drift/screen_status.rs`, and update Muse testing/drift model defaults from the retired
`muse-spark-1.3-contributor` model to `muse-ember-1.1`.

Verbatim TODO entry addressed (remove from `TODO.md` in the final code PR):

> - **Recognize Muse Code questions and approvals.** Detect questions and approval dialogs during a conversation from
>   real Muse screens. These can currently look idle while Muse waits for an answer. Capturing them needs an
>   authenticated test provider or a documented provider fixture protocol that can ask a real question. From plan
>   `muse-session-tracking`.

### Acceptance criteria

- Real Muse screens for tool approvals, `request_user_input` question dialogs, recognized non-waiting overlays (such as
  `/model`), and baseline `idle`, `working`, and `waiting-trust` states are captured in a real Farhelm terminal host
  (133×42) via `scripts/agent-tui.py` using model `muse-ember-1.1`, scrubbed of all local paths/usernames/PII (including
  manual diff review for short author-name parts per `R-Z9TZJ`), and committed under
  `crates/farhelm-supervisor/tests/fixtures/screens/muse/<version>/` (keeping `1.4.10-R6427.1` and `1.4.14` intact).
- `MuseReader` in `crates/farhelm-supervisor/src/agent_kind/screen_reader.rs` classifies captured approval and question
  dialogs as `Reading::anchored(ScreenState::Waiting)` with Waiting > Working precedence (`R-B2YZD`), classifies
  captured non-waiting overlays as `Reading::anchored(ScreenState::Unknown)`, resists false positives from scrollback or
  unsent composer draft text (`R-K29Q0`, `R-BN9KY`), keeps `wants_title() == false` (`R-H5DBS`), and keeps
  `MuseReader::trust_prompt()` strictly limited to workspace-trust menus (`R-PQ813`, `R-A8HRH`, `R-AB9VF`).
- `AgentKind::Muse.waiting_alert_support()` in `crates/farhelm-proto/src/lib.rs` is promoted to
  `WaitingAlertSupport::QuestionsAndApprovals`, and `crates/gui/farhelm-gui/src/settings/ntfy.rs` test
  `the_waiting_switch_names_the_agents_whose_waits_are_read` (plus `screen_fixtures.rs`) passes cleanly.
- All required spec updates (`R-WY0MX`, `R-9PXZ6`, `R-E7RV8`, `R-H5FRR`, `R-JBW6Q`, `R-PQ813`), manifest-honesty fixes
  (`crates/farhelm-proto/CONTRACT.md`, `crates/gui/farhelm-gui/src/settings/ntfy/CONTRACT.md`), harness map update
  (`agent_kind/mod.rs`), and `spec-lore/` vendor observation land in the same PR as the fixtures and reader
  implementation.
- Live Muse waiting checks are added to `crates/farhelm/tests/e2e/real_agent_capture/drift/screen_status.rs` (using
  `muse-ember-1.1` and `--disable-sandbox` where needed inside systemd scopes), and every Muse testing/drift model
  reference (`drift/mod.rs`, `drift/model_selection.rs`, and any test scripts/instructions that assume the retired
  `muse-spark-1.3-contributor` model for testing) is updated to `muse-ember-1.1` (leaving the user-facing launcher model
  catalog in `crates/farhelm-helm/src/launches.rs` untouched and noting it in the final report's follow-ups).
- `docs/harness-drift-tests.md` is updated for the Muse waiting drift checks, `TODO.md` removes `nt-6`, and an optional
  factual pointer note is left in `website/docs-notes.d/` (never editing `website/src/content/docs/`).

## Decisions already made

Settled with the maintainer on 2026-12-19:

1. **Waiting sounds and ntfy waiting alerts:** Promote `AgentKind::Muse.waiting_alert_support()` to
   `WaitingAlertSupport::QuestionsAndApprovals` so Muse gets full Waiting sounds and ntfy waiting alerts alongside
   Claude Code and Codex.
2. **Capture tooling and drift scope:** Capture real Muse screens directly via `scripts/agent-tui.py` (do **not** extend
   `scripts/capture-agent-screens.py`), and add live Muse waiting checks to
   `crates/farhelm/tests/e2e/real_agent_capture/drift/screen_status.rs`.
3. **Live vendor turns and model (`muse-ember-1.1`):** Maintainer authorized spending a few live Muse vendor turns
   during execution and explicitly directed:
   > "use `muse-ember-1.1` as the model, there might be rules or something somewhere using the Muse Spark contributor
   > model or whatever. That model has been pulled and doesn't work anymore, so use the model that I stated. Also, make
   > sure that any instructions or scripts that assume another model to be used for this kind of testing are changed to
   > use this model."
4. **Per-PR review gate:** Fresh-context **Opus 5.5 at high effort** with the general review charter below.
5. **Release note:** Accepted proposed highlight verbatim (recorded under `## Release note`).

## Implementation outline and requirement sources

Requirements come from three distinct sources: (a) the maintainer's verbatim TODO entry and 2026-12-19 settled decisions
above, (b) binding repository constraints in `CONTRACT/`, `INTERNALS.md`, and module contracts listed under
`## Spec compliance`, and (c) planner-proposed PR slicing and mechanism reuse below.

Reuse existing mechanisms: use `scripts/agent-tui.py` directly for live screen capture (avoiding unnecessary expansion
of the 1,070-line `scripts/capture-agent-screens.py`), keep `MuseReader` inside
`crates/farhelm-supervisor/src/agent_kind/screen_reader.rs` following Claude/Codex's anchored-matcher pattern, rely on
`screen_fixtures.rs` for 133-column emulator repaint and PII validation, let `settings/ntfy.rs::waiting_agents()` derive
its Settings wording dynamically from `AgentKind::waiting_alert_support()`, and reuse existing `Session` helpers in
`drift/screen_status.rs`.

### PR 1 (`plan/muse-waiting-status-detection/01-muse-reader-and-fixtures`): Captured fixtures, `MuseReader`, waiting-alert promotion, specs, and manifests

Land captured fixtures, `MuseReader`, `waiting_alert_support()`, and specs in **one** PR so
`screen_fixtures_read_as_the_state_they_were_captured_in` (`R-554ZY`) and
`waiting_alert_support_matches_the_captured_waiting_screens` (`R-GY219`) never fail on an intermediate commit.

Touched paths: `crates/farhelm-supervisor/tests/fixtures/screens/muse/<version>/*`,
`crates/farhelm-supervisor/src/agent_kind/screen_reader.rs`, `crates/farhelm-supervisor/src/agent_kind/mod.rs`,
`crates/farhelm-proto/src/lib.rs`, `crates/gui/farhelm-gui/src/settings/ntfy.rs`, `CONTRACT/harness-muse.md`,
`CONTRACT/agent-integration.md`, `CONTRACT/notifications-alerts.md`,
`crates/farhelm-supervisor/src/agent_kind/INTERNALS.md`, `crates/farhelm-proto/CONTRACT.md`,
`crates/gui/farhelm-gui/src/settings/ntfy/CONTRACT.md`, `spec-lore/crates/farhelm-supervisor/src/agent_kind/HISTORY.md`,
and optional `website/docs-notes.d/<note>.md`.

- **Live capture (`scripts/agent-tui.py`):** Probe installed `muse` with `--model muse-ember-1.1` in a 133×42 Farhelm
  terminal host across: (a) tool approval dialogs (using
  `--trust-workspace --approval-mode untrusted --approval-judge off --disable-sandbox` and `:auto-review` escalation,
  shell and edit tools), (b) `request_user_input` question dialogs, (c) non-waiting overlays (e.g., `/model`) needed to
  prevent `Waiting` false positives (`R-B2YZD`), and (d) baseline `idle`, `working` (checking for any new verb such as
  `Double checking` seen in drift), and `waiting-trust`. Save matching `.txt` and `.title` files, scrub all PII/local
  paths, and manually inspect the diff for short author-name parts (`R-Z9TZJ`). Every new matcher rule must be backed by
  a real captured screen (`R-554ZY`); if any Muse dialog kind cannot be captured, keep it out of claims and record a
  narrow accepted gap.
- **`MuseReader` (`crates/farhelm-supervisor/src/agent_kind/screen_reader.rs`):**
  - Add anchored `Waiting` recognition for captured approval and `request_user_input` dialogs with Waiting > Working
    precedence (`R-B2YZD`) and anchored `Unknown` recognition for captured non-waiting overlays.
  - Keep `MuseReader::trust_prompt()` strictly matching workspace-trust menus only (`R-PQ813`, `R-A8HRH`, `R-AB9VF`),
    and keep `wants_title() == false` (`R-H5DBS`).
  - Add unit tests pinning: (1) each captured approval/question dialog reads `Reading::anchored(ScreenState::Waiting)`
    with `trust_prompt() == false`, (2) Waiting > Working precedence, (3) captured non-waiting overlay reads
    `Reading::anchored(ScreenState::Unknown)`, and (4) negative/spoof cases (dialog-shaped text in scrollback or unsent
    composer draft stays `Idle` or generic fallback, never `Waiting`).
- **Waiting-alert promotion & harness map:**
  - Change `AgentKind::Muse` in `AgentKind::waiting_alert_support()` (`crates/farhelm-proto/src/lib.rs`) from
    `WorkspaceTrustOnly` to `QuestionsAndApprovals`.
  - Update `the_waiting_switch_names_the_agents_whose_waits_are_read` in `crates/gui/farhelm-gui/src/settings/ntfy.rs`
    (and any other test pinning Muse as trust-only).
  - Update the harness map in `crates/farhelm-supervisor/src/agent_kind/mod.rs` (lines 59–60) to reflect Muse's
    question/approval/overlay reading and list `AgentKind::waiting_alert_support`.
- **Specs, manifests, history, and docs note:**
  - Update `R-WY0MX`, `R-9PXZ6`, `R-E7RV8`, `R-H5FRR`, `R-JBW6Q`, and `R-PQ813` per `## Spec compliance`
    (`### Must change`) and record a dated Vendor observation in
    `spec-lore/crates/farhelm-supervisor/src/agent_kind/HISTORY.md`.
  - Fix the two manifest-honesty gaps on touched modules (leaving `scripts/capture-agent-screens.py`'s ownership in
    `scripts` untouched since Decision 2 excludes editing that script):
    - `crates/farhelm-proto/CONTRACT.md`: add `implements_rules = ["R-E7RV8","R-GY219","R-8XZ82"]` and
      `depends = ["crates/farhelm-proto/src/launch"]`.
    - `crates/gui/farhelm-gui/src/settings/ntfy/CONTRACT.md`: add `"crates/gui/farhelm-gui/src/store"` to `depends`.
  - Never edit `website/src/content/docs/` or `scripts/docs-shots/` (`website/AGENTS.md`). Add a brief factual pointer
    note in `website/docs-notes.d/` noting that `docs/agents/muse.md`, `docs/agents/index.mdx`, and
    `docs/using/session-list.mdx` need a docs refresh for Muse waiting/alert support.

### PR 2 (`plan/muse-waiting-status-detection/02-muse-drift-and-model`): Muse waiting drift checks, `muse-ember-1.1` test-model migration, and TODO removal

Touched paths: `crates/farhelm/tests/e2e/real_agent_capture/drift/mod.rs`,
`crates/farhelm/tests/e2e/real_agent_capture/drift/model_selection.rs`,
`crates/farhelm/tests/e2e/real_agent_capture/drift/screen_status.rs`, `docs/harness-drift-tests.md`, `TODO.md` (plus any
other test scripts or instructions found assuming `muse-spark-1.3-contributor` for live testing).

- **Migrate Muse live-testing model to `muse-ember-1.1`:**
  - Update `crates/farhelm/tests/e2e/real_agent_capture/drift/mod.rs` (lines 181, 184) from
    `"muse-spark-1.3-contributor"` / `&["muse-spark-1.3-"]` to `"muse-ember-1.1"` and its matching composer-footer cue
    (verify exact footer rendering/truncation against live `muse --model muse-ember-1.1`).
  - Update `crates/farhelm/tests/e2e/real_agent_capture/drift/model_selection.rs` (line 197, currently hardcoding
    `model.starts_with("muse-spark-")`, plus matching unit tests) so `muse-ember-1.1` (and other `muse-*` models) is
    accepted cleanly.
  - Check for any other test scripts, instructions, or drift helpers assuming `muse-spark-1.3-contributor` for live
    testing and switch them to `muse-ember-1.1`. Do **not** change the user-facing launcher model catalog in
    `crates/farhelm-helm/src/launches.rs:157` (out of scope for testing; note it in the final report's follow-ups).
- **Extend `drift/screen_status.rs` for Muse waiting dialogs:**
  - Update the stale comment in `drift/screen_status.rs` (lines 8–10, 244–247) and add live Muse approval/question
    waiting checks (using `muse-ember-1.1` and `--disable-sandbox` where needed inside systemd scopes, leaving user
    vendor configuration untouched per `R-J8PDG`).
  - Run targeted live drift verification
    (`scripts/run-harness-drift.py --no-upgrade --category screen_status --harness muse`, and
    `--category model_selection --harness muse`) to prove the new Muse checks and `muse-ember-1.1` pass live.
- **Docs & TODO cleanup:**
  - Update `docs/harness-drift-tests.md` (around lines 197–201) to describe Muse's waiting drift coverage.
  - Remove the `nt-6` entry from `TODO.md`.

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
5, resolve the plan's record directory via `cargo xtask records path plan/muse-waiting-status-detection`
(`plans/.agents/outside-files.md`, "Files outside the repository") and invoke the `agent-resumeable` skill with that
record's `log.md`. If `log.md` already exists or open `plan/muse-waiting-status-detection/*` PRs exist on GitHub, read
the entire log, open PRs, and any `## Decisions` section and complete step 7's resume check before working; otherwise
start fresh.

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
- Use bookmarks `plan/muse-waiting-status-detection/01-muse-reader-and-fixtures` and
  `plan/muse-waiting-status-detection/02-muse-drift-and-model`. Keep PRs as drafts; never mark ready and never merge.
- Restructure existing plan PRs cleanly instead of stacking fixup PRs on top. Never edit `plans/`.
- Follow `AGENTS.md`, "Conventional Commits", "Changelog fragments" (noting any departure from `## Release note` in the
  fragment's context paragraphs per `plans/.agents/executing.md`, step 8), and "Tests and validation" (plus
  `.agents/test-authoring.md`, `.agents/test-evidence.md`, `.agents/validation.md`, and
  `docs/agent-screen-fixtures.md`).

## Review gate

Before finishing each PR, run a fresh-context review at **Opus 5.5 at high effort** (explicit model and effort demand,
launched natively if available or via `scode-harness-shellout`; do not hardcode a launch command here) with this
complete general review charter:

> Review the PR's changes for general correctness (bugs, unhandled cases, broken invariants, wrong behavior against the
> goal's acceptance criteria), design (whether the shape of the change fits the codebase and the goal, and whether a
> simpler shape would), and idiomatic code for the languages involved. Report findings to the named output file, most
> severe first, with the file, the quoted code, what is wrong, and the smallest fix. Edit nothing and touch no VCS
> state.

Supply the full charter, the checkout root (resolved at run time), the commit range or bookmark, the output findings
file path in the executor's scratch directory, and the full verbatim text of `.agents/test-authoring.md`. Address
findings before running the PR's spec-compliance review (`plans/.agents/executing.md`, step 8). At step 11, run the
whole-stack spec-compliance review and, since promoting `AgentKind::Muse.waiting_alert_support()` changes the
user-visible ntfy Settings waiting-switch wording (`R-GY219`), run one holistic user-facing text review per
`.agents/user-facing-text-review.md`.

## Resource watchdog

Right after the resume protocol and before any delegation, start the `scripts/watchdog` Deno script bundled next to the
`scode-build-goal` skill's `SKILL.md` (resolve its path with `realpath` at run time; do not write a custom watchdog).
Place its status file at `farhelm-plan-muse-waiting-status-detection-watchdog.json` in the parent directory of the
executing checkout (never inside the `plan/muse-waiting-status-detection` record directory, per
`plans/.agents/outside-files.md`).

- **Watched paths (`--path`):** the executing checkout root, `$HOME`, `/tmp`, the parent directory holding the status
  file, the executing session's scratch directory, and any worktree or build directory created on another filesystem.
  Interval: 60 seconds; use the script's default alert thresholds.
- **Verification and harness mode:** Follow `scode-build-goal`'s "Resource watchdog" verification, Claude Code / Codex /
  Fallback wiring, alert handling, and lifecycle rules (`watchdog check` before every workload launch and at natural
  boundaries; stop owned monitors at close).

## Decision logging

Log major design and implementation decisions (including exact captured Muse dialog/overlay shapes and any remaining
uncaptured dialog variants) in the `plan/muse-waiting-status-detection` working log with a scannable `DECISION` label.

## Unattended fallback

The executor runs unattended and never asks the maintainer anything in conversation — no questions, no harness question
prompts, no offers of extra work, and no turns waiting for confirmation (`plans/AGENTS.md`, "Unattended means no
questions"). Resolve routine implementation forks within the agreed scope and log consequential choices as `DECISION`.
If live Muse capture reveals an unexpected blocker, a material scope expansion, a weakened guarantee, or an unlisted
maintainer-gated rule change without an agreed fallback, push consistent work and block per
`plans/.agents/executing.md`, "Executing one plan", step 10. Record things the maintainer should know and possible
follow-ups (including that `crates/farhelm-helm/src/launches.rs:157` still lists `muse-spark-1.3-contributor` in the
user-facing launcher catalog) in the final report.

## Done criterion

The goal is achieved when both draft PRs exist on GitHub, have passed their Opus 5.5 high review gates, Rust
unit/fixture tests, live Muse drift verification, execution-time spec-compliance reviews, and the holistic step-11
user-facing text review, and satisfy the acceptance criteria and any `## Decisions` entries. Delivering the report is
the executor's closing step (step 11–12), not part of the goal.

## Spec compliance

Reviewed at planning across 2 shards (Shard 1 non-lead and Shard 2 lead; joined lists below). Follow
`plans/.agents/executing.md`, "Executing one plan", steps 8 and 11, and `.agents/spec-compliance-review.md`, "Repeating
a review" during execution. An unlisted rule change that qualifies under `.agents/spec-compliance-review.md`, "Rules
that need the maintainer" is a block (step 10). Verified local text and spec corrections do not restart ordinary code
review, scope reassessment, or unaffected runtime checks.

### Must honor

- `R-554ZY` (`crates/farhelm-supervisor/src/agent_kind/INTERNALS.md`): Every committed Muse screen fixture must be
  understood by `MuseReader` in the same PR (no intermediate PR committing unreadable fixtures), and every new
  `MuseReader` rule must be backed by a real captured screen (or an explicit documented accepted gap).
- `R-A47QM` (`crates/farhelm-supervisor/src/agent_kind/INTERNALS.md`) and `R-DRWQE`, `R-N9F0B`
  (`crates/farhelm-terminal-emulator/CONTRACT.md`): Capture new Muse screens in a real Farhelm terminal host (133×42,
  `.title` sidecar, PII-scrubbed, passing 133-column emulator repaint), keeping `1.4.10-R6427.1` and `1.4.14` intact.
- `R-B2YZD` (`crates/farhelm-supervisor/src/agent_kind/INTERNALS.md`): Waiting prompts take precedence over
  `Working`/`Thinking`, and recognized non-waiting overlays return `Reading::anchored(ScreenState::Unknown)` so the
  previous status stands.
- `R-H5DBS` (`crates/farhelm-supervisor/src/agent_kind/INTERNALS.md`): `MuseReader` keeps `wants_title() == false`.
- `R-PQ813` (`crates/farhelm-supervisor/src/agent_kind/INTERNALS.md`), `R-A8HRH`
  (`crates/farhelm-supervisor/src/service/status/CONTRACT.md`), and `R-AB9VF` (`CONTRACT/launch-agent-options.md`):
  `MuseReader::trust_prompt()` matches only the workspace-trust menu and never in-conversation approval or question
  dialogs.
- `R-K29Q0` (`crates/farhelm-supervisor/src/agent_kind/INTERNALS.md`) and `R-BN9KY` (`CONTRACT/global.md`): Anchor
  dialog/overlay recognition on vendor wording/footers rather than decoration and resist spoofing from scrollback or
  unsent composer drafts.
- `R-HSP22`, `R-H041Z`, `R-GK71Z`, `R-4MQ7F`, `R-ESV8A`, `R-J5SR4` (`CONTRACT/agent-integration.md`): Keep `MuseReader`
  a pure best-effort classifier creating no lifecycle state and never gating user input; fall back unrecognized screens
  to generic change counting; add no old-version compatibility shims.
- `R-5TEBF`, `R-GY219`, `R-EQPCR`, `R-5M4P1` (`CONTRACT/notifications-alerts.md`), `R-PR742`
  (`crates/farhelm-helm/src/session_list/CONTRACT.md`), and `R-84MEN`, `R-82HQS`
  (`crates/gui/farhelm-gui/src/settings/ntfy/{CONTRACT,INTERNALS}.md`): Keep ntfy Settings wording derived from
  `AgentKind::waiting_alert_support()`, keep `Unknown` adding no waiting evidence and preserving prior helm status, and
  keep Muse waiting alerts on the standard 3 s settling and grace-period pipeline.
- `R-E37RX`, `R-Q4M6Z`, `R-BDDCN`, `R-GPJJR`, `R-VJZ1J`, `R-FFRWB`
  (`crates/farhelm-supervisor/src/service/status/CONTRACT.md`), `R-523YG`, `R-NF1HM`
  (`crates/farhelm-supervisor/src/service/status/INTERNALS.md`): Keep sampling off the input path, keep YOLO latch and
  permission-footer reader independent, and return anchored readings for recognized Muse dialogs/overlays.
- `R-NDD3T`, `R-ECBZT` (`CONTRACT/session-status-row.md`), `R-84Y3C` (`CONTRACT/launch-agent-options.md`), and
  `R-JP4QM`, `R-SHZAK` (`CONTRACT/harness-muse.md`): Classify only pending user-directed questions/approvals as
  `Waiting` separate from blocked marks, never send answers to Muse prompts, and keep production Muse launch flags
  unchanged.
- `R-48XTJ`, `R-STXSN` (`INTERNALS.md`): Keep all per-harness waiting/reader decisions in exhaustive dispatch mapped in
  `agent_kind/mod.rs` and keep product parts reconciled with module specs in the same PR.
- `R-Z9TZJ` (`scripts/INTERNALS.md`) and `R-J8PDG`, `R-TX2BM`, `R-7241Y` (`crates/farhelm/INTERNALS.md`): Manually
  review captured fixture diffs for short (<3-char) author-name parts/PII, and keep Muse drift tests from touching real
  user vendor configuration.

### Must change

All six spec updates below follow directly from the settled TODO entry and maintainer answers (no maintainer-gated
category 1/2/3 spec approval required); carry every edit in PR 1 alongside the code and fixtures:

1. **`R-WY0MX` (`CONTRACT/harness-muse.md`)** — _follows directly from settled behavior_
   - **Current text:** Summary:
     `Muse's screen reader recognizes Working, Thinking, the composer at rest and the workspace-trust question; other screens use generic activity status (known gap in detail).`
     Detail records the unverified in-conversation questions/approvals known gap.
   - **Planned new text:** Summary:
     `Muse's screen reader recognizes Working, Thinking, the composer at rest, verified question and approval dialogs (including workspace trust), and non-waiting overlays; unfamiliar screens use generic activity status.`
     Detail updated to state verified dialog/overlay recognition, remove the unverified-dialogs known gap (or narrow
     only if live capture leaves a concrete uncaptured variant), and update `enforced_by`.
2. **`R-9PXZ6` (`CONTRACT/agent-integration.md`)** — _follows directly from settled behavior_
   - **Current text:** Detail includes `, of which Muse's reader knows only workspace trust`.
   - **Planned new text:** Remove `, of which Muse's reader knows only workspace trust` from the detail paragraph
     (summary stays accurate) and update `enforced_by` with the new Muse dialog test.
3. **`R-E7RV8` (`CONTRACT/notifications-alerts.md`)** — _follows directly from settled behavior_
   - **Current text:** Summary:
     `Only Claude, Codex and Antigravity (ACP) report Waiting generally; Muse and Antigravity (TUI) report it for workspace trust only and may show Idle while awaiting an answer (accepted).`
     Detail lists Muse alongside Antigravity (TUI) as trust-only.
   - **Planned new text:** Summary:
     `Only Claude, Codex, Muse and Antigravity (ACP) report Waiting generally; Antigravity (TUI) reports it for workspace trust only and may show Idle while awaiting an answer (accepted).`
     Detail moves Muse to general Waiting beside Claude and Codex, leaving only Antigravity (TUI) in the trust-only
     accepted gap (narrowing only if live capture leaves a concrete unrecognized Muse dialog kind).
4. **`R-H5FRR` (`crates/farhelm-supervisor/src/agent_kind/INTERNALS.md`)** — _follows directly from settled behavior_
   - **Current text:** Summary limits waiting to the trust menu with `(accepted gap in detail)`; detail cites only
     1.4.14 manual captures, omits recognized overlays, and records the unverified-dialogs accepted gap.
   - **Planned new text:** Update summary and detail to name the captured version (`<version>`), describe the verified
     approval, question, and non-waiting overlay anchors and Waiting > Working precedence, remove (or narrow) the
     accepted gap, update `enforced_by`, and add a dated Vendor observation in
     `spec-lore/crates/farhelm-supervisor/src/agent_kind/HISTORY.md`.
5. **`R-JBW6Q` (`crates/farhelm-supervisor/src/agent_kind/INTERNALS.md`)** — _follows directly from settled behavior_
   - **Current text:**
     `The older Muse trust-only fixtures stay as trust-question evidence; the 1.4.14 directory also holds working and idle captures.`
   - **Planned new text:**
     `The older Muse trust-only fixtures (1.4.10-R6427.1) stay as trust-question evidence; 1.4.14 holds working, idle and trust captures, and <version> adds captured approval, question and overlay screens.`
6. **`R-PQ813` (`crates/farhelm-supervisor/src/agent_kind/INTERNALS.md`)** — _follows directly from settled behavior_
   - **Current text:** Detail bullet `- Muse uses its captured 1.4.10-R6427.1 and 1.4.14 startup trust menus.`
   - **Planned new text:** Update bullet to include `<version>` (`1.4.10-R6427.1, 1.4.14 and <version>`) and any
     observed layout/footer differences, with a dated Vendor observation in
     `spec-lore/crates/farhelm-supervisor/src/agent_kind/HISTORY.md`.

### Planning concern answers

- Root `INTERNALS.md` concern triggers (`R-3BX7G`, `R-6D400`, `R-RDJKN`, `R-ZM4W8`, `R-QMPWJ`, `R-C5698`): All **No**
  (`AgentKind::waiting_alert_support()` is an in-process Rust method, not a wire field; no schema, host-wire, release
  site, or installer changes).
- Path-independent checks:
  - Pinned screen-reader fixtures: **Yes** — opened `crates/farhelm-terminal-emulator/CONTRACT.md` (`R-DRWQE`) and
    `crates/farhelm-supervisor/src/agent_kind/INTERNALS.md` (`R-A47QM`); no wire/persisted format changes.
  - Per-harness branches: **Yes (confined to allowed exhaustive dispatch sites)** — opened `INTERNALS.md` (`R-48XTJ`)
    and `crates/farhelm-supervisor/src/agent_kind/mod.rs`.
  - All other path-independent checks: **No**.

## Release note

**Muse Code sessions now show as Waiting for questions and approval prompts.** Farhelm recognizes Muse's in-conversation
question and approval screens, so waiting sounds and ntfy waiting alerts now cover Muse sessions alongside Claude Code
and Codex.
