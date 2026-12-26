# Goal: Keep fixed permanent-loss and running-session warnings visible in bulk Delete and bulk Stop

## Goal and acceptance criteria

In large bulk Delete and bulk Stop confirmations, per-session rows sit inside a scrolling list, so permanent-loss
warnings (connected sandbox or container sessions whose checkouts skip Trash and whose last session deletes the whole
environment), still-running or unknown-status sessions, and open terminal tabs can be buried below the fold. Pin a
fixed, warning-styled non-scrolling summary band above the scrolling list, update or clear it live as sessions change or
leave, and start focus on Cancel whenever a bulk Delete includes any disposable sandbox or container session.

Deliver a two-PR linear stack of draft PRs that satisfies every criterion below:

1. **PR 1 (`plan/bulk-delete-fixed-warnings/01-prompt-top-band`) — Narrow centered-only `Question::top_band`:**
   - Add a narrow centered-only `Question::top_band` builder option in `crates/gui/farhelm-gui/src/prompt.rs` forwarding
     to `DialogFrame::top_band` (accepting structured lines or a non-interactive render closure like `Question::tile`,
     never an interactive `AnyView`), so centered questions can pin a warning-styled non-scrolling summary above the
     scrolling body while falling back to whole-frame scrolling in very short windows (`R-GN61V`, `R-ZXHK1` theme tokens
     only).
   - Enforce centered-only rejection in `Question::ignored_by` (failing debug builds on anchored/inline questions per
     `R-DQ0GN`).
   - Replace the top band together with the frozen value on `Open::reword` (`R-DAVT7`) and hold non-Cancel answers until
     the reworded frame is on screen (`R-45WFZ`). Expose all top-band text to assistive technology before the scrolling
     list without spurious `Live::Polite` announcements (`R-R6TZG`, `R-AMCX3`).
   - Update `crates/gui/farhelm-gui/src/prompt/CONTRACT.md` (`R-4V48E`, `R-DQ0GN`, `R-DAVT7`, fixing the pre-existing
     "four" -> "six" centered-only count that also omitted `scroll_stop`) and add unit/GPUI tests in
     `crates/gui/farhelm-gui/src/prompt_tests.rs`.
