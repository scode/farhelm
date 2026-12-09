# Plan: Refine `R-RCF9H` and `R-VRQS8` wording and citations

Slug: `oauth-credential-spec-wording`

## Goal

Apply the maintainer-approved wording and citation refinements to product rules `R-RCF9H` (`CONTRACT/global.md`) and
`R-VRQS8` (`CONTRACT/environments-credentials.md`), reconcile the matching intro paragraph of
`CONTRACT/environments-credentials.md` (`R-4DGJ9`), record the dated maintainer confirmation in `spec-lore/HISTORY.md`
(`R-SMCM7`), and remove the corresponding `TODO.md` entry.

Acceptance criteria:

- `CONTRACT/global.md` carries the exact maintainer-approved `R-RCF9H` summary, detail heading, detail prose,
  `Coverage:` line, and `enforced_by` citations recorded under `## Spec compliance` below.
- `CONTRACT/environments-credentials.md` updates lines 11–12's intro restatement of `R-RCF9H` to say
  `agent vendor OAuth` and carries the exact maintainer-approved `R-VRQS8` summary, detail prose, `Coverage:` line, and
  `enforced_by` citations recorded under `## Spec compliance` below.
- `spec-lore/HISTORY.md` records a dated entry confirming the refined wording for `R-RCF9H` and `R-VRQS8` (citing the
  planning decision).
- `python3 -B scripts/spec-for check` exits 0 with 0 errors and no longer emits the `R-VRQS8` `previously` history-word
  warning, and `dprint check` passes on all changed files.
- `TODO.md` no longer contains the `Refine R-RCF9H and R-VRQS8 wording and citations.` entry.

## Decisions already made

Settled with the maintainer during planning (explicit product-rule wording approvals on the planning questions page); do
not silently reverse or reword:

- **`R-RCF9H` wording approved verbatim** (both summary and detail, including `Coverage:` and the two existing test
  citations beside `review` in `enforced_by`, plus reconciling `CONTRACT/environments-credentials.md` lines 11–12).
- **`R-VRQS8` wording approved verbatim** (both summary and detail, including replacing `"previously delivered"` with
  `"already on the host"`, adding the failed-lookup deferral clause citing `R-JGYNP`, and adding `Coverage:` plus
  `endpoint_lookup_failures_preserve_the_shared_file_and_fail_dependent_pushes` and `review` in `enforced_by`).
- **Review gate:** A single fresh-context Opus 5.5 agent at high effort with the general review charter below.
- **Execution mode:** Explicit no-workhorse mode.
- **Release note:** `No release note needed.`

## Checkout and resume protocol

This goal runs inside a checkout of GitHub repository `scode/farhelm` — specifically the nearest Git worktree or jj
workspace containing the executing session's working directory (never an enclosing checkout). Before touching anything
else, confirm that at least one remote of that checkout points to `scode/farhelm`; if not, stop immediately without
creating or writing any log. Every project path in this file is relative to the root of the checkout the executing
session runs in.

