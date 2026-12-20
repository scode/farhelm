# Goal: Fix Settings → Notifications waiting-switch description and search indexing (`notifications-waiting-copy`)

Fix the inaccurate trailing sentence in the Settings → Notifications waiting-alert switch description so it accounts for
blocked sessions (`farhelm agent notify`), derive Settings search concept synonyms for that switch directly from
built-in agents' advertised `WaitingAlertSupport` capabilities without hardcoding or hijacking agent-name queries, and
reconcile the affected module manifests and specs.

## Source TODO entry (verbatim)

- **Fix the Settings → Notifications waiting-switch description and search indexing.** Under Settings → Notifications
  (`crates/gui/farhelm-gui/src/settings/ntfy.rs`), the Waiting alert switch note ends with "Other agents never show as
  waiting.", which is inaccurate because any agent session that marks itself blocked via `farhelm agent notify` shows as
  waiting. Fix the wording so it accounts for blocked sessions, and check whether the dynamic agent list in that note
  should also be indexed by Settings search. From plan `muse-waiting-status-detection`.

## Decisions already made

1. **Waiting switch copy (settled 2026-12-19):** Replace `"Other agents never show as waiting."` in `waiting_agents()`
   (`crates/gui/farhelm-gui/src/settings/ntfy.rs`) with:
   `"Other agents are not detected automatically here; any session that reports itself blocked shows as waiting and uses Agent is blocked below."`
   So the full rendered note reads:
   `"Covers questions and approvals in Codex, Claude Code, Muse Code and Antigravity (ACP). In Antigravity, only folder-trust prompts. Other agents are not detected automatically here; any session that reports itself blocked shows as waiting and uses Agent is blocked below."`
   (Subject to final polish from the step-11 holistic user-facing text review, keeping the meaning exact and never
   introducing the word `"ntfy"`, which `ntfy_search_hands_focus_over_only_if_the_user_has_not_moved_on` relies on.)
2. **Settings search indexing & capability-driven synonyms (settled 2026-12-19):**
   - Keep built-in agent names **out** of `Switch::Waiting`'s Settings search entry so searching `"codex"`, `"claude"`,
     `"muse"`, `"antigravity"`, or `"claude folder trust"` keeps landing on that agent's own **Agents** page first
     (`Section::Notifications` precedes `Section::Agent(_)` in `Section::all()`, and Settings search has no relevance
     ranking).
   - Add concept synonyms for `Switch::Waiting` via `Entry::synonyms()` (not synthetic non-UI lines in `Entry::help`,
     which `Entry::excerpt()` renders to the user).
   - **Mandatory capability-driven rule from the maintainer:** The synonyms MUST NOT be hardcoded independently of agent
     capabilities (which would drift over time). Derive them dynamically from `LaunchHarness::BUILT_INS` and
     `AgentKind::waiting_alert_support()` (e.g. a helper in `ntfy.rs` called by `search.rs`, mapping every
     `WaitingAlertSupport` variant exhaustively: include `"questions"` and `"approvals"` when any built-in advertises
     `WaitingAlertSupport::QuestionsAndApprovals`, and `"folder-trust"` / `"prompts"` when any built-in advertises
     `WaitingAlertSupport::WorkspaceTrustOnly`).
   - Record the agent-name scoping rule in `R-JTDBW` (`CONTRACT/settings-and-preferences.md`).
3. **Per-PR review gate:** Single fresh-context **Opus 5.5** agent at **high** effort with the general review charter
   below.
4. **Delegation mode:** Explicit no-workhorse mode.

## Implementation outline and requirement sources

### Requirement sources

- **User request & settled decisions:** Fix the inaccurate `"Other agents never show as waiting."` sentence in
  `ntfy.rs`, keep agent names out of `ntfy-waiting` Settings search while indexing capability-derived concept synonyms
  (`questions`, `approvals`, `folder-trust`, `prompts`) from `WaitingAlertSupport`, and remove the covered `TODO.md`
  entry.
- **Binding repository constraints:** `R-GY219` (waiting switch wording derived from what Farhelm reads on each built-in
  agent), `R-KFV1D` & `R-ZXCRA` (blocked sessions show as waiting everywhere in the app), `R-5M4P1` & `R-0880Z` &
  `R-P9EN0` (Waiting vs Blocked ntfy alert separation), `R-JTDBW` & `R-2KR14` & `R-AP3N5` (Settings search semantics and
  section-grouped cards), `R-48XTJ` (exhaustive harness/capability dispatch).
