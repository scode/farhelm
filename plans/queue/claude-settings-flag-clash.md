# Goal: Reconcile Claude `--settings` clashes in custom commands and older stored sessions

## Goal and acceptance criteria

Farhelm attaches Claude Code's conversation-tracking hooks at launch by passing `--settings <hook-json>`. Structured
Claude launches already refuse `--settings` in Custom permission flags (`R-QTED7`), while user-written Command launches
declared as Claude and pre-reservation stored Claude sessions carrying `--settings` still expand `{farhelm_args}` at
spawn.

During planning on 2026-12-26, a live two-order check against installed Claude Code `2.1.358` verified the vendor's
actual behavior (no further live Claude turns are required during execution):

- **Order A (user `--settings` first, Farhelm `--settings` second):** exit 0, no duplicate-flag warning or error;
  Farhelm's `SessionStart` and `Stop` hooks both fired, while the user's `permissions.deny` rule on `Read(secret.txt)`
  was **silently discarded** (`secret.txt` was read, `permission_denials: []`).
- **Order B (Farhelm `--settings` first, user `--settings` second):** exit 0, no duplicate-flag warning or error; the
  user's `permissions.deny` rule blocked `Read(secret.txt)` (`permission_denials` recorded the denial while `public.txt`
  succeeded), while Farhelm's `SessionStart` and `Stop` hooks were **silently discarded** (neither fired).

Claude Code `2.1.358` honors **only the last `--settings` flag** and silently drops every earlier `--settings` flag
without printing any warning or exiting non-zero.

Deliver a linear stack of draft PRs that satisfies every criterion below:

1. **Preserve user `--settings` by skipping Farhelm's `--settings` injection at spawn (with a dedicated notification):**
   - For non-legacy Claude launches that expand `{farhelm_args}` — both declared-Claude `SessionLaunch::Command`
     launches (start and resume commands) and pre-reservation stored `SessionLaunch::Agent` launches carrying
     `--settings` — check the literal shell-word list for a Claude `--settings` / `--settings=…` option word before a
     bare `--`. For `SessionLaunch::Agent`, inspect only the post-wrapper agent argv
     (`argv.get(snapshot.wrapper_prefix_words..).unwrap_or(&[])`, matching `record_launch_provenance`), never the stored
     `wrapper_prefix` words (`R-85Y2P`, `R-QTED7`), so a wrapper's own `--settings` or bare `--` cannot cause a false
     skip or hide Claude's `--settings`.
   - When `--settings` is already present, skip Farhelm's own `--settings` hook injection so Claude never discards the
     user's `--settings` (including deny rules), keep the user's command and stored-session compatibility intact
     (`R-QTED7`, `R-JW1F1`, `R-89YGK`, `R-6W088`), and record a dedicated `NotificationKind::HookNotAdded` notification
     via a new `HookSkip` variant (not `HookSkip::ReporterUnavailable`) that explains clearly why conversation tracking
     was skipped and what the user loses (`R-S25PS`), respecting `R-QCJ51` (suppressed if the launch already holds a
     captured conversation) and `R-Q5QBJ` (suppressed when `FARHELM_AGENT_HOOKS` disables Claude hooks).
   - Keep the existing `R-QTED7` Custom permission flags refusal in `crates/farhelm-helm/src/launches.rs` unchanged.
2. **Surface clear guidance in Claude's silent-hook notice and in the GUI Command tab and Templates editor:**
   - Update Claude's custom-command silent-hook notification wording (`hook_silent_text` in
     `crates/farhelm-supervisor/src/service/notifications.rs`) via an exhaustive per-kind helper in
     `crates/farhelm-supervisor/src/agent_kind/mod.rs` (`R-48XTJ`) so Claude also advises checking that the command does
     not pass its own `--settings` (other launch-argument harnesses keep their current wording).
   - Show a concise Claude-specific hint beside the `{farhelm_args}` help in the launcher Command tab
     (`crates/gui/farhelm-gui/src/launcher/view.rs`) and in the Templates editor Command fields
     (`crates/gui/farhelm-gui/src/templates/editor/rows.rs`) when the declared agent is Claude, driven through an
     exhaustive per-harness helper in `crates/gui/farhelm-gui/src/harness.rs` (`R-48XTJ`, `R-R6TZG`, `R-QXVGM`,
     `R-SAMRN`).