Immediately after confirming the checkout, resolve the plan's working log path via
`cargo xtask records path plan/oauth-credential-spec-wording` (`plans/.agents/outside-files.md`, "Files outside the
repository") and invoke the `agent-resumeable` skill on `log.md` in that directory. If `log.md` already exists, read it
in full and cross-check it against GitHub PRs and local jj state (`plans/.agents/executing.md`, "Executing one plan",
step 7) before resuming; if it does not exist, this is a fresh start.

## Execution mode

Explicit no-workhorse mode: do not delegate any unit of your own decomposition to a weaker model or lower effort than
your own, and do not invoke, load, or follow `scode-galaxy-brain` or `scode-model-routing` at any point (if
`scode-galaxy-brain` is active when the run starts, treat this explicit no-workhorse choice as the instruction to stop
it). Same-model sub-agents at your own model and effort are allowed at your judgment.

The sub-agents required by `plans/AGENTS.md`, "Sub-agents this file requires" (resume check, cold read of a Blocked
question or report, and the spec-compliance review), plus the per-PR review gate demanded below and any scope
reassessment review, are exempt from any no-delegation restriction. Launch any sub-agent whose demanded model is not
available natively through `$scode-harness-shellout`.

## Resource watchdog

Right after the resume protocol and before any delegation, start the `scode-build-goal` resource watchdog: locate
`scripts/watchdog` next to the `scode-build-goal` skill's `SKILL.md` with symlinks resolved (`realpath`). Put its status
file at `farhelm-plan-oauth-credential-spec-wording-watchdog.json` in the parent directory of the executing checkout
(never inside the `plan/oauth-credential-spec-wording` record directory). Pass `--path` for the executing checkout root,
`$HOME`, `/tmp`, the directory holding the status file, your session scratch directory, and any worktree/build directory
later created on another filesystem, at a 60-second interval with default alert thresholds.

Follow `scode-build-goal`, "Resource watchdog", for harness-specific setup, throwaway pre-flight verification,
`watchdog check --status <file>` before workload launches and at natural boundaries, acting on alerts/monitoring
failures, recording handles in `log.md`, reconciling fresh existing heartbeats on resume, and stopping owned monitors on
close.

## Implementation outline and requirement sources

### Requirement sources

- **Original request (`TODO.md` verbatim):**
  > **Refine `R-RCF9H` and `R-VRQS8` wording and citations.** Follow-up from `remove-oauth-credential-shipping` (#5218,
  > #5221): reword `R-RCF9H` in `CONTRACT/global.md` to say "agent vendor OAuth tokens" (or name the harnesses) so read
  > alone it cannot be misread as forbidding GitHub OAuth tokens (`gh auth token`); add test citations beside `review`
  > in `R-RCF9H`'s `enforced_by` for the two existing tests pinning that no login credential kind exists and that Claude
  > launch credentials carry only endpoint keys; and note in `R-VRQS8` (`CONTRACT/environments-credentials.md`) that a
  > failed helm credential lookup defers removing the old Claude subscription token until the next successful
  > connection.
- **Maintainer planning decisions:** Recorded under "Decisions already made" and word-for-word under
  `## Spec compliance` below.
- **Binding repository constraints:**
  - `.agents/spec-compliance-review.md`, "Rules that need the maintainer": reproduce the maintainer-approved wording for
    `R-RCF9H` and `R-VRQS8` exactly.
  - `INTERNALS.md`, `R-4DGJ9` and `R-SMCM7`: reconcile the matching intro restatement in
    `CONTRACT/environments-credentials.md` and record the dated confirmation in `spec-lore/HISTORY.md`.
  - `AGENTS.md`, "Conventional Commits", "Changelog fragments", "TODO.md and FLAKES.md", and "Tests and validation"
    (documentation/spec-only change: do NOT run Rust, JavaScript, desktop, installer, or provisioning tests; run
    `python3 -B scripts/spec-for check` and `dprint check` on changed files; `docs:` PR needs no changelog fragment).
  - `plans/.agents/executing.md`, "Executing one plan": never edit `plans/`, and run the execution-time spec-compliance
    review before pushing the spec-editing PR (step 8) and on the whole stack before delivery (step 11).

### Outline

Single PR (`plan/oauth-credential-spec-wording/01-refine-oauth-spec-rules`, type `docs:`):

1. **Edit `CONTRACT/global.md` (`R-RCF9H`):**
   - Replace `R-RCF9H`'s summary, detail heading, detail prose, and `enforced_by` with the exact maintainer-approved
     text under `## Spec compliance` below.
2. **Edit `CONTRACT/environments-credentials.md` (intro + `R-VRQS8`):**
   - Update lines 11–12's intro restatement from `vendor OAuth or consumer subscription credentials` to
     `agent vendor OAuth or consumer subscription credentials` (`R-4DGJ9`).
   - Replace `R-VRQS8`'s summary, detail prose, and `enforced_by` with the exact maintainer-approved text under
     `## Spec compliance` below.
3. **Update `spec-lore/HISTORY.md` (`R-SMCM7`):**
   - Append a dated confirmation entry citing `R-RCF9H` and `R-VRQS8` under `## Harnesses and agent integration` (beside
     the 2026-12-08 `R-RCF9H`/`R-VRQS8` entry) recording the maintainer's 2026-12-09 planning-page approval of the
     refined wording and `R-VRQS8` lookup-failure deferral clause.
4. **Update `TODO.md`:**
   - Remove the `Refine R-RCF9H and R-VRQS8 wording and citations.` entry.
5. **Validation:**
   - Run `dprint fmt` / `dprint check` on the changed Markdown files.
   - Run `python3 -B scripts/spec-for check` (and verify with `--warnings` that `R-VRQS8`'s `previously` warning is gone
     and no new warning or error was introduced).
   - Do not run Rust, JavaScript, desktop, installer, or provisioning test suites (pure spec/docs change per
     `AGENTS.md`, "Tests and validation").

## Scope reassessment

Before implementing a substantial departure from the outline (for example, adding Rust tests or changing runtime code),
run a fresh-context review at your own model and effort using this exact charter, supplying the original request,
settled decisions, outline, current diff, and proposed departure:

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

## PR discipline and stack rules

Build a linear stack on `main@origin` (or on this plan's own open `plan/oauth-credential-spec-wording/*` PRs when
resuming, never on another plan's PRs) using the `jjstack` skill, set up per `plans/.agents/executing.md`, "Executing
one plan". Name bookmarks `plan/oauth-credential-spec-wording/<nn>-<short-name>` (here
`plan/oauth-credential-spec-wording/01-refine-oauth-spec-rules`). Keep PRs as drafts; never mark a PR ready and never
merge. Restructure existing PR commits rather than stacking fixup commits on top. Never edit anything under `plans/`.
Follow `AGENTS.md`, "Conventional Commits", "Changelog fragments", and "Tests and validation".

## Review gate

Before finishing any PR in this stack, delegate an independent review of its diff to a **single fresh-context Opus 5.5
agent at high effort** (explicit demand for model `Opus 5.5` and effort `high`, launched natively or through
`$scode-harness-shellout`; do not substitute a weaker model or lower effort). Supply the repo root (the checkout the
executing session runs in), the commit range or bookmark to review, the private findings file path in your scratch
directory, and this complete charter:

> Review the PR's changes for general correctness (bugs, unhandled cases, broken invariants, wrong behavior against the
> goal's acceptance criteria), design (whether the shape of the change fits the codebase and the goal, and whether a
> simpler shape would), and idiomatic code for the languages involved; report findings to the named file, most severe
> first, with the file, the quoted code, what is wrong, and the smallest fix; edit nothing and touch no VCS state.

Address all valid findings before moving on.

## Decision logging, unattended fallback, and done criterion

Log every consequential fork in the plan's working log (`plan/oauth-credential-spec-wording`'s `log.md`) with a
scannable `DECISION` label and the alternatives considered.