- **Planner-proposed implementation choices:**
  - Expose a small capability-driven helper `pub(super) fn waiting_search_synonyms() -> Vec<&'static str>` (or `String`)
    in `crates/gui/farhelm-gui/src/settings/ntfy.rs` that exhaustively inspects `WaitingAlertSupport` across
    `LaunchHarness::BUILT_INS`, and wire it into `Entry::synonyms()` for `Switch::Waiting` in
    `crates/gui/farhelm-gui/src/settings/search.rs` (changing `Entry::synonyms()` to return `Cow<'static, str>` or
    `String`, or combining a static arm with the capability helper).
  - Fix the two manifest-honesty gaps identified by planning spec-compliance review: add
    `implements_rules = ["R-TJ3KT"]` to `crates/gui/farhelm-gui/src/settings/ntfy/CONTRACT.md` and add the 9 undeclared
    `depends` to `crates/gui/farhelm-gui/src/settings/search/CONTRACT.md`.

### Planned work (1 PR)

- **PR 1 (`plan/notifications-waiting-copy/01-waiting-copy-and-search`):**
  1. Update `waiting_agents()` and its unit test `the_waiting_switch_names_the_agents_whose_waits_are_read` in
     `crates/gui/farhelm-gui/src/settings/ntfy.rs`.
  2. Add a capability-driven helper in `crates/gui/farhelm-gui/src/settings/ntfy.rs` that exhaustively matches
     `WaitingAlertSupport` across `LaunchHarness::BUILT_INS` to emit concept keywords (`questions`, `approvals`,
     `folder-trust`, `prompts`) without hardcoding agent names or fixed strings decoupled from capabilities, and wire it
     into `Entry::synonyms()` in `crates/gui/farhelm-gui/src/settings/search.rs` alongside the existing `"push phone"`
     synonyms so `"push"` and `"phone"` continue matching `ntfy-waiting`.
  3. Add unit tests in `crates/gui/farhelm-gui/src/settings/search/tests.rs` verifying:
     - `"questions"`, `"approvals"`, `"folder-trust"`, and `"prompts"` match `ntfy-waiting`;
     - `"codex"`, `"claude"`, `"muse"`, `"antigravity"`, and `"claude folder trust"` do **not** match `ntfy-waiting`
       ahead of the agent's own Settings page;
     - `"send ntfy"` still matches only `ntfy-enabled`;
     - capability-driven synonym derivation stays exhaustive over `WaitingAlertSupport`.
  4. Check Notifications GUI goldens (`crates/gui/farhelm-gui/tests/goldens.txt`) and refresh if line wrapping shifts
     any rendered Notifications scene.
  5. Apply every spec, history, and manifest edit in `## Spec compliance` `### Must change` below (`R-JTDBW` summary,
     detail, and `enforced_by:` in `CONTRACT/settings-and-preferences.md`, the 2026-12-19 confirmation entry in
     `spec-lore/HISTORY.md` per `R-SMCM7`, `settings/ntfy/CONTRACT.md`, and `settings/search/CONTRACT.md`) and run
     `python3 -B scripts/spec-for check`.
  6. Remove the covered `TODO.md` entry in `## Immediate` and add a `releasing/changelog.d/` fragment per `AGENTS.md`
     ("Changelog fragments").
  7. Run the step-11 holistic user-facing text review (`.agents/user-facing-text-review.md`, hard-coded to
     `gemini-4-neon` high via Antigravity) since user-visible in-app copy changed. Validate with `farhelm-gui` tests
     (`scripts/record-test-run.py`), `cargo clippy`, `cargo fmt`, `python -B scripts/check-test-sleeps.py`,
     `dprint check`, `python3 releasing/check-changelog.py format`, and `python3 -B scripts/spec-for check` per
     `.agents/test-evidence.md` and `.agents/validation.md`.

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

Supply the request, decisions, outline, current diff, and proposed departure. Apply the unattended fallback boundary
below.

## The checkout

This goal runs inside the checkout the executing session runs in — the nearest Git worktree or jj workspace containing
the session's working directory. Confirm that a remote of that nearest checkout points at GitHub repository
`scode/farhelm` before starting the resume protocol; otherwise stop and write nothing. Every project path here is
relative to that checkout's root.

## Resume protocol

