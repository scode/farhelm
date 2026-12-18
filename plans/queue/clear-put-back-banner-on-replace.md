# Clear put-back banner on `/model` or `/effort`

This goal runs unattended in the checkout the executing session runs in. Every project path below is relative to that
checkout's root.

## Checkout

Confirm first that the nearest Git worktree (`.git` file or directory) or jj workspace containing the session's working
directory belongs to `scode/farhelm` on GitHub (any remote matching host, owner, and name, SSH or HTTPS, with or without
`.git`). Do not walk up to an enclosing checkout if the nearest one fails. If it does not match, stop before the resume
protocol, write nothing (including no log), and tell the user to start the goal from a checkout of `scode/farhelm`.

## Resume protocol

Right after confirming the checkout, follow `plans/.agents/executing.md`, "Executing one plan", and
`plans/.agents/outside-files.md`, "Files outside the repository", to open the plan's working log in the
`plan/clear-put-back-banner-on-replace` record (`cargo xtask records path plan/clear-put-back-banner-on-replace`, file
`log.md`). Invoke the `agent-resumeable` skill anchored at that `log.md`. If `log.md` already exists, read all of it and
resume where the previous holder left off after cross-checking against VCS state and GitHub PRs; if it does not exist,
treat this as a fresh start.

## Execution mode

This goal uses explicit **no-workhorse mode**. Do not send any unit of your own decomposition to a weaker model or a
lower effort than your own. Do not invoke, load, or follow `scode-galaxy-brain` or `scode-model-routing` at any point;
if `scode-galaxy-brain` is already active, stop it immediately.

Sub-agents at your own model and effort are allowed and worth considering when they finish work sooner without costing
quality, at your judgment. If concurrent agents might conflict, run them in separate worktrees or jj workspaces and
merge the results back while keeping ownership of the `jjstack` stack and every PR. Any sub-agent whose model is not
available as a native sub-agent type, including reviewers, is launched through `$scode-harness-shellout`.

The sub-agents listed in `plans/AGENTS.md`, "Sub-agents this file requires" (the resume check, cold reads of Blocked
questions and reports, the spec-compliance review, and the user-facing text review) are exempt from any delegation
restriction and are not routed through galaxy-brain. The per-PR review gate below keeps the exact model and effort
demanded, and scope reassessment runs at your own model and effort.

## Resource watchdog

Right after the resume protocol and before your first delegation, start the `scode-build-goal` skill's
`scripts/watchdog` (located next to that skill's `SKILL.md`, resolved via `realpath` at runtime). Follow
`scode-build-goal`, "Resource watchdog", for verification, monitoring, alert handling, fallback, and shutdown.

Keep the watchdog status file at `farhelm-plan-clear-put-back-banner-on-replace-watchdog.json` in the parent directory
of the executing checkout — never inside the `plan/clear-put-back-banner-on-replace` record directory. Watch the
checkout root, the user's home directory, the system temporary directory, the parent directory holding the status file,
your own scratch directory, and any additional filesystem hosting a worktree or build directory you create. Use a
60-second sampling interval and the script's default alert levels.

## Goal

Retire a directly integrated agent prompt box's put-back banner (`Unsent::Restored`, keeping any `Unsent::Others` count
of other returned prompts in history) when a dispatched `/model` or `/effort` setting change leaves the prompt box empty
(no text and no attachment chips), and when pasting over an escaped command name during a history walk ends the walk
with no attachment chips.

### Acceptance criteria

1. In `crates/gui/farhelm-gui/src/direct_agent/view.rs`, `DirectAgentView::run_slash`: move `self.history = None;`
   before the retirement check and, in the `!clear` branch, call `self.retire_put_back_if_emptied(cx)` after
   `state.set_text("", window, cx)` and `self.history = None`.
   - When neither text nor attachment chips remain, `Unsent::Restored` retires to `None`, or shrinks to
     `Unsent::Others(more)` when `more.count > 0`.
   - When attachment chips remain, `Unsent::Restored` stays (unlike `/clear`, which unconditionally calls
     `put_back_gone()`).
   - Recalling `/model <choice>` or `/effort <choice>` via Up while a put-back prompt was set aside and dispatching it
     also retires `Unsent::Restored` (when no chips remain) because `self.history` is already `None`.
   - `Unsent::Named`, `Unsent::Others`, `Unsent::Dropped`, `Unsent::Replaced`, and `uncertain_before_clear` stay
     untouched across setting changes.
   - Refused setting changes and `Run::Fill` (bare `/model` or `/effort`) leave all notes untouched.