2. **PR 2 (`plan/bulk-delete-fixed-warnings/02-bulk-warning-band-and-cancel-focus`) — Fixed warning band and Cancel
   focus in bulk Delete and bulk Stop:**
   - **Exhaustive provider wording (`R-48XTJ`, `R-0GR9Q`, `R-C2J4H`):** Add exhaustive per-provider fixed-band wording
     helpers in `crates/gui/farhelm-gui/src/environment_ui.rs` (handling sandbox-only, container-only, and mixed batches
     accurately — never mentioning snapshots for container-only selections, never comparing `ProviderKind` or hardcoding
     provider nouns in `session_list/bulk.rs`).
   - **Bulk Delete fixed warning band (`crates/gui/farhelm-gui/src/session_list/bulk.rs`):**
     - Whenever any listed target has (a) permanent non-Trash environment loss (connected or whole-resource sandbox or
       container sessions — stating that checkouts skip Trash and deleting the last session or whole resource removes
       the sandbox/container and all its files), (b) a session that is or may still be running (including authoritative
       and provisional `Unknown` per `R-8F034` and non-ended direct-agent `Error` — derived from `Target.guard` / raw
       status, never from `effectively_waiting` which maps blocked `Unknown` to `Waiting` per `R-12H9H`, and phrased in
       program-neutral terms such as "sessions", not "agents", per `R-PAD9D`), or (c) open terminal tabs that will close
       (derived cleanly from `Target.guard` so 0 <-> >=1 tab changes trigger `Prompt::reword` per `R-G7ACS` without
       redundant flags or spurious 1 <-> 2 tab rewords), render a warning-styled `Question::top_band` pinned above the
       scrolling list.
     - Update or clear the band in place when `Prompt::reword` runs as targets change or leave (`R-G7ACS`, `R-BW9DK`).
     - Keep per-row details (`R-MVW5B`, `R-FMMJV`) and **sidebar row order** unchanged (no risk-first resorting).
   - **Bulk Stop fixed warning band (`crates/gui/farhelm-gui/src/session_list/bulk.rs`):**
     - Share the same warning-styled `Question::top_band` surface for bulk Stop, summarizing still-running /
       possibly-running sessions (`!stop::shows_agent_ended`, never counting an ended session with open tabs as running,
       per `R-T55JR`, `R-X4PSX`, `R-94YRK`) and sessions with open terminal tabs that will close, updating or clearing
       in place on reword.
     - Keep bulk Restart/Replace (`Action::Start`) and `session_list/bulk_environment.rs` (bulk Suspend / Stop and
       suspend) out of scope.
   - **Initial Cancel focus (`R-YNKQ8`, `R-4PAGG`, `R-KJ5VF`):**
     - Start keyboard focus on **Cancel** in bulk Delete whenever **any** listed target is a disposable sandbox or
       container session (connected **or** whole-resource).
     - Keep single-session connected-environment Delete (`session_list/delete.rs`), ordinary bulk Delete with
       running/open-tab sessions (no sandboxes/containers), permanent trash deletion, and bulk Stop starting on Confirm.
     - Keep the marked bar and combined right-click marked menu sharing `bulk.rs::question` identically (`R-KJ5VF`).
   - **Specs, history, comments, tests, goldens, and bookkeeping:**
     - Update `CONTRACT/destructive-consent.md` (`R-MVW5B`, `R-FMMJV`) and `CONTRACT/keyboard-focus.md` (`R-YNKQ8`,
       `R-4PAGG`) per `## Spec compliance` `### Must change`, add the dated maintainer confirmation (`R-SMCM7`) to
       `spec-lore/HISTORY.md`, and grep and reconcile stale comments/citations (including `session_list/bulk.rs`'s
       `question()` doc comment, `R-4DGJ9`).
     - Add thorough GPUI tests in `crates/gui/farhelm-gui/src/session_list/bulk_tests.rs` (overflowing 25-row batches,
       connected-only sandbox, connected-only container, mixed sandbox + container, mixed connected + whole-resource,
       buried running/`Unknown`/non-ended direct-agent `Error`/open-tab targets, live reword updating/clearing the band
       including tab changes, `prompt-cancel` initial focus vs. ordinary running bulk Delete staying on Confirm, bulk
       Stop ended-with-tabs accuracy, and screen-reader accessibility of the fixed band per `R-R6TZG`).
     - Update GUI goldens if any existing golden scene changes (`plans/AGENTS.md`, "Trivial fixes go in the work, not
       the report").
     - Remove the source TODO entry from `TODO.md` and remove
       `review_feedback_queue/bulk-delete-question-buries-running-session.md` (updating
       `review_feedback_queue/INDEX.md`).

## Decisions already made

- **Visual surface (Option A — `Question::top_band`):** Maintainer chose a narrow centered-only `Question::top_band`
  forwarding to `DialogFrame::top_band` with warning styling (framed warning band pinned above the scrolling list, with
  Cancel focused when a sandbox/container session is present), over reusing the muted `Question::summary` line.
- **Scope (bulk Delete and bulk Stop):** Maintainer chose both bulk Delete and bulk Stop (closing
  `review_feedback_queue/bulk-delete-question-buries-running-session.md` completely), keeping bulk Restart/Replace and
  bulk Suspend / Stop and suspend (`bulk_environment.rs`) out of scope.
- **Row order (keep sidebar order):** Maintainer chose keeping sidebar order inside the scrolling list so rows do not
  jump around during live rewording while the fixed band above surfaces all warnings.
- **Cancel focus (bulk Delete with any sandbox/container session):** Maintainer chose starting focus on Cancel for any
  bulk Delete that includes a disposable sandbox or container session (connected or whole-resource), keeping
  single-session connected-environment Delete (an explicit bulk-only exception to `R-KJ5VF`) and ordinary
  running/open-tab bulk Delete on Confirm.
- **Rule changes approved:** Maintainer explicitly approved the updates to `R-MVW5B`, `R-FMMJV`, `R-YNKQ8`, and
  `R-4PAGG` on the planning questions page (2026-12-26).
- **Execution mode:** Explicit no-workhorse mode.
- **Review gate:** Option 1 — single fresh-context reviewer on `opus` with `high` reasoning effort.
- **Release note:** `No release note needed.` (settled by the maintainer; recorded in `## Release note`).

## Implementation outline and requirement sources

### Requirement sources

1. **User request & maintainer decisions:**
   - Source TODO (`TODO.md`): _"Keep a fixed permanent-loss warning visible in bulk Delete for connected sandbox or
     container sessions. Above the scrolling session list in bulk Delete (`session_list/bulk.rs`), always show a fixed
     warning summary whenever any marked connected sandbox or container session is included—stating that its checkout
     skips Trash and deleting the last session removes the whole environment—and start focus on Cancel whenever
     permanent non-Trash loss is possible. Keep the summary accurate as sessions leave the open question, and coordinate
     with `review_feedback_queue/bulk-delete-question-buries-running-session.md` so running-session and permanent-loss
     summaries share one fixed area. From plan `warnings-name-the-loss`."_
   - Related review queue item: `review_feedback_queue/bulk-delete-question-buries-running-session.md`.
   - Maintainer planning-page answers (2026-12-26): Option A (`Question::top_band`), bulk Delete + bulk Stop, sidebar
     order, bulk-env-only Cancel focus, and explicit approval of the four rule changes.
2. **Binding repository constraints:**
   - `AGENTS.md` ("Code rules", "Changelog fragments", "Tests and validation", "TODO.md and FLAKES.md"),
     `review_feedback_queue/AGENTS.md`, `plans/AGENTS.md`, `plans/.agents/executing.md`,
     `.agents/spec-compliance-review.md`, `.agents/user-facing-text-review.md`, `.agents/test-authoring.md`.
   - `R-48XTJ` (`INTERNALS.md`) and `R-0GR9Q`, `R-C2J4H`: exhaustive provider wording lives in
     `crates/gui/farhelm-gui/src/environment_ui.rs`; never branch on `ProviderKind` or hardcode provider nouns in
     `session_list/bulk.rs`.
   - `R-12H9H` / `R-8F034`: derive running/may-run and open-tabs from `Target.guard` and raw session status, never from
     `effectively_waiting` (`Target.status`).
   - `R-PAD9D`: keep running-session summary wording program-neutral ("sessions", not "agents").
3. **Planner-proposed implementation choices:**
   - Two-PR stack separating the generic `prompt::Question::top_band` primitive + `prompt/CONTRACT.md` (PR 1) from the
     `environment_ui.rs` + `session_list/bulk.rs` + product spec/history/bookkeeping changes (PR 2).
   - Keep `Target` free of redundant boolean flags by reading `DeleteGuard` / `SessionStopRequest` and raw status
     directly (preserving `Target` `PartialEq` reword triggers for `R-G7ACS`).

### Mechanisms reused vs. avoided

- Reuses `DialogFrame::top_band` unmodified (`crates/gui/farhelm-gui/src/components/dialog.rs`),
  `prompt::ask_rewordable` / `Open::reword`, `ProviderUi` in `environment_ui.rs`, and `Target.guard` /
  `stop::shows_agent_ended`.
- Avoids modifying `DialogFrame`, avoids interactive `AnyView` in `top_band`, avoids resorting rows, avoids touching
  `bulk_environment.rs` or `delete.rs`, and avoids changing wire protocols or supervisor guards.

### Planned paths for routing

- `crates/gui/farhelm-gui/src/prompt.rs`
- `crates/gui/farhelm-gui/src/session_list/bulk.rs`
- `crates/gui/farhelm-gui/src/environment_ui.rs`

## Scope reassessment

Before implementing any substantial departure from the outline above, run a fresh-context review at the executing
session's own model and effort with this charter verbatim:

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
which simpler alternative was ruled out). A close reuse-versus-duplication call within the agreed scope is decided after
reassessment and logged as `DECISION`. Repeated corrective reviews of the same component also trigger reassessment
before another repair round.