3. **Reconcile specs, history, manifests, comments, changelog fragment, docs pointer note, and bookkeeping:**
   - Update every rule on `## Spec compliance` `### Must change` (in the PR whose code changes the rule), record the
     maintainer confirmation (`R-SMCM7`) in `spec-lore/HISTORY.md` and the dated `2.1.358` live-probe observation in
     `spec-lore/crates/farhelm-supervisor/src/agent_kind/HISTORY.md` (`## Vendor observations`).
   - Update the stale/unverified comments in `crates/farhelm-supervisor/src/agent_kind/claude.rs` (`hook_refusal`),
     `crates/farhelm-supervisor/src/agent_kind/mod.rs` (`ClaudeIntegration::hook_argv` and `hook_tail_args`, replacing
     stale `with_hook_argv` / `plan D3` citations with `R-KRQ5X` / `R-YD5T9` / `legacy_hook_injection` and updating the
     module doc per-harness map), `crates/farhelm-supervisor/src/service/core.rs` (`with_farhelm_args_using` and
     `RunCells::hooked`), and `crates/farhelm-helm/src/launches.rs` (custom-flag refusal comment and test docstring).
   - Fix the under-declared manifests: add `"harness-claude"` to `implements` in
     `crates/farhelm-supervisor/src/service/status/CONTRACT.md`, add `"R-ESR6G"` to `implements_rules` in
     `crates/gui/farhelm-gui/src/harness/CONTRACT.md`, and add `"harness-claude"` to `custom-commands.md`'s `parts` in
     `website/CONTRACT.md` (plus pin any new `harness-claude` / `session-creation` rule IDs added for the hint in
     `crates/gui/farhelm-gui/src/launcher/CONTRACT.md` or `crates/gui/farhelm-gui/src/templates/CONTRACT.md` as needed).
   - Amend the unreleased PR #6142 changelog fragment `releasing/changelog.d/claude-custom-settings-flag.md` (do not add
     a second fragment, per `AGENTS.md`, "Changelog fragments") and update the existing docs pointer note
     `website/docs-notes.d/claude-settings-flag-refused.md` (do not edit `website/src/content/docs/`).
   - In the final code PR, remove the source TODO entry from `TODO.md` and remove
     `review_feedback_queue/claude-command-settings-flag-clash.md` (updating `review_feedback_queue/INDEX.md`).

## Decisions already made

- **Live probe completed during planning (2026-12-26):** Maintainer chose to run the two-turn live Claude Code check
  during planning. Confirmed on Claude Code `2.1.358` that last `--settings` wins silently with exit 0 and no
  duplicate-flag warning/error in either order. Do not spend additional live Claude turns during execution.
