# Restore prior focus when cancelling Checkout Trash's "Delete all"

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
`plan/trash-delete-all-cancel-focus` record (`cargo xtask records path plan/trash-delete-all-cancel-focus`, file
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

Keep the watchdog status file at `farhelm-plan-trash-delete-all-cancel-focus-watchdog.json` in the parent directory of
the executing checkout — never inside the `plan/trash-delete-all-cancel-focus` record directory. Watch the checkout
root, the user's home directory, the system temporary directory, the parent directory holding the status file, your own
scratch directory, and any additional filesystem hosting a worktree or build directory you create. Use a 60-second
sampling interval and the script's default alert levels.

## Goal

Update Checkout Trash's inline confirmations — both global **Delete all** and per-host **Delete all on …** — so
cancelling or dismissing them returns keyboard focus to where it was before the confirmation opened (`R-DK175`), instead
of forcing focus onto the opening button on open and on cancel.

### Acceptance criteria

1. In `crates/gui/farhelm-gui/src/prompt.rs`: add a minimal `pub` helper `ask_inline_returning_to` sharing
   `ask_inline_inner` with an explicit `opener: Option<FocusHandle>` parameter. Have `ask_inline` and
   `ask_inline_fallible` pass `window.focused(cx)` into `ask_inline_inner` (leaving their signatures and all other
   callers unchanged), while `ask_inline_returning_to` passes its `opener: Option<FocusHandle>` verbatim (`None` stores
   no return target; it must not fall back to `window.focused(cx)` via `or_else`). Keep `Question::returns_to` rejected
   on inline questions in debug builds (`R-DQ0GN`). If a prompt is replaced on macOS, expose a tiny predicate on
   `Inline<T>` (checking the same full set of handles as `Prompt::close`: `cancel_focus`, `alternative_focus`,
   `confirm_focus`, `link_focus`) to tell whether a `FocusHandle` belongs to the currently open inline question.
2. In `crates/gui/farhelm-gui/src/trash/dialog.rs`:
   - Remove the unconditional `self.focus_delete_opener(host, Some(mark), window, cx)` call in `TrashDialog::ask`, and
     remove `focus_delete_opener` (no callers remain).
   - Capture the prior focus handle `prior` using the same pre-press pattern as
     `crates/gui/farhelm-gui/src/templates/dialog.rs:592-599`: if `window.focused(cx)` equals
     `layers::top_container(window, cx)`, use `focus::focus_as_the_press_began(cx).or(focused)`; otherwise `focused`.
     (Checkout Trash is the only dialog calling `ask_inline` with `keeps_focus_on_empty_click: false`, so on macOS a
     click on a button falls through to the dialog container before `ask` runs; using `window.focused(cx)` alone would
     return focus to the container instead of e.g. `Close`, violating `R-DK175`.)
   - If `self.open_question(cx)` is already open and the resolved `prior` handle belongs to that open inline question
     (for example, clicking a second `Delete all` button on macOS while `prompt-confirm` of the first question holds
     focus), carry forward the existing question's stored `prior` instead of capturing a handle inside the prompt being
     replaced. If the user moved focus outside the open question before clicking (such as Tab to another button or
     clicking it on Linux), record that new control.
   - Pass `prior` into `prompt::ask_inline_returning_to` so `Cancel` (click or keyboard) and `Escape` inside the inline
     question return focus to `prior` inside the Trash dialog (`R-4F46F`).
   - Store `prior: Option<WeakFocusHandle>` alongside `asked` so `TrashDialog::dismissed` (footer `Close`, header close,
     or `Escape` outside the question) calls `focus::focus_in_layer` on `prior` with a fresh `Mark` when it upgrades.
   - Keep `.busy(...)` on `delete_all` (and the asking host button while `asked_by` matches) so that when the asking
     button _was_ the prior focus (e.g., keyboard activation or Linux click) and becomes temporarily busy during a
     background refresh, focus can still return to it cleanly.
   - Update all stale doc and inline comments in `crates/gui/farhelm-gui/src/trash/dialog.rs` (including lines 32–33,
     43, 55, 107, 109, 115–116, 184–185, 254–255, 552–554, 681–682, and 797), citing `R-DK175` / `R-SD38R` without
     restating the focus rulebook.
3. In `crates/gui/farhelm-gui/src/focus.rs`: update the doc comment on `focus_as_the_press_began` (around lines 371–372)
   so it no longer says only the Templates dialog's leave question uses it. (Keep the 6-line `top_container` +
   `focus_as_the_press_began` check inline at both sites, or extract a tiny `pub(crate)` helper in `focus.rs` — your
   judgment; log as `DECISION` if extracting.)
