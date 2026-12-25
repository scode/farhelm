# Approval cards that move, and screen readers

NOTE: This is a plan for an unattended run, not a spec. The module spec tree wins over it, except where this file
carries a rule edit as an explicit step.

You are the executing agent. This file is your goal, and you have no other context from its planning. It schedules
triage outcomes recorded in `TRIAGE_OUTCOMES.md`, which the maintainer decided on 2026-12-24.

This plan starts only once `approvals-show-hidden-text.md` is on main: it gives every approval a row of constant height
above its buttons and can lengthen its heading. This plan's pause has to cover a heading that grows, and must not start
when only the row's words change.

## Where to run, and how to resume

This goal runs inside a checkout of the GitHub repository `scode/farhelm`: the nearest Git worktree or jj workspace
containing your working directory. Confirm first that one of that checkout's remotes points at the repository (SSH and
HTTPS URLs both match). If none does, stop, write nothing, and say that the goal has to be started from a checkout of
the project. Project paths in this file are relative to the checkout's root.

Then follow `plans/.agents/executing.md`, "Executing one plan". The working log is `log.md` in the directory that
`cargo xtask records path plan/card-presses-hit-their-target` prints, once you hold the plan's claim. Invoke the
`agent-resumeable` skill with that file's path. If the log exists, read it and resume where it left off, checking it
against the version control state and the open `plan/card-presses-hit-their-target/` pull requests. If it does not
exist, this is a fresh start.

Before the first change, read what the "Executing triage outcomes" section of `review_feedback_queue/AGENTS.md` lists.
For each finding, read its ledger entry and its feedback file. The code has moved since the triage: confirm each problem
still exists before fixing it, and put a problem that is already gone in the report instead of inventing work.

## How to work

- The maintainer requires that no part of your own work goes to a weaker model or a lower effort than your own. Do not
  invoke, load or follow `scode-galaxy-brain` or `scode-model-routing`. If galaxy-brain is already active, stop it: this
  file is the maintainer's instruction to do so. Sub-agents at your own model and effort are fine, and worth considering
  where they finish the work sooner at the same quality. Agents that could conflict can work in separate worktrees or jj
  workspaces, and you merge the results. You own the stack and every pull request. Launch a model you cannot reach
  natively through `scode-harness-shellout`.
- The reviews this file and the plans flow require are not delegation of your work and are exempt from that rule: the
  review gate, the scope reassessment (at your own model and effort), and the sub-agents `plans/AGENTS.md`, "Sub-agents
  this file requires", lists, the spec-compliance review among them.
- Build a linear stack with the `jjstack` skill, on `main@origin` or on this plan's own open pull requests when
  resuming, never on another plan's. One draft pull request per triage outcome, as
  `review_feedback_queue/.agents/execute-outcomes.md`, "Execute triage outcomes", requires, with the bookmarks given
  under "Pull requests". When a pull request turns out wrong, restructure it instead of stacking a correction on top.
  Never mark one ready, and never merge.
- Never edit anything under `plans/`. The plan's state moves only through the queue script.
- Log design decisions that could have gone another way in the working log as they happen, labelled DECISION.

### Resource watchdog

Right after the resume protocol and before any delegation, start the watchdog that ships with the `scode-build-goal`
skill: `scripts/watchdog` next to that skill's `SKILL.md`, with symlinks resolved. Follow the skill's "Resource
watchdog" item for arming, proving, acting on and stopping it. Write no watchdog of your own.

- Status file: `farhelm-plan-card-presses-hit-their-target-watchdog.json` in the parent directory of the executing
  checkout (`plans/.agents/outside-files.md`, "Files outside the repository").
- Watched paths: the checkout's root, the home directory, `/tmp`, the status file's directory, your scratch directory,
  and any build directory you later create on another filesystem. Interval 60 seconds, default alert levels.
- Run `watchdog check` before every launch of a delegate or a large build, and at natural boundaries. A shortage means:
  stop launching, free what this run owns, and resume once the check passes.

### Scope reassessment

Before you build something substantially different from the outline below (a new subsystem, persistent state or a
compatibility layer it does not name, or a second copy of an existing mechanism), have a fresh-context sub-agent review
the departure. Give it this file, the outcomes, the current diff, what you want to change and why, and the simpler
alternative you ruled out, with this charter:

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

Do the same when a component keeps needing corrections after repeated reviews, before another round of repairs.

### Review gate

