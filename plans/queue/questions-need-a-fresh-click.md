# Double-clicks and changed questions

NOTE: This is a plan for an unattended run, not a spec. The module spec tree wins over it, except where this file
carries a rule edit as an explicit step.

You are the executing agent. This file is your goal, and you have no other context from its planning. It schedules
triage outcomes recorded in `TRIAGE_OUTCOMES.md`, which the maintainer decided on 2026-12-24.

## Where to run, and how to resume

This goal runs inside a checkout of the GitHub repository `scode/farhelm`: the nearest Git worktree or jj workspace
containing your working directory. Confirm first that one of that checkout's remotes points at the repository (SSH and
HTTPS URLs both match). If none does, stop, write nothing, and say that the goal has to be started from a checkout of
the project. Project paths in this file are relative to the checkout's root.

Then follow `plans/.agents/executing.md`, "Executing one plan". The working log is `log.md` in the directory that
`cargo xtask records path plan/questions-need-a-fresh-click` prints, once you hold the plan's claim. Invoke the
`agent-resumeable` skill with that file's path. If the log exists, read it and resume where it left off, checking it
against the version control state and the open `plan/questions-need-a-fresh-click/` pull requests. If it does not exist,
this is a fresh start.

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

- Status file: `farhelm-plan-questions-need-a-fresh-click-watchdog.json` in the parent directory of the executing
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

A click or key answers a question only if it was meant for that question. The second half of a double-click on Launch or
Delete no longer accepts the warning that appears in the same place, which could start a paid sandbox or delete a whole
one. A click held while a question changes its words no longer confirms the new words, a click on a permission switch
that changes by itself midway no longer turns on what the user wanted off, and Enter no longer confirms a permanent
delete in Trash whose button has been scrolled out of view.

The plan settles six findings, named by their `TRIAGE_OUTCOMES.md` headings:

- `double-click-launch-answers-its-warning.md`
- `double-click-delete-session-deletes-sandbox.md`
- `second-close-click-ends-next-tab.md`
- `trailing-reworded-question-held-press-confirms.md`
- `trailing-permission-switch-held-press-flips.md`
- `enter-confirms-trash-delete-out-of-view.md`

## Acceptance criteria

- Double-clicking Launch when it raises the YOLO, sandbox or hook setup question leaves that question open and
  unanswered, whichever answer is under the pointer. A separate click answers it (`double-click-launch-...`).
- Double-clicking Delete session, when the first click makes Farhelm offer to delete the session and its sandbox,
  deletes nothing more and leaves that question open (`double-click-delete-session-...`).
- With "Skip session confirmations" on, double-clicking a shell tab's close button closes that tab only. Separate,
  slower clicks still close tab after tab (`second-close-click-...`).
- If a question's words change between the mouse button going down and coming up on an answer other than Cancel, nothing
  is answered and the question stays open with the new words. The next click answers what they say
  (`trailing-reworded-question-...`).
- If a switch in Settings or in a host's settings that saves at once changes by itself between the button going down and
  coming up, the click does nothing. A fresh click, Space or Enter, and a screen reader's press all still flip it
  (`trailing-permission-switch-...`).
- In Trash, and in every other question drawn inside a scrolling page, Enter or Space on an answer that is entirely
  scrolled out of view scrolls it into view and answers nothing. The next press answers
  (`enter-confirms-trash-delete-...`).
- Enter, Space and a screen reader answer questions that are in view exactly as before.

## Settled decisions

### Decided by the maintainer

- Five of the findings belong to one decision of 2026-12-24, "Ignore stray input everywhere": "a press counts only for
  what it began on, the second half of a double-click never answers a question, a menu closes if its items change, and a
  held key counts only where it was first pressed." The maintainer added: "As a principle, it is clearly correct. The
  only reason we would not fix something like this is if the consequences are tiny and it's a ton of complexity to
  actually make it completely correct." Each completion criterion adds: "If this turns out to need a lot of complexity
  for a tiny consequence, block and bring it back."