4. Update specs, history, and parity docs:
   - `CONTRACT/checkouts-trash.md`, `R-SD38R` (summary, detail, and `enforced_by`) per `## Spec compliance` below.
   - `crates/gui/farhelm-gui/src/prompt/CONTRACT.md`, `R-4F46F` detail (for `ask_inline_returning_to`) and `R-DQ0GN`
     detail/`enforced_by` (for `Question::returns_to`), per `## Spec compliance` below.
   - `spec-lore/HISTORY.md`: append a dated entry recording the amendment to `R-SD38R` to follow `R-DK175`.
   - `docs/gpui/parity/other-dialogs.md`: update both lines 250–253 and lines 557–561 to match the new behavior and test
     names.
5. Update and add GPUI tests in `crates/gui/farhelm-gui/src/trash/dialog/tests.rs` (following
   `.agents/test-authoring.md`):
   - Under `click_focuses_controls(false)` (macOS click rule): with initial focus on `trash-close`, clicking global
     `trash-delete-all` and pressing `Escape` (or clicking `Cancel`) returns focus to `trash-close`; similarly for
     per-host `trash-host-delete-2`.
   - Under `click_focuses_controls(false)`: dismissing via `Close`, header close (`checkout-trash-dialog-close`), and
     outside `Escape` restores `prior` through `TrashDialog::dismissed`.
   - Under `click_focuses_controls(false)`: replacing an already-open confirmation (clicking `trash-delete-all`, then
     clicking `trash-host-delete-2` or `trash-delete-all` again while `prompt-confirm` holds focus) and cancelling
     returns focus to `trash-close`.
   - Under keyboard activation / default Linux click rule: cancelling via `Escape`, `Cancel`, `Close`, header close, or
     outside `Escape` returns focus to the focused button, including while `trash-delete-all` is busy during a
     background re-read.
   - When the prior focused control disappears while the confirmation is open, cancelling leaves focus safely inside the
     Trash dialog (`R-KR9GC`).
6. In the same PR (the last code PR):
   - Remove the source entry from `TODO.md`.
   - Add a `fix` changelog fragment under `releasing/changelog.d/` per `AGENTS.md`, "Changelog fragments".

## Requirement sources

- **Original TODO entry (verbatim, `TODO.md`):**
  > **Return focus on cancel for Checkout Trash's "Delete all" confirmation.** Cancelling the global "Delete all"
  > confirmation in Checkout Trash currently always moves focus to the "Delete all" button (even after a macOS click
  > that never focused it), instead of returning focus to where it was before like every other confirmation (R-DK175,
  > R-SD38R). Make it restore prior focus on cancel. (From `settings-dialogs-and-focus` review, 2026-12-15.)
- **Maintainer planning decisions (2026-12-17):**
  - Scope: "Fix both global and per-host" — update both global **Delete all** and per-host **Delete all on …**
    confirmations together.
  - Review gate: "GPT 6.3 Astra Medium" (single fresh-context agent with the general review charter on `gpt-6.3-astra`
    at `medium` effort).
  - Release note: "No release note needed".
- **Binding repository constraints:** `CONTRACT/keyboard-focus.md` (`R-ZQNZD`, `R-DK175`, `R-R42A3`, `R-K8WN2`,
  `R-KR9GC`, `R-YNKQ8`, `R-R6TZG`), `CONTRACT/checkouts-trash.md` (`R-SD38R`, `R-D9SQ8`, `R-RDTK2`),
  `crates/gui/farhelm-gui/src/prompt/CONTRACT.md` (`R-4F46F`, `R-DQ0GN`, `R-KB8RG`),
  `crates/gui/farhelm-gui/src/focus/CONTRACT.md` (`R-J71VR`, `R-60DWB`, `R-FZ5CF`),
  `crates/gui/farhelm-gui/src/layers/CONTRACT.md` (`R-PCB77`, `R-X7RG1`).