Right after confirming the checkout, obtain the plan's record directory with
`cargo xtask records path plan/notifications-waiting-copy` (`plans/.agents/outside-files.md`, "Files outside the
repository") and invoke `agent-resumeable` with that record's `log.md`. Cross-check any existing `log.md` against open
`plan/notifications-waiting-copy/*` PRs on GitHub and any `## Decisions` in this file. Follow
`plans/.agents/executing.md`, "Executing one plan".

## Execution mode

Explicit **no-workhorse mode**: do not delegate work to weaker models or lower effort, and do not invoke, load, or
follow `scode-galaxy-brain` or `scode-model-routing` (stop `scode-galaxy-brain` if active). Same-model sub-agents at the
executing session's own model and effort are allowed at the executing agent's judgment. The sub-agents required by
`plans/AGENTS.md`, "Sub-agents this file requires" (including the step-11 `gemini-4-neon` high user-facing text review),
and the Opus 5.5 high review gate below are exempt. Launch non-native models via `scode-harness-shellout`.

## PR discipline

Build a linear stack of draft PRs on the step-6 base (`main@origin`, or this plan's own open PRs on resume, never
rebasing mid-stack or before delivery per `plans/.agents/executing.md`, steps 6, 8, and 11) using `jjstack`. Name
bookmarks `plan/notifications-waiting-copy/<nn>-<short-name>`. Never mark a PR ready, never merge, never edit `plans/`,
and never edit `website/src/content/docs/`. Restructure PRs in place rather than stacking fixups. Follow `AGENTS.md`
("Conventional Commits", "Changelog fragments", "TODO.md and FLAKES.md", "Tests and validation").

## Review gate

Before finishing any PR, run a single fresh-context **Opus 5.5** agent at **high** effort (explicit demand; native or
via `scode-harness-shellout`) with this complete charter:

> Review the PR's changes for general correctness (bugs, unhandled cases, broken invariants, wrong behavior against the
> goal's acceptance criteria), design (whether the shape of the change fits the codebase and the goal, and whether a
> simpler shape would), and idiomatic code for the languages involved; report findings to the named findings file, most
> severe first, with the file, the quoted code, what is wrong, and the smallest fix; edit nothing and touch no VCS
> state.

Pass the executing checkout root, PR commit range or bookmark, this goal file with any `## Decisions`, and a scratch
findings path. Resolve findings before spec-compliance review.

## Resource watchdog

Right after the resume protocol and before the first delegation, start `scode-build-goal`'s Deno `scripts/watchdog`
(resolved with `realpath`). Place its status file at `farhelm-plan-notifications-waiting-copy-watchdog.json` in the
parent directory of the executing checkout (never in the record directory). Watch the executing checkout root, `$HOME`,
`/tmp`, the status file's parent directory, your `/tmp/farhelm-tmp/<id>/` scratch directory, and any worktree/build
directory on another filesystem at a 60-second interval with default alert thresholds. Verify on throwaway scratch files
first, run `watchdog check` before launches and at natural boundaries, act immediately on alerts/stale states, and stop
owned monitors at close.

## Decision logging and unattended fallback

Log major decisions in `log.md` with a `DECISION` label and alternatives considered. Per `plans/AGENTS.md`, "Unattended
means no questions", never ask the maintainer anything in conversation — not even an optional question or offer. Resolve
routine forks within agreed scope and log them; block via `queue block` (`plans/.agents/executing.md`, step 10) for any
material scope expansion, weakened guarantee, or unlisted maintainer-gated spec change. Put things to know and optional
follow-ups into the final report as statements.

## Done criterion

Every PR exists as a draft, passes its Opus 5.5 high review gate, passes the combined step-8/step-11 spec-compliance
review, passes the step-11 holistic user-facing text review, passes validation (including GUI goldens), removes the
covered `TODO.md` entry, and satisfies the latest `## Decisions` entry if any. Delivering the report is the executor's
closing step.

## Spec compliance

Governs execution-time spec-compliance review (`plans/.agents/executing.md`, steps 8 and 11) and
`.agents/spec-compliance-review.md`, "Repeating a review". Any unlisted rule change needing the maintainer is a block
(`plans/.agents/executing.md`, step 10). Verified local text and spec corrections do not restart ordinary code review,
scope reassessment, or unaffected runtime checks.

### Must honor

- `R-GY219` (`CONTRACT/notifications-alerts.md`): The waiting switch says which agents it covers, worded from what
  Farhelm can read on each built-in agent's screen or learn from a directly integrated agent's protocol.
- `R-5M4P1`, `R-0880Z`, `R-P9EN0`, `R-WDN9G`, `R-E7RV8`, `R-5TEBF`, `R-645Y8` (`CONTRACT/notifications-alerts.md`):
  Waiting vs Blocked ntfy alert separation, screen/protocol waiting semantics, and alert content wording stay intact.