## The checkout

This goal runs inside the checkout the executing session runs in, identified as the GitHub repository `scode/farhelm`
(the nearest Git worktree or jj workspace containing the working directory, where any remote points at `scode/farhelm`,
never trying an enclosing checkout if the nearest fails). Confirm that identity first; if it does not match, stop before
the resume protocol and write nothing. Every repository path in this file is relative to that checkout's root.

## Resume protocol

Right after the checkout check, obtain the working log path via
`cargo xtask records path plan/bulk-delete-fixed-warnings` (`plans/.agents/outside-files.md`, "Files outside the
repository") and invoke the `agent-resumeable` skill with that record's `log.md`. If `log.md` already exists, read it in
full and cross-check it against GitHub PRs and jj state per `plans/.agents/executing.md`, "Executing one plan", step 7
rather than starting over. If it does not exist, treat this as a fresh start.

## Execution mode

Explicit **no-workhorse mode**:

- Do not send any unit of your own decomposition to a weaker model or a lower effort than your own.
- Do not invoke, load, or follow `scode-galaxy-brain` or `scode-model-routing` at any point. If `scode-galaxy-brain` is
  already active when this run starts, stop it immediately (explicit maintainer choice).
- Same-model, same-effort sub-agents are allowed at your judgment when they speed up independent investigations or
  implementation (using separate worktrees or jj workspaces if concurrent writers would conflict), while you retain
  ownership of the `jjstack` stack and every PR.
- Exempt sub-agents required by `plans/AGENTS.md`, "Sub-agents this file requires": the resume check, cold reads of
  Blocked questions and reports, the spec-compliance review (`.agents/spec-compliance-review.md`), the per-PR review
  gate below, scope reassessment, and the single final holistic user-facing text review
  (`.agents/user-facing-text-review.md`, hard-coded to `gemini-4-neon` at `high` effort via Antigravity).
- Launch any sub-agent whose required model is not natively available through `scode-harness-shellout`.

## PR discipline and conventions

- Use `jjstack` to build a linear stack of draft PRs on top of the step-6 base (`main@origin`, or the plan's own open
  PRs on resume — never another plan's PRs, and never rebase onto `main@origin` mid-stack or before delivery, per
  `plans/.agents/executing.md`, steps 6, 8, and 11).
- Bookmarks: `plan/bulk-delete-fixed-warnings/01-prompt-top-band` and
  `plan/bulk-delete-fixed-warnings/02-bulk-warning-band-and-cancel-focus`.
- Keep all PRs as drafts; never mark ready and never merge. Restructure existing plan PRs in place rather than stacking
  corrections on top.
- Follow `AGENTS.md` for Conventional Commits, Changelog fragments, Tests and validation (`.agents/test-evidence.md`,
  `.agents/validation.md`, `.agents/test-authoring.md`), and `website/AGENTS.md` (never edit `website/src/content/docs/`
  or `scripts/docs-shots/`).
- Never edit `plans/`.

## Review gate

Before finishing any PR, run a single fresh-context reviewer on **opus** with **high** reasoning effort (natively when
available, otherwise via `scode-harness-shellout`; do not hardcode launch commands). Pass the checkout root, commit
range or bookmark, findings output file in your scratch directory, and this full charter (plus
`.agents/test-authoring.md` verbatim whenever tests or fixtures changed):

> Review the PR's changes for general correctness (bugs, unhandled cases, broken invariants, wrong behavior against the
> goal's acceptance criteria), design (whether the shape of the change fits the codebase and the goal, and whether a
> simpler shape would), and idiomatic code for the languages involved; report findings to the named file, most severe
> first, with the file, the quoted code, what is wrong, and the smallest fix; edit nothing and touch no VCS state.