Unattended fallback: never ask the maintainer anything in conversation — no harness question tool, no approval prompt,
no "want me to also...?" or menu of optional next steps (`plans/AGENTS.md`, "Unattended means no questions"). Resolve
routine formatting or wording details outside the approved product-rule texts within the agreed scope and log them as
`DECISION`. Any change to a product rule's wording not approved below, or any unexpected conflict with other rules or
tests that needs a product decision, is a block (`plans/.agents/executing.md`, "Executing one plan", step 10). Put
things the maintainer should know and optional follow-ups in the closing report, never as questions.

Done criterion: every PR in the stack exists as a draft on GitHub, has passed its Opus 5.5 high review gate and the
execution-time spec-compliance review (`plans/.agents/executing.md`, steps 8 and 11), and satisfies the latest
`## Decisions` entry, if any. Delivering the report is the executor's closing step, not part of this goal.

## Spec compliance

Planning spec-compliance review commands:
`python3 -B scripts/spec-for CONTRACT/global.md CONTRACT/environments-credentials.md`, `--part global`,
`--part environments-credentials`.

### Must honor

- `R-SMCM7` (`INTERNALS.md`): Record the maintainer's confirmation of the refined `R-RCF9H` and `R-VRQS8` wording in
  `spec-lore/HISTORY.md`.