Before you finish a pull request, one fresh-context agent reviews its changes. The maintainer requires Opus at high
effort for it. Give the reviewer the checkout's root, the commit range, the file its findings go to, this file's goal
and acceptance criteria, and this charter in full. When tests or fixtures changed, include the whole text of
`.agents/test-authoring.md`.

> Review the changes of one pull request in the range you are given. Look for general correctness (bugs, unhandled
> cases, broken invariants, behavior that departs from the goal's acceptance criteria), design (whether the shape of the
> change fits the codebase and the goal, and whether a simpler shape would do) and idiomatic code for the languages
> involved. For changed tests, also apply the checklist included in this prompt. Report findings to the named file, most
> severe first, each with the file, the quoted code, what is wrong and the smallest fix. Say so when you find nothing.
> Edit nothing and touch no version control state.

Address the findings before moving on. Then run the spec-compliance review on every pull request that needs one, as
`plans/.agents/executing.md`, "Executing one plan", steps 8 and 11, describe.

### When something is unclear

Nobody is watching this run. Never ask the maintainer anything in conversation: no question tool, no approval prompt, no
offer of more work, no turn that ends waiting for a reply. Decide a fork that stays within the agreed scope yourself and
log it. If a decision only the maintainer can make is missing (a real change of scope, a weakened guarantee, dropped
behavior, or a rule change that needs them and that this file does not list), finish what does not depend on it, then
block as `plans/.agents/executing.md`, "Executing one plan", step 10, describes. Things worth knowing and possible
follow-ups go in the report as statements.

## Goal

A press reaches the button the user chose, or nothing. Answering an agent's approval card with the mouse on Linux no
longer moves the keyboard to Delete in a question underneath, so the next Enter can't delete a machine. When a card
moves or changes size, its answers pause for a moment, so a click on its way to one button can't land on another. And a
screen reader's press on a control that is covered or scrolled away does nothing, instead of pressing whatever is in
that spot.

The plan settles three findings, named by their `TRIAGE_OUTCOMES.md` headings:

- `linux-card-answer-moves-focus-to-delete.md`
- `approval-buttons-shift-without-pause.md`
- `screen-reader-press-hits-control-on-top.md`

## Acceptance criteria

- On Linux, with a question open and focus on Cancel, clicking an answer on an approval card answers it and leaves focus
  on Cancel, also after the card has gone. Clicking a waiting request's header does the same
  (`linux-card-answer-moves-focus-to-delete.md`).
- On every platform, clicking a card's scrolling command or message box, or a long value that scrolls sideways, leaves
  focus where it was too. The wheel scrolls them, and Tab still reaches them for scrolling by keyboard.
- On Linux with no dialog open, clicking a card's button leaves focus in the terminal or control that had it.
- Tab still reaches every button on a card, and Enter and Space still press them.
- When the answer buttons of the card on screen move or change size, for whatever reason (a heading that wraps onto
  another line, a refusal line, a new line above the terminal), they are paused for 700 ms from the last such change,
  looking and acting as they do in today's pause (`approval-buttons-shift-without-pause.md`).
- Scrolling the approval area itself, in a window too small to show it whole, starts no pause.
- With a screen reader, pressing a control that is in view and uncovered works as before. Pressing one that is behind a
  dialog, menu or card, or scrolled out of view, does nothing (`screen-reader-press-hits-control-on-top.md`).

## Settled decisions

### Decided by the maintainer

- All three findings belong to one decision of 2026-12-24, "Ignore stray input everywhere": "a press counts only for
  what it began on, the second half of a double-click never answers a question, a menu closes if its items change, and a
  held key counts only where it was first pressed." The maintainer added: "As a principle, it is clearly correct. The
  only reason we would not fix something like this is if the consequences are tiny and it's a ton of complexity to
  actually make it completely correct." Each completion criterion adds: "If this turns out to need a lot of complexity
  for a tiny consequence, block and bring it back."
- The Linux focus finding: "Clicking a card button leaves the keyboard where it was".
- The moving card: "Restart the card's existing short pause when it moves", with R-6DGH0 as the rule to change.
- The screen reader: "Press only if the chosen control is really on top", in "our copy of the UI library".

### Repository constraints

- Cards stay usable over an open dialog, and Tab goes from a card into the dialog only (R-1Q5TH, R-EN4P4).
- The approvals module's pause and the Add host dialog opened from a card share one state (R-3YG60). A newer pause
  replaces an older one (R-4VRJV).
- GPUI drops a redraw requested while a frame is being prepared (R-6A4K7). What a tracker learns there is applied after
  the frame, as `height_tracker` already does.