Resolve all findings before running the step-8 spec-compliance review on qualifying PRs (`plans/.agents/executing.md`,
step 8).

## Resource watchdog

Right after the resume protocol and before any delegation or slow build/test, start the `scode-build-goal` skill's
bundled `scripts/watchdog` script (resolved with `realpath` at run time) using status file
`farhelm-plan-bulk-delete-fixed-warnings-watchdog.json` in the parent directory of the executing checkout (derived per
`scode-build-goal`, "Placing the files" — never inside the plan record directory).

- **Watched paths:** `--path` for the executing checkout root, `$HOME`, `/tmp`, the directory holding the status file,
  your scratch directory, and any worktree/build directory created on another filesystem; 60-second interval, default
  thresholds.
- **Claude Code / Codex / Fallback / Verification / Acting on it / Lifecycle:** Follow `scode-build-goal`'s Resource
  watchdog section verbatim.

## Decision logging

Log consequential implementation choices in `plan/bulk-delete-fixed-warnings`'s `log.md` with a scannable `DECISION`
label and the alternatives considered.

## Unattended fallback

Executors run unattended (`plans/AGENTS.md`, "Unattended means no questions"): never ask the maintainer anything in
conversation, not even an optional question, menu, or offer. Decide routine implementation forks within the agreed scope
and log them as `DECISION`. If a decision only the maintainer can make arises — a material scope expansion, a weakened
guarantee, an unlisted rule change that needs the maintainer under `.agents/spec-compliance-review.md`, or an
irresolvable conflict — push consistent work and block via `queue block` (`plans/.agents/executing.md`, step 10). Record
things the maintainer should know and possible follow-ups as statements in the delivery report.