- `R-TJ3KT` (`CONTRACT/security.md`): The Notifications card's alert-content disclosure continues stating that blocked
  alerts carry agent-written text.
- `R-KFV1D`, `R-ZXCRA` (`CONTRACT/session-status-row.md`): Blocked sessions read as waiting everywhere in the app.
- `R-2KR14`, `R-AP3N5` (`CONTRACT/settings-and-preferences.md`): Settings search groups results one card per section in
  section order, preserves ordinary excerpts, and agent-name searches continue finding each agent's Agents page.
- `R-84MEN` (`crates/gui/farhelm-gui/src/settings/ntfy/CONTRACT.md`), `R-82HQS`
  (`crates/gui/farhelm-gui/src/settings/ntfy/INTERNALS.md`), `R-NJES0`, `R-XWXS5`
  (`crates/gui/farhelm-gui/src/components/CONTRACT.md`), `R-8E0C9` (`CONTRACT/keyboard-focus.md`): Single `NtfyAlerts`
  form, accessible switch label/help/role, and `"ntfy"` not introduced into `waiting_agents()`.
- `R-48XTJ`, `R-SMCM7` (`INTERNALS.md`): Exhaustive dispatch over `WaitingAlertSupport` and built-in harnesses; no
  hardcoded agent list; record the 2026-12-19 maintainer confirmation for `R-JTDBW` in `spec-lore/HISTORY.md`.

### Must change

1. **`R-JTDBW` (`CONTRACT/settings-and-preferences.md`) + `spec-lore/HISTORY.md` (`R-SMCM7`) — Confirmed with maintainer
   (2026-12-19):**
   - **Current (summary):**
     `Settings **Search** finds settings by section, label or help text; while active, the list shows matching sections under group headings with counts.`
   - **Current (detail):** `The **Search** field sits above the section list.`
   - **Planned new (summary):**
     `Settings **Search** finds settings by section, label, help text or synonyms, excluding dynamically enumerated built-in agent names outside Agents (details); while active, the list shows matching sections under group headings with counts.`
   - **Planned new (detail):**
     `The **Search** field sits above the section list. Settings outside the Agents sections omit dynamically enumerated built-in agent names (such as the waiting-alert and blocked-agents notes under Notifications) from search indexing so searching an agent's name still lands on that agent's own Settings page; the waiting switch indexes capability-derived concept synonyms (questions, approvals, folder-trust prompts) instead.`
     (Also add the new waiting-switch synonym and agent-name scoping tests in
     `crates/gui/farhelm-gui/src/settings/search/tests.rs` to `enforced_by:`.)
   - **History (`spec-lore/HISTORY.md`, under `## Settings and shared preferences`, per `R-SMCM7`):** Add a dated
     `2026-12-19` entry citing `R-JTDBW` recording that Settings search omits dynamically enumerated built-in agent
     names outside the Agents sections and indexes capability-derived concept synonyms from `WaitingAlertSupport`
     (`questions`, `approvals`, `folder-trust`, `prompts`) on the waiting switch.
2. **`crates/gui/farhelm-gui/src/settings/ntfy/CONTRACT.md` — Manifest honesty (`fix in this work`, follows directly
   from settled behavior):**
   - Add `implements_rules = ["R-TJ3KT"]` (since `ntfy.rs` renders the `R-TJ3KT` alert-content disclosure).
3. **`crates/gui/farhelm-gui/src/settings/search/CONTRACT.md` — Manifest honesty (`fix in this work`, follows directly
   from settled behavior):**
   - Add the 9 undeclared `depends` reported by `spec-for check --warnings` (`crates/farhelm-proto/src/launch`,
     `crates/gui/farhelm-gui/src/harness`, `crates/gui/farhelm-gui/src/store`,
     `crates/gui/farhelm-gui/src/settings/containers`, `crates/gui/farhelm-gui/src/settings/credentials`,
     `crates/gui/farhelm-gui/src/settings/custom_agents`, `crates/gui/farhelm-gui/src/settings/ntfy`,
     `crates/gui/farhelm-gui/src/settings/recipes`, `crates/gui/farhelm-gui/src/settings/tensorlake`).

### Planning checklist of concerns

- `R-3BX7G`, `R-6D400`, `R-RDJKN`, `R-ZM4W8`, `R-QMPWJ`, `R-C5698`: All No (client-side GUI copy and Settings search
  index only).
- Outbound connection / credential / trust / destructive action: No.
- Per-harness branch: Exhaustive over `WaitingAlertSupport` and `LaunchHarness::BUILT_INS`.

## Release note

No release note needed.