- The vendored GPUI is never edited by itself: a change goes into the tree and a patch file together, following
  `vendor/README.md`, "GPUI" (R-GMSQZ).

### The planner's choices

- **Card buttons keep focus where it was on a press**, using the existing `Button::keeps_focus_on_press`, tracked as
  `OnPress::KeepControl` on every platform. Today the method works on Linux only and counts the button as a text field,
  which `KeepControl` made unnecessary. The other way, making focus recovery remember the dialog's last control, is
  larger and would still leave the keyboard on the card while it is up.
- **All buttons of the approval area get this**: answers, waiting headers, a card's Copy buttons and the late notice's
  Dismiss. Each can disappear with its card, and one left out would keep the same route to Delete.
- **So do the card's scrolling boxes and values.** The decision speaks of buttons, but a click there takes focus today
  and leads to Delete the same way. The press rule a reply table in the chat view already uses closes it in a few lines.
- **The pause watches the answer bar's place and size**, measured where it is drawn. It doesn't list causes (a new tab
  strip, a refusal line, a resized window), because a list would miss the next one.
- **The row above the buttons that says how much is out of view never starts a pause.** Every card keeps its height,
  blank when nothing is hidden (`approvals-show-hidden-text.md`), so its words change without moving a button.
- **The Add host dialog pauses along with the card**, because the two share the state. If the card behind it moves, its
  buttons dim for 700 ms, which the user sees.
- **A screen reader's press that isn't allowed does nothing.** The council accepted that. Scrolling the control into
  view first would be a new behavior.
- **"On top" means what a mouse means by it**: the control's own area is hit at the point where GPUI would press.

### Agreed fallbacks

- If a card's first layout takes several frames to settle, the pause restarts in each. That only lengthens the first
  pause by those frames. Tests may draw until the layout settles before they advance the clock.
- If the pause ends up restarting without any visible move, compare positions rounded to whole pixels.
- If pausing the Add host dialog breaks one of its tests in a way a user would notice, end the restart while that dialog
  is open for the same request, and say so in R-4VRJV's detail in place of the sentence about that dialog. The card
  behind it can't be pressed by accident then, since the dialog holds the answer.
- If a node offers a press but has no area of its own recorded, its press does nothing, and a comment says so. If that
  hits a control in Farhelm, give that control an area rather than letting the press through.

## Implementation outline

**Focus stays put (first pull request).** On Linux a click focuses the button it presses (`OnPress::Control` in
`crates/gui/farhelm-gui/src/focus.rs`). When the card goes, `recover` picks the control in the dialog closest to it.
Call `keeps_focus_on_press` on the buttons made by `answer_button` and the two `copy_button` uses in
`crates/gui/farhelm-gui/src/approvals/card.rs`, and by `waiting_header` and `late_notice` in
`crates/gui/farhelm-gui/src/approvals/region.rs`. In `crates/gui/farhelm-gui/src/components/button.rs`, let the method
set its flag on every platform and track the button as `OnPress::KeepControl` instead of `Keep`. Nothing changes on
macOS, where a click focuses no button, and its other users (the Linux title bar and the sign-in form) behave as before.
Update its doc comment and the title bar test's comment, which explain the platform check.

The card's text boxes (`ScrollBox`, in `long_text`) and overflowing one-line values (`FactLine`) are scroll stops, which
take focus on a press. `stop_pressed` in `crates/gui/farhelm-gui/src/components/mod.rs` already takes the press rule as
an argument, and `split_scroll_stop_on` passes `OnPress::Keep` for a reply table. Let these two pass it as well: a
builder on `ScrollBox`, and the choice handed through `scroll_stop_on_axis`. Every other scroll stop keeps taking focus.

`Region::answer` names the focused control as the Add host dialog's opener; on Linux that is now the control the user
came from, as on macOS.

**The moving card (second pull request).** `Arming` in `crates/gui/farhelm-gui/src/approvals/answers.rs` holds the
pause. Split the part of `observe` that starts it into a method that a move can call too. In the region, put a tracker
on the answer buttons' own bar, made like `height_tracker`, that records the bar's bounds in the window together with
the request's id. When the same request's bounds differ from the last drawn ones, restart the pause through
`window.defer`. A first drawing or another request only records. When the area scrolls as a whole (`place.scrolls`),
take `region_scroll`'s offset out before comparing. The card's own text scrolls above the bar and doesn't move it.
`approvals-show-hidden-text.md`, which is on main before this plan starts, draws a row of constant height directly above
the buttons on every card: keep that row outside the tracked element.