## Done criterion

The goal is achieved when every PR in the linear stack exists as a draft PR on GitHub, has passed its Opus (high) review
gate, validation, and spec-compliance / user-facing text checks, and satisfies the latest `## Decisions` entry, if any.
Delivering the report is the executor's closing step (`plans/.agents/executing.md`, step 11), not part of the goal.

## Spec compliance

Execution-time spec-compliance review runs per `plans/.agents/executing.md`, "Executing one plan", steps 8 and 11, with
follow-ups governed by `.agents/spec-compliance-review.md`, "Repeating a review". Any rule change not listed below that
qualifies under `.agents/spec-compliance-review.md`, "Rules that need the maintainer" is a block (step 10). Verified
local text and spec corrections do not restart ordinary code review, scope reassessment, or unaffected runtime checks.

### Must honor

- `R-48XTJ` (`INTERNALS.md`) and `R-0GR9Q`, `R-H9ZJQ`, `R-C2J4H` (`crates/farhelm-helm/src/environment/CONTRACT.md`):
  Place all exhaustive per-provider fixed-band wording in `crates/gui/farhelm-gui/src/environment_ui.rs`; never compare
  individual providers, use `matches!`, add wildcard arms, or hardcode provider nouns in `session_list/bulk.rs`, and
  never mention snapshots for container-only selections.
- `R-MSEN9`, `R-9BG71`, `R-T55JR`, `R-KZ5JW`, `R-CR7XB`, `R-BTHWQ`, `R-X4PSX`, `R-G7ACS`, `R-WDCMN`, `R-849X5`
  (`CONTRACT/destructive-consent.md`), `R-94YRK` (`CONTRACT/sessions-lifecycle.md`), `R-PAD9D`
  (`CONTRACT/sessions-delete.md`): Preserve all consent preconditions, skip-confirmation exceptions, live rewording,
  program-neutral wording ("sessions", not "agents"), accurate bulk Stop running vs. open-tab counting, and post-confirm
  focus to the marked count.