- `R-F64VS` (`INTERNALS.md`): Apply only the maintainer-approved wording for `R-RCF9H` and `R-VRQS8`.
- `R-4DGJ9` (`INTERNALS.md`): Reconcile `CONTRACT/environments-credentials.md` lines 11–12's restatement of `R-RCF9H` in
  the same change.
- `R-STXSN` (`INTERNALS.md`): Keep product parts and module contracts (`R-NKVFJ`, `R-Q15H7`) consistent.
- `R-15CW7` and `R-865TB` (`CONTRACT/environments-credentials.md`): Keep GitHub token selection and delivery clearly
  outside `R-RCF9H`'s prohibition.
- `R-JGYNP` (`CONTRACT/environments-credentials.md`) and `R-NKVFJ` (`crates/farhelm-helm/src/credentials/CONTRACT.md`):
  Keep `R-VRQS8`'s lookup-failure deferral consistent with preserving the shared launch-credentials file and both stamps
  on lookup failure.
- `R-765KA` (`CONTRACT/global.md`): Keep general user documentation truthful for ordinary operation without
  over-qualifying error paths.

### Must change

Both edits below were explicitly approved by the maintainer on the planning questions page (2026-12-09) and are carried
out in `plan/oauth-credential-spec-wording/01-refine-oauth-spec-rules`:

1. **`R-RCF9H` (`CONTRACT/global.md`)** — approved by maintainer:
   - **Current summary:**
     > - R-RCF9H: Farhelm does not store or ship vendor OAuth or consumer subscription credentials onto hosts on the
     >   user's behalf, for terms-of-service reasons; introducing or reintroducing any such support requires an explicit
     >   decision made with a human in the loop (the maintainer's explicit approval).
   - **Approved new summary:**
     > - R-RCF9H: Farhelm does not store or ship agent vendor OAuth or consumer subscription credentials onto hosts on
     >   the user's behalf, for terms-of-service reasons; introducing or reintroducing any such support requires an
     >   explicit decision made with a human in the loop (the maintainer's explicit approval).
   - **Current detail:**
     ```markdown
     ### R-RCF9H: No vendor OAuth or subscription credentials on hosts

     Farhelm does not accept, store, or deliver vendor OAuth tokens, refresh tokens, or consumer subscription login files
     onto any host (ordinary SSH hosts, Tensorlake sandboxes, or containers) on the user's behalf, for any harness.
     Introducing or reintroducing any support for shipping OAuth or consumer subscription credentials onto hosts requires an
     explicit decision made with a human in the loop (the maintainer's explicit approval); an agent must never add such
     support or authorize it as a logged decision (AGENTS.md, "Unattended runs").

     Why: shipping vendor OAuth credentials on a user's behalf risks violating provider terms of service.

     enforced_by: review
     ```
   - **Approved new detail:**
     ```markdown
     ### R-RCF9H: No agent vendor OAuth or subscription credentials on hosts

     Farhelm does not accept, store, or deliver agent vendor OAuth tokens, refresh tokens, or consumer subscription login
     files onto any host (ordinary SSH hosts, Tensorlake sandboxes, or containers) on the user's behalf, for any harness.
     Introducing or reintroducing any support for shipping agent vendor OAuth or consumer subscription credentials onto hosts
     requires an explicit decision made with a human in the loop (the maintainer's explicit approval); an agent must never
     add such support or authorize it as a logged decision (AGENTS.md, "Unattended runs").

     Why: shipping agent vendor OAuth credentials on a user's behalf risks violating provider terms of service.

     Coverage: the tests pin that no login credential kind decodes and that Claude launch credentials carry only endpoint
     keys; other harnesses and the human-in-the-loop approval requirement are review.

     enforced_by: test:crates/farhelm-proto/src/credentials.rs::removed_login_kinds_do_not_decode,
     test:crates/farhelm-helm/src/provisioning/agent_endpoints.rs::claude_environment_carries_only_the_selected_mode, review
     ```
   - **Reconciled intro prose (`CONTRACT/environments-credentials.md` lines 11–12, `R-4DGJ9`):** Change
     `Farhelm does not store or ship vendor OAuth or consumer subscription credentials (R-RCF9H in the global part);` to
     `Farhelm does not store or ship agent vendor OAuth or consumer subscription credentials (R-RCF9H in the global part);`.

2. **`R-VRQS8` (`CONTRACT/environments-credentials.md`)** — approved by maintainer:
   - **Current summary:**
     > - R-VRQS8: Upgrading drops saved Claude and Codex login entries and strips them from recipes (switching those
     >   agents to None without changing snapshots); connected hosts clear Farhelm-managed Claude OAuth tokens on next
     >   connect, while any previously delivered Codex auth.json stays on the host until signed out in Codex.
   - **Approved new summary:**
     > - R-VRQS8: Upgrading drops saved Claude and Codex login entries and strips them from recipes (switching those
     >   agents to None without changing snapshots); connected hosts clear Farhelm-managed Claude OAuth tokens on next
     >   connect (deferred past a failed credential lookup; detail), while any Codex auth.json already on the host stays
     >   until signed out in Codex.
   - **Current detail:**
     ```markdown
     ### R-VRQS8: Upgrading drops saved agent logins

     The upgrade deletes the login entries rather than keeping data Farhelm does not deliver (R-RCF9H). A Codex auth.json a
     host already received belongs to Codex: removing it is not among the configuration edits R-AHMF8 allows.

     enforced_by:
     test:crates/farhelm-helm/src/credentials_tests.rs::schema_107_drops_subscription_logins_and_preserves_everything_else,
     test:crates/farhelm-helm/src/provisioning/credential_delivery_tests.rs::schema_107_upgrade_clears_subscription_delivery_on_next_connect
     ```
   - **Approved new detail:**
     ```markdown
     ### R-VRQS8: Upgrading drops saved agent logins

     The upgrade deletes the login entries rather than keeping data Farhelm does not deliver (R-RCF9H). A failed helm
     credential lookup preserves the shared launch-credentials file (R-JGYNP), which defers removing the old Claude
     subscription token until the next successful connection. A Codex auth.json a host already received belongs to Codex:
     removing it is not among the configuration edits R-AHMF8 allows.

     Coverage: the schema-107 tests pin login removal and next-connect clearing, and the lookup-failure test pins shared-file
     preservation; their combined interaction is review.

     enforced_by:
     test:crates/farhelm-helm/src/credentials_tests.rs::schema_107_drops_subscription_logins_and_preserves_everything_else,
     test:crates/farhelm-helm/src/provisioning/credential_delivery_tests.rs::schema_107_upgrade_clears_subscription_delivery_on_next_connect,
     test:crates/farhelm-helm/src/provisioning/credential_delivery_tests.rs::endpoint_lookup_failures_preserve_the_shared_file_and_fail_dependent_pushes,
     review
     ```

### Planning concern answers

- `R-3BX7G` (supervisor wire): no — spec-wording and `TODO.md` edits only.
- `R-6D400` (terminal host wire): no — spec-wording and `TODO.md` edits only.
- `R-RDJKN` (release site and web): no — spec-wording and `TODO.md` edits only.
- `R-ZM4W8` (persisted state): no — schema 107 and stored data formats/defaults are unchanged.
- `R-QMPWJ` (running sessions): no — no session handoff, CLI, or path change.
- `R-C5698` (installer and updater layout): no — no installer, updater, uninstall, or Mac bundle change.
- Path-independent checklist (component compatibility, restart survival, installer/release site, taught CLI/terminal
  view, outbound connections/credentials/trust/destructive actions, per-harness branches outside code rules): all no (no
  runtime credential flow changes; spec text aligns with existing `R-JGYNP`/`R-NKVFJ` and `R-15CW7`/`R-865TB` behavior).

### Execution-time review

This plan requires the execution-time spec-compliance review (`plans/.agents/executing.md`, "Executing one plan", steps
8 and 11 — step 8 applies before pushing because this PR edits spec files). Any rule change not listed above, if it
needs the maintainer (`.agents/spec-compliance-review.md`, "Rules that need the maintainer"), is a block (step 10).

## Release note

No release note needed.