- **Planner-proposed implementation choices:** Use `ask_inline_returning_to` (keeping `Question::returns_to` rejected on
  inline questions per `R-DQ0GN`) rather than changing `Question::ignored_by`. Carry forward `prior` when replacing an
  already-open confirmation whose own control was captured by the pre-press lookup.

## Implementation outline

One small PR (`plan/trash-delete-all-cancel-focus/01-restore-prior-focus`) touching
`crates/gui/farhelm-gui/src/trash/dialog.rs`, `tests.rs`, `crates/gui/farhelm-gui/src/prompt.rs`,
`crates/gui/farhelm-gui/src/prompt/CONTRACT.md`, `crates/gui/farhelm-gui/src/focus.rs`, `CONTRACT/checkouts-trash.md`,
`spec-lore/HISTORY.md`, `docs/gpui/parity/other-dialogs.md`, `TODO.md`, and `releasing/changelog.d/`. Reuses
`ask_inline_inner`, `focus::focus_as_the_press_began`, `layers::top_container`, and `focus::focus_in_layer`. No
protocol, schema, or layout changes.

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
`plan/trash-delete-all-cancel-focus/01-restore-prior-focus`. Keep every PR a draft; never mark one ready and never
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

- `R-DK175` (`CONTRACT/keyboard-focus.md`): closing or cancelling a Trash confirmation returns focus to where it was
  before it opened on every platform, including when the opening button never held focus (and when replacing an
  already-open confirmation on macOS).
- `R-ZQNZD` and `R-R42A3` (`CONTRACT/keyboard-focus.md`): Trash's focus wording yields to `CONTRACT/keyboard-focus.md`;
  fix UI drift toward the rulebook.
- `R-YNKQ8` (`CONTRACT/keyboard-focus.md`): keep permanent trash deletion confirmations starting on the confirming
  button (`Delete permanently`).
- `R-R6TZG` (`CONTRACT/keyboard-focus.md`): keep consent, warning, and status text available to assistive technology.
- `R-K8WN2` (`CONTRACT/keyboard-focus.md`) and `R-PCB77` (`crates/gui/farhelm-gui/src/layers/CONTRACT.md`): keep Trash's
  `keeps_focus_on_empty_click: false` unchanged.
- `R-KR9GC` (`CONTRACT/keyboard-focus.md`) and `R-XBPQ5` (`crates/gui/farhelm-gui/src/focus/CONTRACT.md`): keep focus
  inside the Trash dialog, including when the prior focused control has disappeared.
- `R-6V6DF`, `R-8E0C9`, `R-9K1CK`, `R-REG31`, `R-RPNXY`, `R-2805S` (`CONTRACT/keyboard-focus.md`): preserve moved-on
  checks, held/composing Enter guard, layered Escape behavior, and question-closing triggers.
- `R-D9SQ8`, `R-RDTK2`, `R-ADFJ2`, `R-3Q9K1`, `R-WWGDW`, `R-HVZFM` (`CONTRACT/checkouts-trash.md`) and `R-Y8BEK`,
  `R-ERKQK` (`crates/gui/farhelm-gui/src/session_list/CONTRACT.md`): preserve Trash initial focus, Tab order,
  availability of Close/Escape during deletes, frozen batches, and immediate single-entry Delete.
- `R-DQ0GN`, `R-2JEE1`, `R-0WP18`, `R-4V48E`, `R-KB8RG` (`crates/gui/farhelm-gui/src/prompt/CONTRACT.md`): keep Trash's
  confirmation as an inline `prompt` where `Escape` acts as `Cancel`, and keep `Question::returns_to` rejected on inline
  questions in debug builds.
- `R-J71VR`, `R-GTEKC`, `R-V4D20`, `R-895Y0`, `R-FZ5CF`, `R-RW94D`, `R-MGT79`, `R-60DWB`, `R-8GH0R`
  (`crates/gui/farhelm-gui/src/focus/CONTRACT.md`): move focus only through `focus::focus_in_layer` with a `Mark`, never
  `window.defer` or raw GPUI focus calls, and do not pre-focus the opening button on open.