- `R-12H9H` (`crates/gui/farhelm-gui/src/session_list/CONTRACT.md`), `R-3N5WK`, `R-A2A3P`
  (`CONTRACT/session-status-row.md`), `R-CF6Z6` (`crates/farhelm-supervisor/src/service/status/CONTRACT.md`), and
  `R-8F034`, `R-399SH` (`crates/farhelm-proto/CONTRACT.md`): Derive running/may-run and open-tabs from `Target.guard`
  and raw session status (counting authoritative and provisional `Unknown` and non-ended direct-agent `Error`), never
  from `effectively_waiting` (`Target.status`).
- `R-CYFE7`, `R-45WFZ`, `R-4S1GB`, `R-JJ9F1`, `R-RAYAX`, `R-N8YZF`, `R-BW9DK`, `R-MND9D`, `R-0Q647`, `R-16YDR`
  (`crates/gui/farhelm-gui/src/prompt/CONTRACT.md`): Freeze `top_band` with the value, hold non-Cancel answers until the
  reworded frame is shown, keep focus steady on reword, and keep the scrolling list keyboard-reachable.
- `R-R6TZG`, `R-AMCX3`, `R-DK175`, `R-W4PPP`, `R-A06TZ` (`CONTRACT/keyboard-focus.md`): Expose every line of the fixed
  warning band to assistive technology before the scrolling list without spurious `Live::Polite` announcements.
- `R-GN61V`, `R-ZXHK1`, `R-KNSJK`, `R-4QMTF`, `R-BHA03`, `R-N9C6S` (`crates/gui/farhelm-gui/src/components/CONTRACT.md`)
  and `R-BN9KY` (`CONTRACT/global.md`): Reuse `DialogFrame::top_band` so short windows still fall back to whole-frame
  scrolling, use theme tokens only, and keep untrusted host text out of unescaped fixed-band prose.
- `R-CGF1W`, `R-HE8FA`, `R-YKQTS`, `R-F6ZZ7`, `R-V1F7P`, `R-0KDNY` (`CONTRACT/environments-sandbox-sessions.md`) and
  `R-ADKGZ`, `R-313KE`, `R-HKQQ0`, `R-TCVAF` (`CONTRACT/environments-containers.md`): Keep per-session vs.
  whole-resource Delete lanes, coalescing, and non-escalation intact.
- `R-KJ5VF`, `R-569FE` (`CONTRACT/global.md`) and `R-SMCM7`, `R-F64VS`, `R-4DGJ9`, `R-STXSN` (`INTERNALS.md`): Keep the
  marked bar and combined right-click marked menu identical through `bulk.rs::question`, record maintainer confirmations
  in `spec-lore/HISTORY.md`, and reconcile all cross-references and comments (including `session_list/bulk.rs`'s
  `question()` doc comment).

### Must change

1. **`R-MVW5B` (`CONTRACT/destructive-consent.md`) — maintainer-confirmed (2026-12-26 planning page):**
   - _Current:_ "The bulk question lists one row per target with status, name, full host and what the action will do,
     including Delete's conditional managed-checkout consequence. Environment lifecycle questions group by host,
     distinguishing what stops, what freezes and what is skipped."
   - _Proposed:_ Add that in bulk Delete and bulk Stop, a non-scrolling warning summary band stays pinned above the
     scrolling list whenever any listed target carries permanent non-Trash environment loss (bulk Delete), a session
     that is or may still be running, or open terminal tabs that will close, and updates or clears in place on reword
     (`R-G7ACS`), while keeping sidebar row order and per-row details intact.
2. **`R-FMMJV` (`CONTRACT/destructive-consent.md`) — maintainer-confirmed (2026-12-26 planning page):**
   - _Current:_ "Environment rows in bulk Delete say which Delete they get and its consequences; a whole-resource Delete
     runs once per resource (details)."
   - _Proposed:_ Add that whenever any marked sandbox or container session (connected or whole-resource) is in a bulk
     Delete, the fixed warning band above the scrolling list also summarizes that checkouts skip Trash and deleting the
     last session (or whole resource) removes the sandbox or container and all its files, using accurate per-provider
     wording (never mentioning snapshots for container-only selections).