2. In `crates/gui/farhelm-gui/src/direct_agent/view.rs`, `DirectAgentView::composer_pasted` (`if touched` branch,
   pasting over an escaped command name): capture `let walked = self.history.take().is_some();` (or reuse the boolean
   returned by a history-walk helper if `save-draft-on-history-walk-exit` landed first). When
   `walked && self.chips.is_empty()`, call `self.put_back_gone()` and ensure `cx.notify()` is called so the view redraws
   even when the pasted text is identical and emits no `TextInputEvent::Changed` event.
3. Update local comments in `crates/gui/farhelm-gui/src/direct_agent/view.rs` that become stale (module docs around
   lines 83–87, `others_unsent_text` around lines 522–525, `retire_put_back_if_emptied` around lines 3183–3190,
   `run_slash` `!clear` branch around lines 3981–3983, and `composer_pasted` `if touched` branch around lines
   4300–4306). Cite `R-A70GF` rather than restating another module's contract.
4. Update `R-A70GF` in `crates/gui/farhelm-gui/src/direct_agent/CONTRACT.md` (summary, detail, accepted gap, and
   `enforced_by`, keeping the `## Summary` section within its 3,072-byte cap) and append a dated entry to
   `spec-lore/crates/gui/farhelm-gui/src/direct_agent/HISTORY.md`, per `## Spec compliance` below. Use "dispatched" (not
   "successful") for `/model` and `/effort`, and "when an edit or a paste ends a history walk" (not "ending a history
   walk") so stepping back with Down is not included. Do not claim that closing the surface retires `Unsent::Restored`
   (that separate gap lives in `review_feedback_queue/trailing-closed-agent-leaves-put-back-note.md` and is out of
   scope).
5. Add targeted GPUI tests in `crates/gui/farhelm-gui/src/direct_agent/tests.rs` (following `.agents/test-authoring.md`)
   covering:
   - Replacing a put-back prompt with `/model <choice>` and `/effort <choice>` and pressing Enter retires
     `Unsent::Restored`, and shrinks to `Unsent::Others` when `more.count > 0`.
   - Recalling `/model <choice>` via Up during a walk over a put-back prompt and pressing Enter retires
     `Unsent::Restored` when no chips remain, and keeps it when attachment chips remain.
   - Running `/model <choice>` with attachment chips remaining keeps `Unsent::Restored`.
   - Running `/model <choice>` keeps `Unsent::Named` and `uncertain_before_clear`; a refused setting change keeps
     `Unsent::Restored`.
   - Pasting over an escaped command name in a recalled entry during a walk over a put-back prompt retires
     `Unsent::Restored` (and shrinks to `Unsent::Others` when `more.count > 0`) for both identical paste (verifying the
     rendered view drops `NOTE_ID` without another edit) and differing paste, and keeps it when chips remain.
   - Stepping out of a history walk with Down back to the set-aside put-back draft still keeps `Unsent::Restored` (if
     not already covered).
6. In the same PR (the last code PR):
   - Remove the source entry from `TODO.md`.
   - Remove `review_feedback_queue/trailing-setting-command-leaves-put-back-note.md`,
     `review_feedback_queue/trailing-composer-pasted-walk-leaves-put-back-note.md`, and
     `review_feedback_queue/trailing-r-a70gf-summary-dropped-setting-changes.md`, along with their matching lines in
     `review_feedback_queue/INDEX.md`, per `review_feedback_queue/AGENTS.md`, "Lifecycle".
   - Amend the existing unreleased changelog fragment `releasing/changelog.d/agent-put-back-note-clears.md` (or add a
     new fragment if it has already been consumed by a stable release) per `AGENTS.md`, "Changelog fragments".

## Requirement sources

- **Original TODO entry (verbatim, `TODO.md`):**
  > **Retire a direct-agent prompt box's put-back banner when `/model` or `/effort` empties it.** When a returned prompt
  > is showing its `"…; it is back in the editor."` banner and you select all, replace it with `/model` or `/effort`,
  > and press Enter (leaving the prompt box empty), the banner stays on screen claiming a prompt the prompt box no
  > longer holds because `R-A70GF` currently keeps unsent-prompt notes across setting changes. Retire the put-back
  > banner when a `/model` or `/effort` change empties the prompt box (and check the related select-all-and-type-over
  > and paste-over-recalled-prompt paths that can also leave the banner behind after the returned prompt is gone). (From
  > `direct-agent-surface-and-composer` review, 2026-12-15.)
- **Maintainer planning decisions (2026-12-17):**
  - Scope: "Fix both bugs; accept single-step overwrite" — fix `/model`/`/effort` emptying the prompt box and
    paste-over-recalled-prompt (escaped command name), and accept single-step overwrite (Select All + type/paste
    non-empty text outside a history walk) as a recorded accepted gap in `R-A70GF`.
  - Review gate: "GPT 6.3 Astra Medium" (single fresh-context agent with the general review charter on `gpt-6.3-astra`
    at `medium` effort).
  - Release note: "No release note needed".
- **Binding repository constraints:** `crates/gui/farhelm-gui/src/direct_agent/CONTRACT.md` (`R-A70GF`, `R-CZFGC`,
  `R-67S0N`, `R-P8XKC`), `INTERNALS.md` (`R-F8PMQ`, `R-51AQN`, `R-1S9PD`, `R-DBDAA`),
  `crates/gui/farhelm-gui/INTERNALS.md` (`R-6A4K7`, `R-RQX27`), `review_feedback_queue/AGENTS.md` ("Lifecycle"),
  `AGENTS.md` ("Changelog fragments", "Tests and validation").
- **Planner-proposed implementation choices:** Reuse `put_back_gone` and `retire_put_back_if_emptied` directly with no
  new state fields or shared 2-line helper across `composer_changed` and `composer_pasted` (their `else` and `notify`
  paths differ). Leave `review_feedback_queue/trailing-closed-agent-leaves-put-back-note.md` out of scope as a separate
  queued item. Keep this plan separate from `save-draft-on-history-walk-exit`; do not fold `put_back_gone()` into a
  history-walk draft-saving helper.

## Implementation outline

One small PR (`plan/clear-put-back-banner-on-replace/01-retire-put-back-note`) touching
`crates/gui/farhelm-gui/src/direct_agent/view.rs`, `tests.rs`, `CONTRACT.md`,
`spec-lore/crates/gui/farhelm-gui/src/direct_agent/HISTORY.md`, `TODO.md`, `review_feedback_queue/` (three resolved
items + `INDEX.md`), and `releasing/changelog.d/agent-put-back-note-clears.md`. No protocol, schema, layout, or shared
`TextInput` changes.

## Scope reassessment

Before implementing a substantial departure from the outline (or after repeated corrective reviews of the same
component), run a fresh-context review at your own model and effort with this charter verbatim, supplying the original
request, decisions, outline, current diff, and proposed departure (what changed, why it is necessary, and which simpler
alternative was ruled out):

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

## Stack and PR discipline

Set up the stack on `main@origin` (or the plan's own open PRs when resuming), never another plan's PRs, per
`plans/.agents/executing.md`, "Executing one plan". Use the `jjstack` skill with bookmark
`plan/clear-put-back-banner-on-replace/01-retire-put-back-note`. Keep every PR a draft; never mark one ready and never
merge. Restructure a PR that needs correcting rather than stacking a correction on top (including open PRs from an
earlier run).

Never edit `plans/` (plan state moves only through the queue script). Never edit user-facing docs pages under
`website/src/content/docs/` (other than `custom-agent-contract.md` if applicable) or `scripts/docs-shots/`, per
`website/AGENTS.md`, "Regular changes do not edit docs pages". Follow `AGENTS.md` for commit messages, changelog
fragments, and validation (including `python -B scripts/check-test-sleeps.py` for Rust tests and
`python3 -B scripts/spec-for check` for spec edits).

## Review gate

Before finishing any PR, delegate a review of its changes to a single fresh-context agent on **`gpt-6.3-astra` at
`medium` effort** (an explicit demand; launch natively or through `$scode-harness-shellout`). Supply the checkout root,
the commit range or bookmark to review, the private findings file path in your scratch directory, and this charter
verbatim:

> review the PR's changes for general correctness (bugs, unhandled cases, broken invariants, wrong behavior against the
> goal's acceptance criteria), design (whether the shape of the change fits the codebase and the goal, and whether a
> simpler shape would), and idiomatic code for the languages involved; report findings to a named file, most severe
> first, with the file, the quoted code, what is wrong, and the smallest fix; edit nothing and touch no VCS state.

Address what it finds before moving on. Because this PR modifies Rust tests, also supply `.agents/test-authoring.md`
verbatim to the reviewer per `AGENTS.md`, "Tests and validation".

## Decision logging and unattended fallback

Log consequential design decisions in `log.md` with a scannable `DECISION` label and the alternatives considered.
Resolve routine implementation forks within the agreed scope. Do not authorize a material scope expansion, weakened
guarantee, or omitted required behavior by logging it.

Never ask the maintainer anything in conversation — not even an optional question, offer, or prompt. Every fork is
either decided within scope and logged as `DECISION`, or escalated as a block per `plans/.agents/executing.md`,
"Executing one plan" (Blocking). Things the maintainer should know and possible follow-ups go into the delivery report
as statements.

## Done criterion

This goal is done when the PR exists as a draft, has passed its review gate (and the execution-time spec-compliance
review), and the latest `## Decisions` entry, if any, is satisfied. Delivering the report is the executor's closing
step, not part of this goal.

## Spec compliance

During execution, run the spec-compliance review per `plans/.agents/executing.md`, "Executing one plan", steps 8 and 11,
and follow `.agents/spec-compliance-review.md`, "Repeating a review". Any rule change not listed below that needs the
maintainer under `.agents/spec-compliance-review.md`, "Rules that need the maintainer", is a block. Verified local text
and spec corrections do not restart ordinary code review, scope reassessment, or unaffected runtime checks.

### Must honor

- `R-CZFGC` (`crates/gui/farhelm-gui/src/direct_agent/CONTRACT.md`): keep parking the surface whenever `more.count > 0`
  (via `Unsent::Others`) or any other note naming a prompt only this surface holds remains, until the next send.
- `R-F8PMQ` (`crates/gui/farhelm-gui/src/direct_agent/INTERNALS.md`): keep the kept draft and chips in sync across
  `run_slash` and `composer_pasted`; never overwrite the kept draft during an unended walk.
- `R-51AQN` (`crates/gui/farhelm-gui/src/direct_agent/INTERNALS.md`): preserve slash-command dispatch, refusal, and
  escaped-command-name paste-over rules (including Wayland's hand-off rule).
- `R-P8XKC` (`crates/gui/farhelm-gui/src/direct_agent/CONTRACT.md`): preserve Enter semantics for built-ins, prompts,
  and completed/recalled commands.
- `R-67S0N` (`crates/gui/farhelm-gui/src/direct_agent/CONTRACT.md`) and `R-3K9DF`
  (`crates/gui/farhelm-gui/src/components/CONTRACT.md`): preserve escaping and `Completed::pasted_over` / `fallback`
  semantics.
- `R-1S9PD` (`crates/gui/farhelm-gui/src/direct_agent/INTERNALS.md`): keep `Unsent::Restored` while attachment chips
  remain (except on `/clear`), do not let in-flight uploads hold `Unsent::Restored`, and keep attachment refusals
  visible beside prompt notes.
- `R-DBDAA` (`crates/gui/farhelm-gui/src/direct_agent/INTERNALS.md`): preserve Escape retraction and Ctrl+C draft-clear
  behavior.
- `R-QHC43` and `R-ATSYP` (`CONTRACT/direct-agents.md`): preserve `/clear`, `/model`, `/effort` dispatch/refusal
  behavior and host prompt-queue semantics.
- `R-6A4K7` (`crates/gui/farhelm-gui/INTERNALS.md`): call `cx.notify()` from event handlers (`composer_pasted`) whenever
  mutating `self.unsent` without a subsequent change event.
- `R-R6TZG` (`CONTRACT/keyboard-focus.md`): keep exposing `Unsent::Restored` and `Unsent::Others` through the existing
  accessible `NOTE_ID` `HostSentence` row.
- `R-48XTJ` (`INTERNALS.md`) and `R-RQX27` (`crates/gui/farhelm-gui/INTERNALS.md`): add no per-harness branch and no
  `cfg(test)` production branch.

### Must change

Each edit below goes in the PR that changes the behavior (`01-retire-put-back-note`), alongside a dated entry in
`spec-lore/crates/gui/farhelm-gui/src/direct_agent/HISTORY.md`.

- **`R-A70GF` summary** (`crates/gui/farhelm-gui/src/direct_agent/CONTRACT.md`) — _follows directly from settled
  behavior / `#5656` alignment_:
  - **Current:** "- R-A70GF: Beyond R-PXT0D, nothing is resent: an in-flight prompt settles on the supervisor's answer,
    returns refused once a later one settles, or on reattach by the snapshot, put back (a cut-off retraction only if it
    never went) or named beside a draft (uncertain after `/clear`); new runs and closed sessions drop it with a note."
  - **Planned new:** "- R-A70GF: Beyond R-PXT0D, nothing is resent: an in-flight prompt settles on the supervisor's
    answer, returns refused once a later one settles, or on reattach by the snapshot, put back (a cut-off retraction
    only if it never went) or named beside a draft (uncertain after `/clear`); new runs and closed sessions drop it with
    a note. A put-back note retires (keeping any count of others in history) when the editor empties (no text or chips),
    on `/clear`, or when an edit or paste ends a walk without chips; refused setting changes, and setting changes
    leaving chips, keep it, and setting changes leave all other notes intact (gaps in detail)."
- **`R-A70GF` detail (retirement and setting changes)** (`crates/gui/farhelm-gui/src/direct_agent/CONTRACT.md`) —
  _follows directly from settled behavior / `#5656` alignment_:
  - **Current:** "A setting change such as `/model` or `/effort` sends no prompt and settles none, so it leaves every
    note this rule describes in place, whether it goes through or is refused: a prompt put back or named beside a draft,
    one named as uncertain at `/clear`, and the first of the prompts dropped."
  - **Planned new:** Replace with two paragraphs:
    - Paragraph 1: "The note saying a prompt is back in the editor (cut off, refused, or retracted alongside other
      returned prompts) retires once the editor holds neither text nor attachment chips (by editing, Ctrl+C, removing
      the last chip, or dispatching `/model` or `/effort`), when `/clear` is dispatched (even if attachment chips
      remain, since they belong to the next prompt, R-QHC43), or when an edit—or a paste over an escaped command name,
      whether or not the text changes—ends a history walk onto a recalled entry with no attachment chips (leaving the
      set-aside draft out of the editor, R-F8PMQ; stepping back out of a walk with `Down` keeps the note). Uploads still
      under way do not hold the note. When that note also counted other prompts handed back to the prompt history,
      retiring it keeps that standalone count (and its lost-attachment count) rather than clearing the note."
    - Paragraph 2: "A setting change such as `/model` or `/effort` sends no prompt and settles none, so if it is refused
      it leaves every note this rule describes in place, and if it is dispatched it leaves every note in place except a
      put-back note when the editor is left with neither text nor attachment chips (a put-back note with chips
      remaining, a prompt named beside a draft, a standalone count of other returned prompts in history, one named as
      uncertain at `/clear`, and the first of the prompts dropped or replaced all stay)."
- **`R-A70GF` detail (accepted gap)** (`crates/gui/farhelm-gui/src/direct_agent/CONTRACT.md`) — _confirmed with
  maintainer (2026-12-17)_:
  - **Current:** No current rule.
  - **Planned new:**
    `Accepted gap: outside a history walk, replacing the entire put-back prompt's text with non-empty text in one edit or paste (such as Select All followed by typing or pasting) never empties the editor, so the put-back note stays until the editor empties or a prompt or command clears it.`
- **`R-A70GF` `enforced_by`** (`crates/gui/farhelm-gui/src/direct_agent/CONTRACT.md`) — _follows directly from `#5656`
  and this plan_:
  - Add all 9 existing retirement tests from `#5656`
    (`emptying_the_editor_retires_the_note_that_a_prompt_is_back_in_it`,
    `the_note_over_a_put_back_prompt_goes_with_its_last_chip`,
    `clear_retires_the_note_that_a_prompt_is_back_in_the_editor`,
    `clearing_the_editor_leaves_the_notes_naming_prompts_never_put_back`,
    `emptying_the_editor_keeps_the_count_of_prompts_left_in_the_history`,
    `an_edit_to_a_walked_entry_retires_the_note_over_a_put_back_prompt`,
    `removing_the_last_chip_mid_walk_keeps_the_note_while_the_set_aside_draft_has_text`,
    `removing_the_last_chip_of_a_files_only_put_back_mid_walk_retires_the_note`,
    `an_upload_under_way_does_not_hold_the_note_over_a_cleared_prompt`) plus the new tests added by this plan.

### Planning checklist of concerns

- `R-3BX7G`, `R-6D400`, `R-RDJKN`, `R-ZM4W8`, `R-QMPWJ`, `R-C5698`: No (in-memory GUI editor note lifetime only; no
  wire, host, persisted, compatibility, or packaging change).
- Path-independent concerns (older/newer format, restart survival, installer/updater/Mac bundle/release site, agent
  CLI/terminal output, outbound connection/credential/trust/destructive action, per-harness/per-provider branch): No.

## Release note

No release note needed.