- The two double-click questions: "The second click of a double-click never answers a question", with R-45WFZ as the
  rule to change.
- The tab: "The same guard on the close button; slower deliberate clicks still close tab after tab", with R-Z8SP5 as the
  rule to change.
- The reworded question: "Ignore the click if the wording changed since the press", with R-45WFZ as the rule to change.
- Trash: "Reuse the guard the sandbox question already has".
- The switch was settled on 2026-12-23, when the maintainer agreed with the council record
  `product-council/decisions/2026-12-23-switch-changes-while-pressed.md`: "If the switch changed by itself in the middle
  of your click, Farhelm ignores that click. [...] This applies to every switch in Settings that saves immediately." Its
  criterion: "The shared switch helper ignores a mouse click when the shown value changed since the press began;
  keyboard and screen reader activation still work; a test covers it; the doc comment describing the old behavior is
  corrected. If it needs more than that one shared place, bring the item back."

### Repository constraints

- Every question goes through the prompt (R-2JEE1), so the prompt is the one place to guard its answers.
- An answer other than Cancel waits for a frame showing what the question asks now (R-45WFZ, R-TS3VJ), and an ignored
  press is never replayed.
- Only the focus coordinator knows when presses happen (R-J71VR and the module's "moved on" count), so it answers
  whether the one being handled began after a given moment.
- A shell tab opened by a click already ignores the pointer until it leaves the tab once (R-Z8SP5). That stays.
- An action in the split second before the screen updates may still act as delivered where no question or named guard is
  involved (R-5NHH8, confirmed by the maintainer).

### The planner's choices

- **Two checks, not one.** The second half of a double-click begins after the question is already on screen, so "did the
  press begin after this was shown" can't catch it, and a held press isn't a double-click. The first check reads the
  click's own `click_count()` in place, as other code does; the second compares the press with when the words or value
  were shown.
- **Later clicks of a double-click press no answer at all, Cancel included.** The decision says "never answers a
  question", and leaving the warning up lets the user read it.
- **The held-press check uses the coordinator's existing count of presses**, not a mouse-down listener on every button.
  Remember the count when the frame with the current words or value is shown; the press is valid only if it was counted
  later. Asking only whether any press came since (`has_moved_on`) would let a held click through when the user also
  touches a key before letting go, so the coordinator compares the mouse press that is being released. Keys act as they
  go down, and a screen reader's press arrives as a mouse press, so both pass.
- **On a tab's close button the double-click check applies only while confirmations are skipped.** With them on, the
  first click opens a question, which the first pull request already guards.
- **The out-of-view check moves into the prompt's inline drawing**, so all questions drawn inside a page have it and the
  launcher's own wrapper goes away. Trash is not the only scrolling page with such a question.

### Agreed fallbacks

- If an existing test fails because its window counts no presses, give that test the shared harness's coordinator and
  key interceptor. Don't loosen the check.
- If a press can reach a switch without being counted in the real app, compare the switch's shown value at the press by
  other means inside `presented_switch`. If that needs changes at the switch's callers, block, as the criterion says.
- If one inline question turns out to depend on answering while its button is out of view, leave that one out and say so
  in its pull request. Trash and the sandbox question must have the check.

## Implementation outline

**Double-clicks (first pull request).** `gpui::ClickEvent::click_count` says which click of a run this is; keyboard
clicks and the presses GPUI makes for a screen reader count as 1. In `crates/gui/farhelm-gui/src/prompt.rs`, every
answer button gets its handler from the `answer` closure in `Prompt`'s render, for centered, anchored and inline
questions alike. Return there without answering when the count is above 1, with a comment on why.

**The delete question (second pull request).** It uses the same prompt, so the guard is already in place. This pull
request proves the route the finding describes, where one question replaces another under the pointer.

**The tab's close button (third pull request).** `ask_to_close` in `crates/gui/farhelm-gui/src/terminal/set.rs` closes
at once when confirmations are skipped. Its caller on the strip discards the click event. When `skips` is true, ignore a
click whose count is above 1. The all-tabs list closes itself on the first click, so its close buttons can't get a
second one.

**The reworded question (fourth pull request).** Add to `crates/gui/farhelm-gui/src/focus.rs`, beside `has_moved_on`, a
question that takes a `Mark` and says whether the press being handled began after it. For that, `MovedOn` remembers the
count the latest mouse press made, and a capture listener for the mouse button coming up, next to the one that calls
`note_click`, notes that this press is now being completed until the next press of any kind. While one is being
completed, the question compares its count; otherwise it compares the latest press, as `has_moved_on` does. `Prompt`
already notes in a `when_shown` callback which wording was drawn (`drawn_wording`); take a `Mark` in the same callback,
and in `Prompt::answer` refuse an answer other than Cancel that a click gave (`clicked` is set) if its press didn't
begin after the mark. A key passes `None` there and acts as it goes down, so it needs no check, and the test handles
that stand for a key keep working. A refusal's reason counts as new wording already, so it is covered too. Correct the
two doc comments that describe the old behavior, on `Prompt::answer` and on `Open::reword`.

**The switch (fifth pull request).** `presented_switch` in `crates/gui/farhelm-gui/src/settings/configured.rs` keeps an
`ActionFrame` of the value shown, from `prompt.rs`. Let its shown flag also hold the `Mark` from when the value was
shown, and give `ShownAction` a second way to read the value that also asks the question from the fourth pull request.
Use it in `presented_switch` only; other users of `ActionFrame` keep `shown()`. Correct the doc comment that says a held
press asks for the opposite of the new value.

**Out of view (sixth pull request).** `scrollable_question` in
`crates/gui/farhelm-gui/src/launcher/view/sandbox_question.rs` catches Enter and Space before the button does, asks
`focus::fully_clipped` and calls `focus::reveal_control`. Move that listener onto the element that `inline` in
`prompt.rs` builds, draw the sandbox question directly in `launcher/view.rs`, and delete the wrapper.

New state: a mark in the prompt, one in each shown snapshot and the latest mouse press's count, all in memory. Nothing
is stored.

Out of scope: a click that lands in the one frame before a shifted tab strip or question is shown, which R-5NHH8
accepts; an answer that is partly out of view, or whose position moved between drawing and showing, which is the
separate queued item `trailing-scrollable-question-drawn-bounds-clipping.md`; and controls other than questions, a
skipped tab close and these switches.

## Pull requests

Each pull request also carries its finding's ledger entry and queue removal, as
`review_feedback_queue/.agents/execute-outcomes.md` describes.

1. `plan/questions-need-a-fresh-click/01-double-click-launch`:
   `fix(gui): stop a double-click from answering the question it opens`
   - Finding: `double-click-launch-answers-its-warning.md`.
   - Ignores the later clicks of a run for every answer in the prompt.
   - Rules: R-45WFZ and R-6V6DF.
   - Tests: extend `launcher/sandbox_view_tests.rs::a_press_asks_before_creating_a_sandbox_with_cancel_focused` with a
     second click (count 2) placed on Create and launch: no request goes out and the question stays. The same for the
     YOLO question. In `prompt_tests.rs`: a second click presses neither Cancel nor the confirming answer in each of the
     three presentations, and a separate click and Enter do.
   - Changelog fragment: `fixed`, worded for questions in general, with Launch and Delete session as the examples.
2. `plan/questions-need-a-fresh-click/02-double-click-delete`:
   `test(gui): prove a double-clicked delete spares the sandbox`
   - Finding: `double-click-delete-session-deletes-sandbox.md`.
   - Adds the test for the question that replaces another. The code and fragment came with the first pull request; use
     type `fix` and add a fragment instead if the route needed more code.
   - Rules: the new test in R-45WFZ's `enforced_by`.
   - Tests: extend `session_list/environment_delete_tests.rs::a_rows_unasked_delete_offers_the_whole_sandbox_delete`
     with the second click on the new question's confirming answer: no delete of the sandbox is sent.
3. `plan/questions-need-a-fresh-click/03-close-tab-once`:
   `fix(gui): close only one tab on a double-clicked close button`
   - Finding: `second-close-click-ends-next-tab.md`.
   - Does the same on the strip's close button while confirmations are skipped.
   - Rules: R-Z8SP5 and R-6V6DF.
   - Tests in `terminal/set/tests.rs`: with three shell tabs and confirmations skipped, a second click of a double-click
     on the tab that moved under the pointer sends no close, and a separate click there does. The tests around
     `a_second_press_at_new_terminals_old_spot_cannot_skip_consent` still pass.
   - Changelog fragment: `fixed`.
4. `plan/questions-need-a-fresh-click/04-reworded-question`:
   `fix(gui): ignore a click held while a question changes its words`
   - Finding: `trailing-reworded-question-held-press-confirms.md`.
   - Adds the coordinator's question and uses it in `Prompt::answer`.
   - Rules: R-45WFZ.
   - Tests: in `prompt_tests.rs`, press on Confirm, reword, show the frame, release: nothing is answered, also when
     another key was pressed before the release, and the next whole click acts on the new value; Cancel still works on
     such a release; Enter after the reword still works. In `session_list/bulk_tests.rs`, the same for a bulk Stop whose
     target changes under the press.
   - Changelog fragment: `fixed`.
5. `plan/questions-need-a-fresh-click/05-switch-held-press`:
   `fix(gui): ignore a click on a switch that changed under it`
   - Finding: `trailing-permission-switch-held-press-flips.md`.
   - Uses the fourth pull request's question in the one shared switch.
   - Rules: R-2743Q.
   - Tests in `settings/tests.rs`: press on a switch shown on, refuse its pending save so that it goes back to off, show
     the frame, release: nothing is written. Then a fresh click, Space, and a mouse press and release sent without a
     pointer move, as a screen reader's press arrives, each write the opposite of what is shown. In
     `hosts/settings/tests.rs`, the held press on a host permission switch, which is the finding's own case.
   - Changelog fragment: `fixed`.
6. `plan/questions-need-a-fresh-click/06-answer-out-of-view`:
   `fix(gui): keep Enter from confirming an answer scrolled out of view`
   - Finding: `enter-confirms-trash-delete-out-of-view.md`.
   - Moves the out-of-view check into the prompt's inline drawing and removes the launcher's wrapper.
   - Rules: no text changes. R-G9KB0 already promises this; add the Trash test to its `enforced_by`.
   - Tests: extend `trash/dialog/tests.rs::page_keys_scroll_the_global_questions_region_from_its_focused_answer`: with
     the focused Delete permanently scrolled out, Enter and Space each send nothing and bring it back into view, and the
     next press deletes. The launcher's existing sandbox question tests still pass unchanged.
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

- R-2JEE1, R-CYFE7, R-0G28N, R-GYPW2 and R-VMEW7, `crates/gui/farhelm-gui/src/prompt/CONTRACT.md`: one way to ask,
  answers act on what the question froze, the first answer wins, and how a failed answer re-arms.
- R-6DWQA, R-HJR7J, R-53Q3V and R-DT3YT, same file: live warnings, when focus moves to Cancel after a refusal, and
  controls acting on what was shown.
- R-TS3VJ, same file: shown, not merely drawn, and a replaced frame still gets its callback.
- R-DAVT7, R-MND9D and R-BW9DK, same file: a reword replaces words and value together and leaves focus alone.
- R-4F46F, R-KB8RG and R-GQ2XD, same file: an inline question's focus and Escape, and an anchored question's closing on
  a press outside it.
- R-MSEN9 and R-G7ACS, `CONTRACT/destructive-consent.md`: consent covers only what the question on screen said.
- R-CR7XB, R-KZ5JW and R-HXPNJ, same file: what "Skip session confirmations" skips, and what it never does.
- R-G9KB0 and R-XRNS6, `CONTRACT/helm-connection.md`: input acts on what was shown and in view. The sixth pull request
  makes the code follow it.
- R-5NHH8, same file: early input in the split second before the screen updates stays accepted where no guard is named.
- R-P2EH0, same file: Enter on a list's arrow-key highlight out of view still acts. A question's answers are no such
  list.
- R-9K1CK, R-4PAGG, R-YNKQ8 and R-8E0C9, `CONTRACT/keyboard-focus.md`: a held Enter never answers, where questions
  start, and what counts as moving on.
- R-J71VR and R-895Y0, `crates/gui/farhelm-gui/src/focus/CONTRACT.md`: the coordinator owns focus moves and "moved on".
- R-WDPFA, `crates/gui/farhelm-gui/src/focus/INTERNALS.md`: a press is recorded before anything acts on it.
- R-4XB1H, `crates/gui/farhelm-gui/src/focus/CONTRACT.md`: revealing a control scrolls by the least distance.
- R-4QMTF, `crates/gui/farhelm-gui/src/components/CONTRACT.md`: Page Up and Page Down from a focused answer still
  scroll.
- R-5QYXT and R-8WHZV, `crates/gui/farhelm-gui/src/settings/INTERNALS.md`: how switches record refusals and share keys.
- R-453WA and R-HGHZ2, `CONTRACT/terminal-tabs.md`: the close shortcut and the all-tabs list are untouched.
- R-SD38R, `CONTRACT/checkouts-trash.md`: where Trash's questions sit and where focus goes.

### Must change

Add each pull request's new tests to `enforced_by` of the rules it changes.

- R-45WFZ, `crates/gui/farhelm-gui/src/prompt/CONTRACT.md`, confirmed by the maintainer: `TRIAGE_OUTCOMES.md`,
  `double-click-launch-answers-its-warning.md`, `double-click-delete-session-deletes-sandbox.md` and
  `trailing-reworded-question-held-press-confirms.md` (each names this rule).
  - Current summary: "A non-Cancel answer does nothing until a frame showing what the question now asks is on screen:
    when it opens, after a reword or a change to its live warning or launch, and after a refusal, whose reason must be
    on screen."
  - New summary after pull request 1, one sentence added at the end: "A later click of a double-click answers nothing,
    Cancel included."
  - New summary after pull request 4, one more sentence: "A click whose press began before the frame with the current
    words gives no answer but Cancel."
  - The current detail is kept.
  - New detail after pull request 1, added at the end of the paragraph: "The second and later clicks of a double-click
    press no answer, so the click that raised a question, or that answered the one before it in the same place, can't
    also answer this one. That includes Cancel, which leaves the question up to be read. A separate click answers at
    once. Keys and a screen reader's press are never such a click."
  - New detail after pull request 4, added too: "If the frame that shows the current words came between the mouse button
    going down and coming up, an answer other than Cancel does nothing. Keys act as they go down."
- R-Z8SP5, `CONTRACT/terminal-tabs.md`, pull request 3, confirmed by the maintainer: `TRIAGE_OUTCOMES.md`,
  `second-close-click-ends-next-tab.md` ("Rules to change: R-Z8SP5").
  - Current summary: "A shell tab's close button sits at its left in the mark slot and shows on hover (except while
    disarmed after opening by pointer click on New terminal), focus, an open confirmation or a close in flight, without
    moving anything."
  - New summary, one sentence added: "A double-click on it closes at most the tab it began on."
  - New detail, added at the end: "When a tab closes, the next one's close button can move under the pointer. With
    session confirmations skipped, the second and later clicks of a double-click therefore close nothing. Separate
    clicks close tab after tab. With confirmations on, the question has its own guard (R-45WFZ)."
