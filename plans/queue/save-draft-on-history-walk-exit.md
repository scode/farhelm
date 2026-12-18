# Save unsent draft in prompt history when leaving a history walk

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
`plan/save-draft-on-history-walk-exit` record (`cargo xtask records path plan/save-draft-on-history-walk-exit`, file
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

Keep the watchdog status file at `farhelm-plan-save-draft-on-history-walk-exit-watchdog.json` in the parent directory of
the executing checkout — never inside the `plan/save-draft-on-history-walk-exit` record directory. Watch the checkout
root, the user's home directory, the system temporary directory, the parent directory holding the status file, your own
scratch directory, and any additional filesystem hosting a worktree or build directory you create. Use a 60-second
sampling interval and the script's default alert levels.

## Goal

Keep a non-empty set-aside draft in the view's in-memory prompt history (`DirectAgentView::cleared`) whenever the user
leaves a history walk in a directly integrated agent's prompt box without stepping back to restore it, matching how
Ctrl+C keeps an ordinary cleared draft.

### Acceptance criteria

1. In `crates/gui/farhelm-gui/src/direct_agent/view.rs`:
   - Add a private helper `end_history_walk(&mut self) -> bool` that calls `self.history.take()`, and if `Some(walk)`
     with `!walk.draft.is_empty()`, moves `walk.draft` and filters `walk.completed` with
     `.filter(|c| c.intact(&walk.draft))`, pushing `Kept::Draft(walk.draft, completed)` onto `self.cleared`. Drop
     `walk.lost` and do not store attachment chips (prompt history is text-only). Return whether a walk was active
     (`bool`). Do not fold `put_back_gone()` into this helper (keep the two contracts separate).
   - Call `self.end_history_walk()` at all 5 non-restore exit sites:
     1. `send_prompt` (sending a recalled prompt or agent command).
     2. `run_slash` (dispatching `/clear`, `/model <choice>`, or `/effort <choice>` — note: if
        `clear-put-back-banner-on-replace` landed first, `self.end_history_walk()` must run **before**
        `self.retire_put_back_if_emptied(cx)` so `self.history` is `None` before the emptiness check).
     3. `interrupt` (pressing Ctrl+C over a non-empty recalled entry with no selection): push the currently displayed
        recalled entry onto `self.cleared` **first**, then call `self.end_history_walk()` so the set-aside draft is
        appended after it and recalled on the first Up press. (Over an empty recalled entry, `interrupt` still takes the
        `None` branch and does not end the walk.)
     4. `composer_changed` (editing a recalled entry: typing, Backspace, Delete, Undo/Redo, or paste that changes text),
        keeping `let walked = self.end_history_walk();`.
     5. `composer_pasted` (`if touched` branch, pasting over an escaped command name in a recalled entry, even when the
        pasted text is identical), preserving `let walked = self.end_history_walk();` if
        `clear-put-back-banner-on-replace` uses `walked`.
   - Leave `browse` unchanged so stepping back out of a walk (Down past the newest entry, or either arrow when history
     emptied under the walk) restores `walk.draft`, its intact `completed`, and its `lost` pick directly into the editor
     without pushing to `self.cleared`.
   - Do not push when a send or slash command is refused, or on `Run::Fill` (bare `/model` or `/effort`), since those do
     not end the walk.
   - Keep existing fixed-bucket ordering and adjacent-only deduplication in `history_entries` (`transcript.prompts()`,
     `cleared`, `transcript.held()`, `in_flight`).
   - Update stale comments in `crates/gui/farhelm-gui/src/direct_agent/view.rs` (`Kept`, `cleared`, `history_entries`,
     `composer_changed`, module doc around lines 133–139, `retire_put_back_if_emptied` around lines 3188–3189,
     `composer_changed` inline comment around lines 3602–3604, and `composer_pasted` inline comment around lines
     4300–4303), citing `R-F8PMQ` / `R-51AQN` rather than restating cross-module rules.
2. Update `R-F8PMQ` and `R-51AQN` in `crates/gui/farhelm-gui/src/direct_agent/INTERNALS.md`, `R-P8XKC` in
   `crates/gui/farhelm-gui/src/direct_agent/CONTRACT.md`, and append a dated entry to
   `spec-lore/crates/gui/farhelm-gui/src/direct_agent/HISTORY.md`, per `## Spec compliance` below. (Keep
   `INTERNALS.md`'s summary edit concise and within its allowance.)
3. Add targeted GPUI tests in `crates/gui/farhelm-gui/src/direct_agent/tests.rs` (following `.agents/test-authoring.md`)
   covering:
   - Sending a recalled prompt keeps the non-empty set-aside draft in prompt history (reachable via Up).
   - Running a recalled `/clear`, `/model <choice>`, or `/effort <choice>` keeps the set-aside draft in prompt history.
   - Pressing Ctrl+C mid-walk over a non-empty recalled entry keeps both entries in prompt history with the set-aside
     draft recalled first on Up.
   - Editing a recalled entry, and pasting over an escaped command name in a recalled entry (including identical paste),
     keep the set-aside draft in prompt history.
   - Starting a walk from an empty editor does not push an empty entry into prompt history.
   - A set-aside draft carrying an intact `slash::Completed` record (e.g., Tab-completed agent command) keeps that
     record when recalled from history after leaving the walk; a typed `/clear` still runs Farhelm's `/clear`; a
     `walk.lost` pick is dropped.
   - Stepping back with Down (and with Up when history emptied under the walk) restores the set-aside draft without
     duplicating it into `cleared`.
   - Refused sends, refused built-ins, `Run::Fill` (bare `/model` or `/effort`), and Ctrl+C over an empty recalled entry
     do not end the walk or push the set-aside draft.
4. In the same PR (the last code PR):
   - Remove the source entry from `TODO.md`.
   - Add a `feat` or `fix` changelog fragment under `releasing/changelog.d/` per `AGENTS.md`, "Changelog fragments".

## Requirement sources

- **Original TODO entry (verbatim, `TODO.md`):**
  > **Keep an unsent direct-agent draft in prompt history when leaving a history walk.** Pressing Up in a directly
  > integrated agent's prompt box and then leaving the history walk any way other than pressing Down — sending a
  > recalled prompt, running a recalled `/model` or `/clear`, or pressing Ctrl+C — currently discards the draft typed
  > before walking history. Keep that set-aside draft in prompt history instead, matching what Ctrl+C already does for
  > an ordinary draft. (From `prompt-history-drafts` review, 2026-12-15.)
- **Maintainer planning decisions (2026-12-17):**
  - Exit paths: "All 5 exit paths, including edit/paste" (`send_prompt`, `run_slash`, `interrupt`, `composer_changed`,
    `composer_pasted`).
  - Ctrl+C mid-walk order: "Set-aside draft first on Up" (push shown recalled entry first, then set-aside draft).
  - Review gate: "GPT 6.3 Astra Medium" (single fresh-context agent with the general review charter on `gpt-6.3-astra`
    at `medium` effort).
  - Release note: "No release note needed".
- **Binding repository constraints:** `crates/gui/farhelm-gui/src/direct_agent/INTERNALS.md` (`R-F8PMQ`, `R-51AQN`,
  `R-DBDAA`, `R-1S9PD`), `CONTRACT.md` (`R-P8XKC`, `R-67S0N`, `R-A70GF`, `R-CZFGC`),
  `crates/gui/farhelm-gui/src/components/CONTRACT.md` (`R-3K9DF`), `CONTRACT/direct-agents.md` (`R-ATSYP`, `R-QHC43`).
- **Planner-proposed implementation choices:** One private `end_history_walk(&mut self) -> bool` helper moving fields
  out of `Browse` (no clone via `Browse::kept`). Keep fixed-bucket ordering and adjacent-only deduplication in
  `history_entries`. Keep this plan separate from `clear-put-back-banner-on-replace`.

## Implementation outline

One small PR (`plan/save-draft-on-history-walk-exit/01-keep-walk-draft`) touching
`crates/gui/farhelm-gui/src/direct_agent/view.rs`, `tests.rs`, `INTERNALS.md`, `CONTRACT.md`,
`spec-lore/crates/gui/farhelm-gui/src/direct_agent/HISTORY.md`, `TODO.md`, and `releasing/changelog.d/`. Reuses
`self.cleared: Vec<Kept>` and `Kept::Draft`. No protocol, schema, persistence (`drafts::PromptDrafts`), or layout
changes.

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
`plan/save-draft-on-history-walk-exit/01-keep-walk-draft`. Keep every PR a draft; never mark one ready and never merge.
Restructure a PR that needs correcting rather than stacking a correction on top (including open PRs from an earlier
run).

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

- `R-DBDAA` (`crates/gui/farhelm-gui/src/direct_agent/INTERNALS.md`): Ctrl+C clears non-empty draft text first on a
  fresh press and otherwise interrupts; over an empty recalled entry it does not end the walk or discard the set-aside
  draft.
- `R-ATSYP` (`CONTRACT/direct-agents.md`): prompt queueing, Escape retraction, and once-per-press Esc/Ctrl+C semantics
  remain unchanged.
- `R-QHC43` (`CONTRACT/direct-agents.md`): Farhelm built-in precedence holds on typed names, while Tab-completed or
  recalled agent commands keep their agent-prompt identity across save and recall.
- `R-3K9DF` (`crates/gui/farhelm-gui/src/components/CONTRACT.md`): saved set-aside drafts remain in editor spelling;
  only an intact Farhelm-written command name (`slash::Completed`) is sent raw while advertised.
- `R-67S0N` (`crates/gui/farhelm-gui/src/direct_agent/CONTRACT.md`): saved drafts are not double-escaped on recall, and
  drafts without a command record still escape raw hidden characters in their first word via `slash::put_back_draft`.
- `R-1S9PD` (`crates/gui/farhelm-gui/src/direct_agent/INTERNALS.md`): prompt history remains text-only (no attachment
  chips stored), and `put_back` still treats an active history walk as a non-empty editor.
- `R-A70GF` (`crates/gui/farhelm-gui/src/direct_agent/CONTRACT.md`): in-flight prompt settlement, put-back notes, and
  text-only prompt history remain unchanged.
- `R-CZFGC` (`crates/gui/farhelm-gui/src/direct_agent/CONTRACT.md`): saving a set-aside draft into `self.cleared` does
  not add an `unsent` note or park the terminal set on session switch.
- `R-KD04V` (`CONTRACT/helm-connection.md`), `R-J76YW` & `R-PFA82` (`crates/gui/farhelm-gui/src/store/CONTRACT.md`):
  per-view prompt history does not survive a UI-session reset.
- `R-H800G` (`crates/gui/farhelm-gui/src/store/CONTRACT.md`): no private copies of shared store state.
- `R-48XTJ` (`INTERNALS.md`), `R-WKWRY` (`crates/INTERNALS.md`), `R-G645K` (`crates/gui/INTERNALS.md`): no per-harness
  branching, green clippy with `-D warnings`, no `unwrap`/`expect` in GUI production code.

### Must change

Each edit below goes in `01-keep-walk-draft`, alongside a dated entry in
`spec-lore/crates/gui/farhelm-gui/src/direct_agent/HISTORY.md`.

- **`R-F8PMQ`** (`crates/gui/farhelm-gui/src/direct_agent/INTERNALS.md`) — _confirmed with maintainer (2026-12-17, 5
  exit sites and Ctrl+C push order)_:
  - **Current summary:**
    `- R-F8PMQ: The editor's draft and chips are kept per UI session and session key, with the command name Farhelm wrote into the draft and the slash-command menu's pick over it, and a view made again opens on them; a history walk keeps the draft it set aside, never the entry it shows.`
  - **Planned new summary:**
    `- R-F8PMQ: The editor's draft and chips are kept per UI session and session key, with the command name Farhelm wrote into the draft and the slash-command menu's pick over it, and a view made again opens on them; a history walk keeps the draft it set aside, never the entry it shows, and leaving a walk without restoring it saves a non-empty set-aside draft to the view's prompt history (detail).`
  - **Current detail (final sentence):**
    `A history walk shows entries without touching the kept draft, so leaving the walk restores what the user had typed.`
  - **Planned new detail (final sentence):** "A history walk shows entries without touching the kept draft; stepping
    back out of the walk (Down past the newest entry, or either arrow when the history emptied under the walk) restores
    the set-aside draft, its intact command record and its lost pick into the editor without adding it to the prompt
    history. Leaving a walk any other way — sending a prompt, running a built-in, clearing a non-empty shown entry with
    Ctrl+C, editing a shown entry, or pasting over a shown entry's escaped command name — appends a non-empty set-aside
    draft to the view's in-memory prompt history (not `drafts::PromptDrafts`, matching a draft cleared with Ctrl+C) with
    its intact completed command record and without attachment chips or a lost slash-menu pick. On Ctrl+C over a
    non-empty shown entry, the shown entry is appended first and the set-aside draft after it, so the next Up recalls
    the set-aside draft." (Append new tests to `enforced_by`.)
- **`R-51AQN` detail** (`crates/gui/farhelm-gui/src/direct_agent/INTERNALS.md`) — _follows directly from settled
  behavior_:
  - Update all three occurrences of Ctrl+C-cleared draft wording:
    - "A draft cleared with Ctrl+C was never submitted..." -> "A draft kept in the prompt history (cleared with Ctrl+C
      or saved on leaving a history walk, R-F8PMQ) was never submitted and comes back as the text it was, so a `/clear`
      the user typed still runs Farhelm's `/clear`, unless Farhelm wrote its name (Tab, a history walk or a put-back)."
    - `...apart from drafts cleared with Ctrl+C...` ->
      `The history keeps prompts that went out, which are raw, apart from drafts cleared with Ctrl+C or saved on leaving a history walk, which hold the editor's own text and are never escaped again where they are already in its spelling, since escaping is not idempotent; such a draft is read back to the raw value when sent only when Farhelm wrote its name (Tab, a history walk or a put-back).`
    - `A cleared draft without a record of its own...` ->
      `Such a kept draft without a record of its own is the user's text: its first word is shown escaped only when it holds an invisible or direction-changing character, its arguments left as they were.`
  - Append the new test checking intact `slash::Completed` and typed `/clear` on a walk-saved draft to `enforced_by`.
- **`R-P8XKC` detail** (`crates/gui/farhelm-gui/src/direct_agent/CONTRACT.md`) — _follows directly from settled
  behavior_:
  - **Current:**
    `a draft cleared with Ctrl+C comes back as the text it was, typed unless Farhelm wrote its name (R-51AQN).`
  - **Planned new:**
    `a draft cleared with Ctrl+C or saved on leaving a history walk comes back as the text it was, typed unless Farhelm wrote its name (R-51AQN).`

### Planning checklist of concerns

- `R-3BX7G`, `R-6D400`, `R-RDJKN`, `R-ZM4W8`, `R-QMPWJ`, `R-C5698`: No (`cleared` is per-view in-memory state;
  `drafts::PromptDrafts` semantics are unchanged).
- Path-independent concerns: No new flow; preserves the existing `R-51AQN` / `R-P8XKC` / `R-3K9DF` distinction between
  raw sent prompts, intact Farhelm-written command names, and typed drafts.

## Release note

No release note needed.