**The screen reader's press (third pull request).** `handle_a11y_action` in `vendor/gpui/src/window.rs` turns a click
request into a mouse press at the center of the node's bounds, without looking at what is there. Keep, beside
`node_bounds` in `vendor/gpui/src/window/a11y.rs`, the `Hitbox` each node's element inserted, recorded where
`Interactivity` inserts it in `vendor/gpui/src/elements/div.rs` and cleared at the start of a frame. Before pressing,
ask the existing `Hitbox::is_hovered_at` with the center, and do nothing if it says no. It already honors clipping,
blocking surfaces and surfaces that let only scrolling through. Add this as a new patch layer under
`vendor/patches/gpui/`, with its entry, apply order and test command in `vendor/README.md`, `.agents/validation.md` and
`.agents/run-all-tests.md`. No Farhelm code answers these requests itself, so nothing else changes.

New state: the last drawn place of the answer bar, and one `Hitbox` per accessible node for the current frame. Nothing
is stored.

Out of scope: scrolling a control into view for a screen reader; controls whose middle is empty, such as a drawer's
heading or a closed link line, where the existing press point is already off; and focus recovery inside dialogs
(R-KR9GC).

## Pull requests

Each pull request also carries its finding's ledger entry and queue removal, as
`review_feedback_queue/.agents/execute-outcomes.md` describes.

1. `plan/card-presses-hit-their-target/01-card-keeps-focus`: `fix(gui): keep focus in place when a card is clicked`
   - Finding: `linux-card-answer-moves-focus-to-delete.md`.
   - Makes the approval area's buttons and a card's scrolling text leave focus alone on a press.
   - Rules: R-EN4P4, R-YNWCW and R-PQ114.
   - Tests, with clicks focusing controls as on Linux: open a machine's Delete question (it starts on Cancel), push an
     approval, click Deny once the pause is over, remove the approval: Cancel holds focus, and a fresh Enter deletes
     nothing. The same after choosing a waiting header, and after clicking a command box and a long value before Deny.
     With no dialog, a clicked answer leaves the terminal focused. Tab and Enter still answer a card, and Tab still
     reaches a command box, where Page Down scrolls it. The Add host dialog opened from a click returns focus to where
     it was.
   - Changelog fragment: `fixed`, for Linux.
2. `plan/card-presses-hit-their-target/02-moving-card-pauses`: `fix(gui): pause a card's answers when they move`
   - Finding: `approval-buttons-shift-without-pause.md`.
   - Adds the tracker on the answer bar and the restart of the pause.
   - Rules: R-6DGH0 and R-4VRJV.
   - Tests in `approvals/region_tests.rs`: with a card past its pause, move its anchor (a line appears above the
     terminal) and press the answer: nothing is sent; after 700 ms it is. The same for a change of height, such as a
     refusal line, and for a window resized so that a launch's heading takes another line. A second move restarts the
     pause. A redraw without a move doesn't, nor does the row above the buttons gaining, changing or losing its words.
     `in_a_tiny_window_the_wheel_scrolls_the_region_to_deny_and_deny_answers` passes unchanged, and
     `host_add_tests.rs::add_waits_out_the_answer_pause` still passes.
   - Changelog fragment: `fixed`.
3. `plan/card-presses-hit-their-target/03-screen-reader-press`:
   `fix(gui): ignore a screen reader press on a covered control`
   - Finding: `screen-reader-press-hits-control-on-top.md`.
   - Adds the GPUI patch layer.
   - Rules: R-G9KB0, and `implements_rules` in `vendor/CONTRACT.md`.
   - Tests in the vendored tree, beside `tests/hitbox_occlusion.rs`: a press request on an uncovered button clicks it;
     on one under a blocking surface, under a surface that lets only scrolling through, and scrolled out of its
     container, it clicks neither that button nor the one on top; a button with an ordinary child over its center still
     works. If sending such a request needs a helper in GPUI's test support, add it to the same layer.
   - Validation follows `vendor/README.md`: the patch files must reproduce the tree.
   - Changelog fragment: `fixed`.

## Done

Every pull request listed above exists as an open draft, holds its ledger and queue bookkeeping, and has passed its
review gate, and the latest `## Decisions` entry in this file, if there is one, is satisfied. Delivering the report is
your closing step, not part of the goal. Merging is not your job.

## Spec compliance