- R-6V6DF, `CONTRACT/keyboard-focus.md`, pull requests 1 and 3, follows from the settled decision
  (`double-click-launch-answers-its-warning.md`, `double-click-delete-session-deletes-sandbox.md`,
  `second-close-click-ends-next-tab.md`).
  - Current summary: "After the user dismisses, answers or submits something, a fresh press or click is ordinary input,
    subject to R-9K1CK and R-REG31."
  - New summary after pull request 1: "After the user dismisses, answers or submits something, a fresh press or click is
    ordinary input, subject to R-9K1CK, R-REG31 and the later clicks of a double-click, which answer no question
    (R-45WFZ)."
  - New summary after pull request 3, its end extended: "which answer no question (R-45WFZ) and close no further tab
    (R-Z8SP5)."
  - Add to the detail in pull request 1: "The later clicks of a double-click still count as the user moving on
    (R-8E0C9)."
  - The plan `held-keys-stay-put.md` adds the pause before a permission request takes an answer (R-N40W8) to the same
    sentence. Whichever lands second keeps both exceptions.
- R-2743Q, `CONTRACT/settings-and-preferences.md`, pull request 5, follows from the settled decision. The maintainer
  decided this one on 2026-12-23, not 2026-12-24, by agreeing with
  `product-council/decisions/2026-12-23-switch-changes-while-pressed.md`.
  - Current summary, first sentence: "Switches outside forms, the Voice shortcut and microphone choice and the Hosts
    idle auto-suspend picker save at once (presets, default and exact custom durations in detail)."
  - New summary, one sentence added after it: "A click on a switch that saves at once, here or in a host's settings,
    does nothing if its value changed by itself after the press began."
  - Add to the detail: "The next click acts on the value the switch then shows. Keys and a screen reader's press work as
    usual. This covers a host's permission and Tailscale switches too (R-G8CKR), so letting go of the button never
    grants a permission the user was removing."