- `R-X7RG1`, `R-DBKX9`, `R-6E7NY`, `R-KB711` (`crates/gui/farhelm-gui/src/layers/CONTRACT.md`): preserve inline Escape
  handling and `TrashDialog::dismissed` hook routing.
- `R-MSEN9`, `R-HXPNJ`, `R-CR7XB` (`CONTRACT/destructive-consent.md`): keep bulk trash confirmations unskipped and bound
  to what was shown on screen.
- `R-KJ5VF` (`CONTRACT/global.md`): keep global and per-host Trash confirmations behaving consistently.

### Must change

Each edit below goes in `01-restore-prior-focus`, alongside a dated entry in `spec-lore/HISTORY.md`.

- **`R-SD38R`** (`CONTRACT/checkouts-trash.md`) — _confirmed with maintainer (2026-12-17, both global and per-host) /
  aligns with `R-DK175`_:
  - **Current summary:**
    `- R-SD38R: The global confirmation sits in a bounded keyboard-scrollable region above the footer, focused on open; cancelling refocuses Delete all; per-host ones stay in their section.`
  - **Planned new summary:**
    `- R-SD38R: The global confirmation sits in a bounded keyboard-scrollable region above the footer, focused on open; per-host ones stay in their section; cancelling or dismissing either returns focus to where it was before it opened (R-DK175).`
  - **Current detail:** `The global confirmation's actions are brought into view and focused when it opens.`
  - **Planned new detail:**
    `The global confirmation's actions are brought into view and focused when it opens. Cancelling or dismissing an open global or per-host confirmation (via Cancel, Close, the header's close, or Escape) returns focus to where it was before the confirmation opened (R-DK175). A press that focuses no control (such as a macOS click on a button in this dialog, which is not listed in R-K8WN2) is judged by where focus was as the press began; when that confirmation replaces an already-open one while focus sits inside the replaced confirmation, the replaced confirmation's prior focus carries forward (if focus had moved outside the open confirmation before the press, that new control becomes the prior focus).`
    (Update `enforced_by` to include the updated macOS cancel-focus test and keep
    `cancelling_returns_focus_to_delete_all_while_it_is_unavailable` valid if renamed.)
- **`R-4F46F` detail** (`crates/gui/farhelm-gui/src/prompt/CONTRACT.md`) — _follows directly from adding
  `ask_inline_returning_to`_:
  - **Current detail:**
    `It takes focus on its starting answer when it opens, unless the user has moved on, and an answer returns focus to what held it before, inside the owner's dialog.`
  - **Planned new detail addition:** Append: "By default it records the currently focused control;
    `ask_inline_returning_to` lets a caller pass the return focus handle explicitly (for example, a pre-press focus
    handle in a dialog whose empty space takes focus, or a carried-forward handle when replacing an open inline
    question), and passing `None` stores no return target (`Question::returns_to` stays rejected on inline questions,
    R-DQ0GN)."
- **`R-DQ0GN` detail** (`crates/gui/farhelm-gui/src/prompt/CONTRACT.md`) — _follows directly from relied-on pre-existing
  behavior (`prompt.rs:666-669`)_:
  - **Current detail clause:** "and the empty-click and Escape-home rules (the layers only; an inline question leaves
    both to its owner's dialog)"
  - **Planned new detail clause:** "and the empty-click, Escape-home, and named-control return (`Question::returns_to`)
    rules (the layers only; an inline question leaves empty space and Escape to its owner's dialog and returns focus via
    its own opener)"
  - Append
    `test:crates/gui/farhelm-gui/src/prompt_tests.rs::an_inline_question_that_names_a_control_to_return_to_fails_a_debug_build`
    to `R-DQ0GN`'s `enforced_by`.

### Planning checklist of concerns

- `R-3BX7G`, `R-6D400`, `R-RDJKN`, `R-ZM4W8`, `R-QMPWJ`, `R-C5698`: No (transient GUI focus state only).
- Path-independent concerns: No (does not add a destructive action; changes only post-cancel focus return on an existing
  destructive confirmation; `CONTRACT/destructive-consent.md` `R-MSEN9`, `R-HXPNJ`, `R-CR7XB` and
  `CONTRACT/keyboard-focus.md` `R-DK175`, `R-YNKQ8` were inspected and remain satisfied).

## Release note

No release note needed.