- **Reconciliation policy (Option B1 — skip Farhelm's `--settings` at spawn and notify):** Maintainer chose spawn-time
  skip + dedicated `HookNotAdded` notification for both declared-Claude `SessionLaunch::Command` launches and
  pre-reservation stored `SessionLaunch::Agent` launches visibly passing `--settings` / `--settings=…`, plus Command-tab
  / Templates-editor hints and Claude silent-hook advice. Existing stored sessions keep running on plain Restart, plain
  Replace, `farhelm agent clone`, and `farhelm spawn --inherit-agent` (`R-QTED7`, `R-JW1F1`, `R-89YGK`, `R-6W088` stay
  intact).
- **Rule changes approved:** Maintainer approved the `R-ESR6G`, `R-Q6EV7`, and `R-3XDE5` updates matching Option B1 on
  the planning questions page.
- **Execution mode:** Explicit no-workhorse mode.
- **Review gate:** Option 1 — single fresh-context reviewer on `opus` with `high` reasoning effort.
- **Release note:** `No release note needed.` (settled by the maintainer; recorded in `## Release note`).

## Implementation outline and requirement sources

### Requirement sources

1. **User request & maintainer decisions:**
   - Source TODO (`TODO.md`): _"Test live Claude behavior with two `--settings` flags and reconcile custom commands and
     older sessions. Run a live check against a current Claude binary with two `--settings` flags in both orders
     (including a deny rule) and record the tested version. Update the older internal rule (`R-KRQ5X`) and
     `hook_refusal` comment with the verified result, and decide whether user-written Claude commands
     (`review_feedback_queue/claude-command-settings-flag-clash.md`) and existing stored sessions carrying `--settings`
     need a warning or fix. Keep the Custom permission flags refusal either way. From plan
     `paste-flags-and-proxy-secrets`."_
   - Related review queue item: `review_feedback_queue/claude-command-settings-flag-clash.md`.
   - Maintainer planning-page answers (2026-12-26): Option B1 (spawn-time skip + dedicated notification + UI hints +
     silent-hook advice) and matching rule approvals.
2. **Binding repository constraints:**
   - `AGENTS.md` ("Code rules", "Changelog fragments", "Tests and validation", "TODO.md and FLAKES.md"),
     `website/AGENTS.md` ("Regular changes do not edit docs pages"), `review_feedback_queue/AGENTS.md`,
     `plans/AGENTS.md`, `plans/.agents/executing.md`, `.agents/spec-compliance-review.md`,
     `.agents/user-facing-text-review.md`, `.agents/test-authoring.md`.
   - Exhaustive dispatch (`R-48XTJ`): supervisor wording/decisions live in
     `crates/farhelm-supervisor/src/agent_kind/mod.rs` (and `claude.rs`), never `kind == AgentKind::Claude` in
     `notifications.rs` or `core.rs`; GUI Command-tab / Templates-editor wording lives in
     `crates/gui/farhelm-gui/src/harness.rs`, never branching on `AgentKind` in `launcher/view.rs` or
     `templates/editor/rows.rs`.
3. **Planner-proposed implementation choices:**
   - Reuse `core.rs`'s already-split literal `argv` words (slicing
     `argv.get(snapshot.wrapper_prefix_words..).unwrap_or(&[])` for `SessionLaunch::Agent` per `R-85Y2P`) and the
     existing Claude `--settings` matcher (`claude::hook_refusal`, tightened so only option words before a bare `--`
     match — matching `R-QTED7`'s token check — while keeping legacy `hook_refusal` consistent).
   - Add one dedicated `HookSkip` variant (for example `HookSkip::ConflictingFlag(&'static str)` or
     `HookSkip::UserSettingsFlag`) in `crates/farhelm-supervisor/src/service/notifications.rs` rather than reusing
     `HookSkip::ReporterUnavailable` or `HookSkip::Legacy`, because `R-S25PS` requires accurate user-facing guidance and
     stored `SessionLaunch::Agent` / `SessionLaunch::Command` launches are not pre-launch-kind legacy sessions.
   - Slice into two clean draft PRs:
     - **PR 1 (`plan/claude-settings-flag-clash/01-supervisor-skip-and-specs`):** Supervisor spawn-time skip for
       non-legacy Claude launches carrying `--settings` (`crates/farhelm-supervisor/src/agent_kind/claude.rs`,
       `crates/farhelm-supervisor/src/agent_kind/mod.rs`, `crates/farhelm-supervisor/src/service/core.rs`,
       `crates/farhelm-supervisor/src/service/notifications.rs`, slicing past `snapshot.wrapper_prefix_words` on
       `SessionLaunch::Agent` per `R-85Y2P`), Claude silent-hook `--settings` advice (exhaustive helper in
       `agent_kind/mod.rs`), `crates/farhelm-helm/src/launches.rs` comment updates, supervisor unit tests (including
       wrapped `SessionLaunch::Agent` with `--settings` in the wrapper and wrapped pre-reservation `--settings` after
       `env --`), and all supervisor/product spec + history + manifest updates (`R-KRQ5X`, `R-ESR6G`, `R-Q6EV7`,
       `R-3XDE5`, `R-75ND8`, `R-TPNTJ`, `R-4WRGJ`, `R-V7NRR`, `R-7PZ55`, `R-QCJ51`, `R-T37C2`,
       `service/status/CONTRACT.md`, `spec-lore/HISTORY.md`,
       `spec-lore/crates/farhelm-supervisor/src/agent_kind/HISTORY.md`).
     - **PR 2 (`plan/claude-settings-flag-clash/02-gui-hints-and-cleanup`):** Exhaustive per-harness Command-tab /
       Templates-editor `--settings` hint helper in `crates/gui/farhelm-gui/src/harness.rs`, wired into
       `crates/gui/farhelm-gui/src/launcher/view.rs` (`help_line`, `R-R6TZG`/`R-QXVGM`/`R-SAMRN`) and
       `crates/gui/farhelm-gui/src/templates/editor/rows.rs` (keeping distinct per-field `ElementId::Name` IDs across
       `Field::Command` and `Field::Resume` when both are drawn together, `R-SAMRN`), GUI tests, manifest updates
       (`crates/gui/farhelm-gui/src/harness/CONTRACT.md` pinning `"R-ESR6G"` in `implements_rules` and
       `website/CONTRACT.md` adding `"harness-claude"` to `custom-commands.md`), updated
       `releasing/changelog.d/claude-custom-settings-flag.md` and
       `website/docs-notes.d/claude-settings-flag-refused.md`, and removal of the `TODO.md` entry and
       `review_feedback_queue/claude-command-settings-flag-clash.md` (+ `review_feedback_queue/INDEX.md`).

### Mechanisms reused vs. avoided

- Reuses `farhelm_proto::command_shell` literal word splitting (`R-4Z1DT`), `claude::hook_refusal`, `HookSkip` /
  `NotificationKind::HookNotAdded` (`R-MN1BR`, `R-QCJ51`, `R-Q5QBJ`), `launcher/view.rs::help_line`, and `harness.rs`
  exhaustive dispatch.
- Does not add a full Bash parser, does not alter wire types or `farhelm-proto` launch schemas, does not refuse stored
  sessions (`R-QTED7`), and does not edit `website/src/content/docs/`.

### Planned paths for routing

- `crates/farhelm-supervisor/src/agent_kind/claude.rs`
- `crates/farhelm-supervisor/src/agent_kind/mod.rs`
- `crates/farhelm-supervisor/src/service/core.rs`
- `crates/farhelm-supervisor/src/service/notifications.rs`
- `crates/farhelm-helm/src/launches.rs`
- `crates/gui/farhelm-gui/src/harness.rs`
- `crates/gui/farhelm-gui/src/launcher/view.rs`
- `crates/gui/farhelm-gui/src/templates/editor/rows.rs`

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
`cargo xtask records path plan/claude-settings-flag-clash` (`plans/.agents/outside-files.md`, "Files outside the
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
- Exempt sub-agents required by `plans/AGENTS.md`, "Sub-agents this file requires" (not covered by any delegation ban):
  the resume check, cold reads of Blocked questions and reports, the spec-compliance review
  (`.agents/spec-compliance-review.md`), the per-PR review gate below, scope reassessment, and the single final holistic
  user-facing text review (`.agents/user-facing-text-review.md`, hard-coded to `gemini-4-neon` at `high` effort via
  Antigravity).
- Launch any sub-agent whose required model is not natively available through `scode-harness-shellout`.

## PR discipline and conventions

- Use `jjstack` to build a linear stack of draft PRs on top of the step-6 base (`main@origin`, or the plan's own open
  PRs on resume — never another plan's PRs, and never rebase onto `main@origin` mid-stack or before delivery, per
  `plans/.agents/executing.md`, steps 6, 8, and 11).
- Bookmarks: `plan/claude-settings-flag-clash/01-supervisor-skip-and-specs` and
  `plan/claude-settings-flag-clash/02-gui-hints-and-cleanup`.
- Keep all PRs as drafts; never mark ready and never merge. Restructure existing plan PRs in place rather than stacking
  corrections on top.
- Follow `AGENTS.md` for Conventional Commits, Changelog fragments (edit the existing unreleased
  `releasing/changelog.d/claude-custom-settings-flag.md` rather than creating a second fragment), Tests and validation
  (`.agents/test-evidence.md`, `.agents/validation.md`, `.agents/test-authoring.md`), and `website/AGENTS.md` (never
  edit `website/src/content/docs/` or `scripts/docs-shots/`).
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
`farhelm-plan-claude-settings-flag-clash-watchdog.json` in the parent directory of the executing checkout (derived per
`scode-build-goal`, "Placing the files" — never inside the plan record directory).

- **Watched paths:** `--path` for the executing checkout root, `$HOME`, `/tmp`, the directory holding the status file,
  your scratch directory, and any worktree/build directory created on another filesystem; 60-second interval, default
  thresholds.
- **Claude Code / Codex / Fallback / Verification / Acting on it / Lifecycle:** Follow `scode-build-goal`'s Resource
  watchdog section verbatim (verify throwaway `--interval 5` `--synthetic-alert`, pid-kill exit, and `--stall-after 2`
  `STALE` once per session; reconcile any fresh existing watchdog on resume; run `watchdog check` before launches and at
  natural boundaries; stop owned monitors when closing).

## Decision logging

Log consequential implementation choices in `plan/claude-settings-flag-clash`'s `log.md` with a scannable `DECISION`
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

- `R-QTED7`, `R-JW1F1`, `R-85Y2P` (`CONTRACT/launch-agent-options.md`), `R-6W088` (`SHARED/running-sessions.md`),
  `R-P3M2C` (`CONTRACT/agent-cli-launch.md`), `R-89YGK` (`CONTRACT/agent-cli-core.md`): Keep Claude's `--settings` /
  `--settings=VALUE` refusal before a bare `--` in Custom permission flags unchanged, keep pre-reservation stored
  sessions launchable on plain Restart, plain Replace, `farhelm agent clone`, and `farhelm spawn --inherit-agent`, and
  never inspect `SessionLaunch::Agent`'s `wrapper_prefix` words during the spawn-time `--settings` scan.
- `R-Z3TQ4`, `R-4Z1DT`, `R-9811D`, `R-4Y697`, `R-2XND9`, `R-C1SZ9` (`CONTRACT/session-creation.md`): Keep YOLO, agent
  type, and resume derived solely from user declarations, preserve Bash semantics, and keep literal word splitting.
- `R-48XTJ` (`INTERNALS.md`): Place every per-harness wording and spawn-skip decision in exhaustive dispatch
  (`crates/farhelm-supervisor/src/agent_kind/mod.rs` and `crates/gui/farhelm-gui/src/harness.rs`), never
  `kind == AgentKind::Claude` or `_` arms in shared code; update the map in `agent_kind/mod.rs`.
- `R-EM332`, `R-T520N`, `R-VPWKV`, `R-Z9T8Q` (`CONTRACT/agent-integration.md`): Keep launch-attached hooks invisible
  inside the session, leave `~/.claude` untouched, and keep hook failures silent in-session.
- `R-S25PS`, `R-MN1BR`, `R-C7QWK`, `R-W6C2T`, `R-7WX44` (`CONTRACT/notifications-notices.md`) and `R-Q5QBJ`
  (`crates/farhelm-supervisor/src/service/status/INTERNALS.md`): Dedicated `HookSkip` variant explains what happened and
  what the user loses without pointing at a log, suppresses when `FARHELM_AGENT_HOOKS` disables Claude hooks, and
  resolves/suppresses consistently with `R-QCJ51`.
- `R-3RSJY`, `R-4425D`, `R-R4BC1` (`CONTRACT/harness-claude.md`): Preserve Claude's `SessionStart`/`Stop` hooks and
  positional attribution.
- `R-H7DBX`, `R-XAK2B`, `R-XMAS1`, `R-TXQH8` (`CONTRACT/durability-and-upgrades.md`) and `R-K84W7`
  (`crates/farhelm-supervisor/src/agent_kind/INTERNALS.md`): Legacy pre-launch-kind sessions keep their existing
  appended injection and refusal behavior.
- `R-EC7RJ`, `R-63DTB`, `R-2NW45`, `R-XTVNJ`, `R-Q543M`, `R-CDEEH`, `R-1JE66`
  (`crates/farhelm-proto/src/launch/CONTRACT.md`), `R-6CA7Y` (`CONTRACT/launch-agent-options.md`), `R-1EEKC`
  (`CONTRACT/templates.md`): Keep launch wire shape, Custom flag splitting, Antigravity `--settings`, and template-save
  validation unchanged.
- `R-R6TZG` (`CONTRACT/keyboard-focus.md`), `R-QXVGM`, `R-89C82` (`CONTRACT/launcher-composer.md`), `R-SAMRN`
  (`crates/gui/farhelm-gui/INTERNALS.md`): Command-tab and Templates-editor hints use quiet accessible labels with
  unique `ElementId::Name` text.
- `R-SMCM7`, `R-F64VS`, `R-4DGJ9`, `R-STXSN` (`INTERNALS.md`) and `R-569FE`, `R-EF0DR`, `R-0GZCQ`, `R-0T985`
  (`CONTRACT/global.md`): Record maintainer confirmations in `spec-lore/HISTORY.md` and reconcile all cross-references.

### Must change

1. **`R-ESR6G` (`CONTRACT/session-creation.md`) — maintainer-confirmed (2026-12-26 planning page):**
   - _Current:_ Summary: "The user owns the flags in a custom command, including Muse hook settings that can clash with
     Farhelm's hooks (accepted)." / Detail: "Farhelm does not guard against such clashes. Accepted: Farhelm trusts the
     user's own local configuration."
   - _Proposed (Summary + Detail):_
     - _Summary:_ "The user owns the flags in a custom command, including Muse hook settings that can clash with
       Farhelm's hooks (accepted); exception: when a non-legacy Claude command or pre-reservation stored Claude launch
       visibly passes `--settings` / `--settings=…` before a bare `--`, Farhelm skips injecting its own `--settings`
       hook at spawn and posts a session notification (indirect flags remain accepted)."
     - _Detail:_ State that Farhelm does not guard against other custom-command flag clashes (accepted: Farhelm trusts
       the user's own local configuration), with the narrow Claude `--settings` exception: because Claude Code honors
       only the last `--settings` flag silently, when a declared-Claude command or pre-reservation stored Claude launch
       visibly passes `--settings` or `--settings=…` before a bare `--` in literal shell words (after
       `wrapper_prefix_words` for `SessionLaunch::Agent`, `R-85Y2P`), Farhelm skips injecting its own `--settings` hook
       at spawn and records a session notification (`R-MN1BR`, `R-S25PS`) so user `--settings` rules (such as deny
       rules) are preserved; indirect flags (variables, wrapper scripts, or flags after a bare `--`) remain outside
       Farhelm's inspection (accepted).
2. **`R-Q6EV7`, `R-3XDE5`, and `R-75ND8` (`CONTRACT/sessions-restart.md`) — `R-Q6EV7` and `R-3XDE5` maintainer-confirmed
   (2026-12-26 planning page); `R-75ND8` reconciled per `R-4DGJ9`:**
   - _Current:_ Named accepted tracking gaps in `R-Q6EV7` (Summary + Detail), `R-3XDE5` (Detail), and `R-75ND8`
     (Summary + Detail) do not list Claude `--settings` launches.
   - _Proposed (Summary + Detail):_ Add `R-ESR6G`'s Claude `--settings` launches (declared-Claude commands and
     pre-reservation stored Claude launches carrying `--settings` — whether visibly skipped at spawn under `R-ESR6G` or
     overridden by a hidden/indirect `--settings`) to `R-Q6EV7` (Summary + Detail), `R-3XDE5` (Detail), and `R-75ND8`
     (Summary + Detail), and record all four (`R-ESR6G`, `R-Q6EV7`, `R-3XDE5`, `R-75ND8`) in `spec-lore/HISTORY.md`
     (`R-SMCM7`).
3. **`R-KRQ5X` (`crates/farhelm-supervisor/src/agent_kind/INTERNALS.md`) and
   `spec-lore/crates/farhelm-supervisor/src/agent_kind/HISTORY.md` — direct (`fix in this work`):**
   - _Current:_ Detail bullet 1 says
     `- an argv that already carries --settings (Claude honors only the last one, so injecting ours would silently drop the user's);`
     without scoping the bullet explicitly to Claude.
   - _Proposed:_ Scope bullet 1 explicitly to Claude
     (`- for Claude, an argv that already carries --settings (verified that Claude honors only the last --settings flag, so injecting ours would silently drop the user's);`)
     and add a dated `## Vendor observations` entry in `spec-lore/crates/farhelm-supervisor/src/agent_kind/HISTORY.md`
     recording the 2026-12-26 Claude Code `2.1.358` two-order live probe (deny rule + `SessionStart`/`Stop` hooks, exit
     0, no duplicate-flag warning).
4. **`R-V7NRR` (`crates/farhelm-supervisor/src/agent_kind/CONTRACT.md`), `R-7PZ55`
   (`crates/farhelm-supervisor/src/agent_kind/INTERNALS.md`), and `R-T37C2`
   (`crates/farhelm-supervisor/src/service/core/INTERNALS.md`) — direct (follows settled Option B1):**
   - _Current:_ `{farhelm_args}` expands without inspecting the command (`R-V7NRR`); only OMP attribution and Codex's
     home probe read non-legacy commands (`R-7PZ55`); nothing reads the rest of the command (`R-T37C2`).
   - _Proposed (Summary + Detail of all three):_ Add the narrow exception covering all non-legacy Claude launches
     expanding `{farhelm_args}` (both declared-Claude `SessionLaunch::Command` launches and pre-reservation stored
     Claude `SessionLaunch::Agent` launches, inspecting only after `wrapper_prefix_words` on `SessionLaunch::Agent` per
     `R-85Y2P`) checking literal words before a bare `--` for `--settings` / `--settings=…` and skipping Farhelm's
     `--settings` hook when present (`R-ESR6G`), deciding nothing about YOLO, agent type, or resume.
5. **`R-TPNTJ` (`CONTRACT/notifications-notices.md`) and `R-4WRGJ`
   (`crates/farhelm-supervisor/src/service/status/INTERNALS.md`) — direct (follows settled Option B1):**
   - _Current:_ Custom-command silent-hook advice mentions only checking `{farhelm_args}`.
   - _Proposed:_ Add that for Claude, the custom-command silent-hook advice also asks the user to check that the command
     does not pass its own `--settings`.
6. **`R-QCJ51` (`crates/farhelm-supervisor/src/service/status/CONTRACT.md`) — direct (follows settled Option B1):**
   - _Current:_ Detail mentions only "a missing reporter extension or a legacy command that prevented injection".
   - _Proposed:_ Widen "a legacy command" to "a command or stored launch" (covering non-legacy Claude commands and
     stored launches whose `--settings` prevented hook injection).
7. **Manifest updates — direct (`fix in this work`):**
   - `crates/farhelm-supervisor/src/service/status/CONTRACT.md`: add `"harness-claude"` to `implements`.
   - `crates/gui/farhelm-gui/src/harness/CONTRACT.md`: add `"R-ESR6G"` to `implements_rules`.
   - `website/CONTRACT.md`: add `"harness-claude"` to `[[docs]]` `parts` for
     `website/src/content/docs/docs/agents/custom-commands.md`.
   - `crates/gui/farhelm-gui/src/launcher/CONTRACT.md` and `crates/gui/farhelm-gui/src/templates/CONTRACT.md`: pin any
     new `harness-claude` rule ID if added for the hint so `spec-for check --warnings` adds no new undeclared-part
     warnings.

### Concern answers

- **`R-3BX7G` (wire protocol / stored launches):** Yes (spawn-time expansion of stored Claude launches carrying
  `--settings`; no wire message or `SessionLaunch` format change; opened `crates/farhelm-proto/src/launch/CONTRACT.md`,
  `crates/farhelm-supervisor/src/service/core/CONTRACT.md`, `CONTRACT/launch-agent-options.md`).
- **`R-6D400` (terminal/agent hosts, adoption/replay, snapshots):** No.
- **`R-RDJKN` (release site / feedback endpoint):** No.
- **`R-ZM4W8` (restart survival / schemas / stored data meaning):** Yes (existing stored Claude sessions carrying
  `--settings` skip Farhelm's `--settings` injection instead of dropping user settings; opened
  `CONTRACT/launch-agent-options.md`, `crates/farhelm-supervisor/src/service/core/INTERNALS.md`,
  `crates/farhelm-supervisor/src/agent_kind/CONTRACT.md`).
- **`R-QMPWJ` (older farhelm / resumed conversations):** Yes (legacy and pre-`R-QTED7` stored Claude launches; opened
  `SHARED/running-sessions.md`, `CONTRACT/durability-and-upgrades.md`, `CONTRACT/launch-agent-options.md`).
- **`R-C5698` (installer / updater / release site):** No.
- **Path-independent checklist:** Wire/schema/fixtures: No. Restart survival: Running sessions unaffected; stored
  `--settings` Claude sessions preserve user settings on next launch/Restart. Installer/Mac bundle/release site: No. CLI
  surface / terminal visibility: No CLI flag changes; live probe confirmed exit 0 and zero duplicate-flag terminal
  output on Claude Code `2.1.358`. Outbound connection / credentials / trust / destructive action: Yes (security
  boundary — protects user `--settings` deny rules; opened `CONTRACT/session-creation.md`,
  `CONTRACT/launch-agent-options.md`, `CONTRACT/sessions-restart.md`, `CONTRACT/global.md`). Per-harness branches:
  Exhaustive helpers only in `agent_kind/mod.rs` and `harness.rs` (`R-48XTJ`).

## Release note

No release note needed.