3. **`R-YNKQ8` and `R-4PAGG` (`CONTRACT/keyboard-focus.md`) — maintainer-confirmed (2026-12-26 planning page):**
   - _Current (`R-YNKQ8`):_ "The confirmations for session Stop, Delete, Replace and Restart, tab close, ordinary host
     removal and permanent trash deletion start on the confirming button, or on Cancel when it is disabled; host setup,
     uninstalling Farhelm from a host and creating a sandbox in Add host start on Cancel (R-DJG9G), as does deleting a
     disposable sandbox or container host or a saved credential, replacing the configuration through an import, **Forget
     this host**, or forgetting what no saved Tensorlake key can confirm (R-4PAGG)."
   - _Current (`R-4PAGG`):_ "Prompts that warn of an unexpected risk, and confirmations that irreversibly delete a
     disposable sandbox or container host or a saved credential, replace the active configuration through an import,
     forget a container host with everything Farhelm tracks on it (**Forget this host**, R-S6JK2), or forget what no
     saved Tensorlake key can confirm (R-ZSN74, R-G6YCY), start on Cancel."
   - _Proposed:_ Extend both rules so that a bulk Delete containing any disposable sandbox or container session
     (connected or whole-resource) also starts on Cancel, while explicitly keeping single-session connected-environment
     Delete (bulk-only exception to `R-KJ5VF` because a connected environment session can be buried in a batch),
     ordinary running/open-tab bulk Delete, permanent trash deletion, and bulk Stop on the confirming button. Record the
     confirmation in `spec-lore/HISTORY.md` (`R-SMCM7`).
4. **`R-4V48E`, `R-DQ0GN`, and `R-DAVT7` (`crates/gui/farhelm-gui/src/prompt/CONTRACT.md`) — direct (`fix in this work`,
   PR 1):**
   - _Current:_ `R-4V48E` and `R-DQ0GN` list four centered-only options (`body`, `header tile`, `footer note`, `width`),
     omitting existing `scroll_stop` and new `top_band`; `R-DAVT7` detail omits `the top band`.
   - _Proposed:_ Update `R-4V48E` and `R-DQ0GN` to list the six centered-only options (`body`, `top band`,
     `header tile`, `footer note`, `width`, `scroll stop`), and add `the top band` to `R-DAVT7`'s list of fields
     replaced on reword.
5. **`spec-lore/HISTORY.md` — direct (`R-SMCM7`, PR 2):**
   - _Current:_ No entry for the 2026-12-26 confirmation.
   - _Proposed:_ Add a dated maintainer-confirmation entry recording the settled 2026-12-26 decisions citing `R-MVW5B`,
     `R-FMMJV`, `R-YNKQ8`, and `R-4PAGG`.

### Concern answers

- **`R-3BX7G`, `R-6D400`, `R-RDJKN`, `R-ZM4W8`, `R-QMPWJ`, `R-C5698`:** All No — GUI confirmation dialog layout and
  initial focus only; no wire, host, schema, persisted format, or installer changes.
- **Path-independent checklist:** Wire/schema/fixtures: No (update GUI golden screenshots if any existing golden covers
  bulk confirmations). Restart survival: No. Installer/Mac bundle/release site: No. CLI surface / terminal: No. Outbound
  connection / credentials / trust / destructive action: Yes — destructive-action confirmation disclosure and initial
  focus in bulk Delete and bulk Stop (opened `CONTRACT/destructive-consent.md`, `CONTRACT/keyboard-focus.md`,
  `CONTRACT/global.md`, `crates/gui/farhelm-gui/src/prompt/CONTRACT.md`,
  `crates/gui/farhelm-gui/src/session_list/CONTRACT.md`, `crates/gui/farhelm-gui/src/settings/CONTRACT.md`).
  Per-harness/per-provider branches: Yes — exhaustive per-provider fixed-band wording belongs in
  `crates/gui/farhelm-gui/src/environment_ui.rs` (`R-48XTJ`).

## Release note

No release note needed.