The planning review checked this plan against the module spec tree. `plans/.agents/executing.md`, "Executing one plan",
steps 8 and 11, run the review again on the built work, and `.agents/spec-compliance-review.md`, "Repeating a review",
says when a pass has to be repeated. Each rule edit below belongs in the pull request named with it. A rule change that
needs the maintainer and is not listed here is a block. Verified local text and spec corrections do not restart ordinary
code review, scope reassessment or unaffected runtime checks.

Each pull request that settles or changes a rule below by the maintainer's decision also adds one dated entry to that
rule's `HISTORY.md` under `spec-lore/`: the rule IDs, what the maintainer decided and on which date, and the triage
outcome as the source. The date is 2026-12-24 unless this file gives another. Where the history already records a
confirmation or a choice this replaces, the entry says so (R-SMCM7, R-4DGJ9).

### Must honor

- R-1Q5TH, `CONTRACT/keyboard-focus.md`: the page behind a dialog gets neither focus nor clicks, and cards stay usable.
- R-2J825, same file: no command or destructive action runs that the user didn't activate.
- R-DK175 and R-KR9GC, same file: where focus returns after a close, and that it stays inside an open dialog.
- R-4PAGG, same file: questions that must be harmless start on Cancel.
- R-MC09V, `crates/gui/farhelm-gui/src/focus/INTERNALS.md`: on Linux Tab reaches every control, card buttons included.
- R-GTEKC and R-60DWB, `crates/gui/farhelm-gui/src/focus/CONTRACT.md`, and R-WRNKE, its `INTERNALS.md`: press rules go
  through the coordinator, and where focus returns.
- R-A06TZ and R-W4PPP, `CONTRACT/keyboard-focus.md`: every scrolling region is a tab stop and scrolls by keyboard.
- R-P1QYF and R-B0G0D, `crates/gui/farhelm-gui/src/layers/CONTRACT.md`: Escape on a card, and what a card's area covers.
- R-G5V54 and R-YXHDK, same file: which surfaces let the pointer through and which block it.
- R-YT23K, `CONTRACT/helm-connection.md`: the cards' pause holds against early input.
- R-3YG60 and R-B9RH8, `crates/gui/farhelm-gui/src/approvals/CONTRACT.md`: the Add host dialog shares the pause, and
  answers name the card's request.
- R-AX2C9, R-P3E9Z, R-83KZX and R-FRGHE, `crates/gui/farhelm-gui/src/approvals/INTERNALS.md`: how the region is placed
  and when it scrolls as a whole.
- R-AVDHZ, R-ZGZWJ, R-ZT5HP and R-WSGMQ, `CONTRACT/agent-cli-approvals.md`: the same as users see it, and cards staying
  answerable over dialogs.
- R-HEH9R, `CONTRACT/open-url-and-tunnels.md`: links open after the card's ordinary pause.
- R-6A4K7, `crates/gui/farhelm-gui/INTERNALS.md`: no redraw request while a frame is prepared.
- R-8MRC4, `crates/gui/INTERNALS.md`: timers go through the ticker.
- R-GMSQZ, `vendor/INTERNALS.md`: vendored changes come with their patch files.
- R-N5DRS and R-47XMQ, `crates/INTERNALS.md`: the GPUI version doesn't change.

### Must change

Add each pull request's new tests to `enforced_by` of the rules it changes.

- R-EN4P4, `crates/gui/farhelm-gui/src/layers/CONTRACT.md`, pull request 1, follows from the settled decision.
  - Current summary: "Approval cards over a dialog keep their presses and focus; Tab goes from a card into the dialog
    only."
  - New summary: "Approval cards over a dialog keep their presses, and focus that is on them; a press on a card leaves
    focus where it was; Tab goes from a card into the dialog only."
  - Current detail, in part: "a press on a card is the card's, since it is drawn above the veil and occludes;"
  - New detail: "a press on a card is the card's, since it is drawn above the veil and occludes, and a press anywhere on
    it, its buttons and scrolling text included, leaves focus where it was on every platform, so a question under it
    keeps focus on the answer that had it;"
- R-YNWCW, same file, pull request 1, follows from the settled decision.
  - Current detail, last sentence: "Unlike the pills it takes presses and focus."
  - New: "Unlike the pills it takes presses, and Tab can put focus on its controls (R-EN4P4)."
  - Current summary: "The approval region is drawn above every dialog and popover but a raised one, and takes presses
    and focus."
  - New summary: "The approval region is drawn above every dialog and popover but a raised one, takes presses, and can
    hold keyboard focus."