### Concern answers

- R-3BX7G (supervisor wire): no. Existing requests are only withheld in more cases.
- R-6D400 (terminal and agent host wire): no.
- R-RDJKN (release site and web): no.
- R-ZM4W8 (persisted state): no. The marks live in memory with the question or switch.
- R-QMPWJ (running sessions): no.
- R-C5698 (installer and updater layout): no.
- What an older or newer component sees: no.
- What survives a restart: no.
- Installer, updater, bundle or release site layout: no.
- The command line agents are taught, or what an agent sees in its terminal: no.
- An outbound connection, credential flow, trust decision or destructive action: yes. Consent for destructive and billed
  actions and the permission switches get stricter, never looser. Contracts: `CONTRACT/destructive-consent.md` (R-MSEN9,
  R-G7ACS) and `crates/gui/farhelm-gui/src/prompt/CONTRACT.md` (R-45WFZ). No action is added.
- A per-harness or per-provider branch: no.

### Routing

```sh
scripts/spec-for crates/gui/farhelm-gui/src/prompt.rs crates/gui/farhelm-gui/src/focus.rs crates/gui/farhelm-gui/src/components/button.rs crates/gui/farhelm-gui/src/terminal/set.rs crates/gui/farhelm-gui/src/settings/configured.rs
scripts/spec-for crates/gui/farhelm-gui/src/launcher/view.rs crates/gui/farhelm-gui/src/launcher/view/sandbox_question.rs crates/gui/farhelm-gui/src/trash/dialog.rs
scripts/spec-for --part keyboard-focus
scripts/spec-for --part settings-and-preferences
scripts/spec-for --part destructive-consent
scripts/spec-for --part terminal-tabs
scripts/spec-for --part helm-connection
scripts/spec-for --part checkouts-trash
```

## Release note

No release note needed.