- R-PQ114, `crates/gui/farhelm-gui/src/components/CONTRACT.md`, pull request 1, follows from the settled decision.
  - Current summary, last sentence: "Only a reply table's stop differs: a press on it doesn't take focus (detail)."
  - New: "Only a reply table's stop and an approval card's differ: a press on them doesn't take focus (detail)."
  - Add to the detail: "An approval card's scrolling boxes and values don't take focus from a press either, so a click
    there can't leave focus on a card that is about to go (R-EN4P4)."
- R-6DGH0, `CONTRACT/agent-cli-approvals.md`, pull request 2, confirmed by the maintainer: `TRIAGE_OUTCOMES.md`,
  `approval-buttons-shift-without-pause.md` ("Rules to change: R-6DGH0").
  - Current summary: "The answer buttons pause for 700 ms whenever the waiting list or the expanded request changes."
  - New summary: "The answer buttons pause for 700 ms whenever the waiting list or the expanded request changes, or the
    buttons move or change size on screen (not by the user's own scrolling of the region)."
  - Current detail: "Why: so a click already aimed at the previous request cannot answer the next one."
  - New detail: "Why: so a click already aimed at the previous request, or at a button that has since moved, cannot give
    another answer."
- R-4VRJV, `crates/gui/farhelm-gui/src/approvals/INTERNALS.md`, pull request 2, follows from the settled decision.
  - Current summary: "Any change to the waiting list's IDs or to the expanded request restarts the 700 ms answer pause,
    and a newer pause replaces an older one."
  - New summary: "Any change to the waiting list's IDs, to the expanded request or to where its answer bar is drawn
    restarts the 700 ms answer pause, and a newer pause replaces an older one."
  - Add to the detail: "The bar's place is compared as drawn, whatever moved it, less the region's own scroll offset.
    The Add host dialog shares the pause (R-3YG60), so it pauses too."

- R-G9KB0, `CONTRACT/helm-connection.md`, pull request 3, follows from the settled decision.
  - Current summary: "By default a pointer or keyboard action uses the target, consent and preconditions of the frame
    the user was shown, or is ignored when that frame has not been shown yet or its target is no longer in view
    (exceptions in detail)."
  - New summary, one sentence added: "A screen reader's press acts only if a mouse press at the middle of its control
    would reach that control; otherwise it does nothing."
  - Add to the detail, after "A drop lands where the pointer was released.": "A screen reader's press on a control that
    is covered or scrolled away there neither presses what is on top nor scrolls the control into view."
- `vendor/CONTRACT.md`, pull request 3: add R-G9KB0 and R-1Q5TH to `implements_rules`, since the vendored GPUI alone
  decides where a screen reader's press goes.

### Concern answers

- R-3BX7G (supervisor wire): no. An approval's answer is sent as before, or later.
- R-6D400 (terminal and agent host wire): no.
- R-RDJKN (release site and web): no.
- R-ZM4W8 (persisted state): no.
- R-QMPWJ (running sessions): no.
- R-C5698 (installer and updater layout): no.
- What an older or newer component sees: no.
- What survives a restart: no.
- Installer, updater, bundle or release site layout: no.
- The command line agents are taught, or what an agent sees in its terminal: no.
- An outbound connection, credential flow, trust decision or destructive action: yes for the trust decision and for
  destructive questions. Approvals get stricter, never looser. Contracts: `CONTRACT/agent-cli-approvals.md` (R-6DGH0),
  `CONTRACT/keyboard-focus.md` (R-4PAGG, R-1Q5TH) and `CONTRACT/helm-connection.md` (R-G9KB0).
- A per-harness or per-provider branch: no.

### Routing

```sh
scripts/spec-for crates/gui/farhelm-gui/src/approvals/card.rs crates/gui/farhelm-gui/src/approvals/region.rs crates/gui/farhelm-gui/src/approvals/answers.rs crates/gui/farhelm-gui/src/components/button.rs crates/gui/farhelm-gui/src/components/mod.rs crates/gui/farhelm-gui/src/components/scroll_box.rs crates/gui/farhelm-gui/src/layers.rs
scripts/spec-for vendor/gpui/src/window.rs vendor/gpui/src/window/a11y.rs vendor/gpui/src/elements/div.rs vendor/README.md
scripts/spec-for --part agent-cli-approvals
scripts/spec-for --part keyboard-focus
scripts/spec-for --part helm-connection
```

## Release note

No release note needed.
