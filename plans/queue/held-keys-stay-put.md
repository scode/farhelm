# Held and repeated keys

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
`cargo xtask records path plan/held-keys-stay-put` prints, once you hold the plan's claim. Invoke the `agent-resumeable`
skill with that file's path. If the log exists, read it and resume where it left off, checking it against the version
control state and the open `plan/held-keys-stay-put/` pull requests. If it does not exist, this is a fresh start.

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

- Status file: `farhelm-plan-held-keys-stay-put-watchdog.json` in the parent directory of the executing checkout
  (`plans/.agents/outside-files.md`, "Files outside the repository").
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

Holding a key a little too long, or tapping Enter twice, no longer does something the user didn't aim at. Repeats of a
held key count only where the key was first pressed: opening a session from the sidebar with Enter, pressing a button
that then disappears, or ending a quick-launch key sequence no longer sends the rest of the held key to an agent,
whether it runs in a terminal or in Farhelm's chat view. In the chat view, a second Enter right after sending a message
no longer approves the permission request the message was about.

The plan settles four findings, named by their `TRIAGE_OUTCOMES.md` headings:

- `held-enter-on-session-row-types-into-agent.md`
- `held-enter-on-vanishing-control-types-into-agent.md`
- `held-sequence-end-key-reaches-agent.md`
- `second-enter-after-send-approves-request.md`

## Acceptance criteria

- Pressing Enter on a session's row in the sidebar and holding it opens the session, and no repeat of that Enter reaches
  its terminal or, for a directly integrated agent, its message box (`held-enter-on-session-row-...`).
- Holding any key while focus moves into a terminal or a chat view's message box by any route but a click (a session
  chosen by keyboard, a held Tab walking into it, a shell tab that exits under the user) gives it none of that key's
  repeats. A held letter types nothing there and a held Backspace deletes nothing (`held-enter-on-session-row-...`,
  `held-enter-on-vanishing-control-...`).
- Pressing a key on a control that disappears, outside any dialog or menu, and holding it does nothing more once focus
  has gone home (`held-enter-on-vanishing-control-...`).
- Anywhere else, a held letter, Backspace, Enter or Space does nothing more once focus has moved. A held Tab still walks
  on through controls, and held arrows, Page Up, Page Down, Home and End still move through lists and menus whose
  highlight carries focus with it.
- In every one of these cases, releasing the key and pressing it again, or pressing another key, acts at once, with no
  waiting time (the ledger: "a new press still counts at once").
- Shortcuts that switch tabs and are meant to repeat while held still repeat.
- Ending a quick-launch key sequence with Enter or Escape, or cancelling it with a second press of its prefix, and
  holding that key, also when its Cmd or Ctrl is let go first, sends no repeat to the agent, to a session the sequence
  opened, to New session or to a naming dialog (`held-sequence-end-key-reaches-agent.md`).
- With a permission request waiting in the chat view, sending a message with Enter and pressing Enter again within 400
  ms answers nothing. The same holds for every other way the message box empties: a slash command, Ctrl+C, deleting the
  text, removing the last attachment (`second-enter-after-send-approves-request.md`).
- During that pause the request takes no answer at all, by key or by click, and looks as it does in today's pause when a
  request appears: dimmed, its line of answer keys blank, nothing moving. The user can keep typing. After it, a fresh
  Enter answers.

## Settled decisions

### Decided by the maintainer

- All four findings belong to one decision of 2026-12-24, "Ignore stray input everywhere": "a press counts only for what
  it began on, the second half of a double-click never answers a question, a menu closes if its items change, and a held
  key counts only where it was first pressed."
- "As a principle, it is clearly correct. The only reason we would not fix something like this is if the consequences
  are tiny and it's a ton of complexity to actually make it completely correct." Each completion criterion adds: "If
  this turns out to need a lot of complexity for a tiny consequence, block and bring it back."
- `held-enter-on-vanishing-control-types-into-agent.md` and `held-sequence-end-key-reaches-agent.md`: "This supersedes
  the maintainer's 2026-11-18 decision for a held key's automatic repeats only: a new press still counts at once." The
  first also names the rule to change, R-S0XCJ.
- `held-sequence-end-key-reaches-agent.md`: "Use the existing held-key protection here too".
- `second-enter-after-send-approves-request.md`: "Briefly pause answer keys whenever the message box empties", with
  R-N40W8 as the rule to change. The council record the maintainer agreed with
  (`product-council/decisions/2026-12-24-stray-clicks-and-keys.md`) puts it as "a waiting permission request takes no
  answers for a moment. You can keep typing."

### Repository constraints

- A key press is recorded before anything acts on it (R-WDPFA), and only the actions module installs the keystroke
  interceptor (R-9ZHBH). The new check therefore lives in those two existing places.
- Tab shortcuts and other physical-key rows are matched before any binding and may repeat (R-DYCFS); the rows that act
  once per press keep doing so (R-17VXP, R-QG05J).
- The armed key capture gets every key-down first, held repeats included (R-ZTWH0).
- After Escape closes the last layer, a second Escape within half a second goes nowhere (R-REG31, R-B6QNX). That guard
  stays as it is.
- The permission guard measures time on the executor's clock and starts only from an uncovered frame that has been shown
  (R-N40W8, R-K1HWE, R-TS3VJ). GUI code uses no other clock or timer (R-8MRC4, R-2HHWP).

### The planner's choices

- **One memory of where the key went down.** The focus coordinator records which control held focus at each fresh key
  press, and the interceptor drops a held repeat when focus is now somewhere else. This covers the session row, the
  vanishing control and any later route at once; a guard on each focus move would have to be repeated for every new one.
- **Keys that walk keep walking, up to an agent.** Tab, the arrows, Page Up, Page Down, Home and End are pressed to move
  on, so a repeat after they moved focus is still what the user asked for. In a terminal or a chat view's text field
  they mean something else (complete a command, bring back an earlier message, pick another answer), so there their
  repeats stop like any other key's.
- **The existing closing guard stays beside it.** It also covers Escape's half second and a held Tab that closed a menu,
  which the new memory does not replace.
- **Sequence keys get the held-key guard only.** No extra half second is added for Escape. The council mentioned one,
  but the ledger limits the change to a held key's repeats.
- **The pause after the message box empties is the request's existing 400 ms guard, started again.** Clicks and Alt with
  a digit wait too. One pause means the bar never looks ready while it isn't, and nothing new has to be kept in step.

### Agreed fallbacks

- If a control's focus handle is replaced while the same control stays on screen, so that a legitimate repeat is
  dropped, compare the control's identity where the coordinator already knows it. Do not weaken the check for terminals
  and message boxes.
- If a test expects a held key from elsewhere to arrive in a text field, change the test to expect that it never
  arrives.

## Implementation outline

**The held-key memory (first pull request).** `MovedOn` in `crates/gui/farhelm-gui/src/focus.rs` already keeps what held
focus as the latest click began (`press_began`, read by `focus_as_the_press_began`). Let `note_press`, which runs first
for every key-down, record it for a fresh key press too, where it sets `last_press`. Its two readers ask only while
focus is on a dialog itself and fall back to the focused control, so they get the same answer. Update the doc comments
that say a key ends the record.

Add a small question beside `key_held`: is the key held, was the last press a key (`last_press` is set), and is the
recorded control gone or not the one that holds focus now? A click clears `last_press`, so after a click the answer is
no.

`intercept` in `crates/gui/farhelm-gui/src/actions.rs` asks it in its last branch, next to `runs_once_per_press`, after
the key capture, dictation and the physical-key rows have had the key. That order is what keeps tab shortcuts and
dictation keys repeating. When the answer is yes it stops the key, unless the key is one that walks (listed above, with
or without modifiers) and the context stack holds neither `TERMINAL_CONTEXT` nor `DIRECT_AGENT_CONTEXT` together with
`TEXT_INPUT_CONTEXT`. `DIRECT_AGENT_CONTEXT` alone is too wide: it is on the surface's root, so it also covers the
answer buttons Tab walks through. Check that the chat view's message box really has `TEXT_INPUT_CONTEXT`.

**The vanishing control (second pull request).** `recover` and `settle_home` in `focus.rs` move focus home without a
guard. The memory from the first pull request already covers them, because the pressed control's handle is gone or no
longer focused. This pull request proves it for the routes the finding names and changes the rule. If one route slips
past, fix it in the memory, not at that route.

**The key that ends a sequence (third pull request).** `on_key` in `crates/gui/farhelm-gui/src/templates/armed.rs` ends
a sequence on Enter, Escape and a second prefix without arming anything. The sequence never takes focus, so the new
memory may see no move either, and the repeats reach whatever has focus. Call the existing
`focus::note_closing(true, ..)` for those three, after `end` and before `enter`. Its first argument means "held repeats
only". The guard compares the whole chord, and on a Mac a repeat carries the modifiers held at that moment, so a prefix
whose Cmd is let go first would slip past as a plain letter. Let `Closing::repeated_by` compare only the key for a held
repeat. A fresh press still has to be the same chord. A key that cancels the sequence and is passed on needs nothing: it
was aimed at what gets it.

**The pause after the message box empties (fourth pull request).** `ask_ready` in
`crates/gui/farhelm-gui/src/direct_agent/view.rs` already refuses every answer until `ASK_GUARD` after the moment in
`RenderedAsk::shown`. Start that guard again when the box empties: `RenderedAsk` remembers whether it was last drawn
with a draft (`has_draft`), and `ask_bar` replaces the `shown` cell when a draw finds the draft gone, before it asks
`when_shown` to fill an empty cell. GPUI draws a changed window before it handles the next key, so this one place sees
every way the box can empty. Don't call `disarm`, which also forgets which options have been seen. `submit`, `ask_key`,
the arrow hook, clicks and the bar's look all go through `ask_ready` and need no change.

New state: one yes-or-no per drawn request, in memory. Nothing is stored.

Out of scope: the forms an agent can ask in the chat view (R-YC4WY), which have their own guard; a key's second fresh
tap reaching an agent, which the maintainer accepts; and Escape tapped twice at the end of a sequence.

## Pull requests

Each pull request also carries its finding's ledger entry and queue removal, as
`review_feedback_queue/.agents/execute-outcomes.md` describes.

1. `plan/held-keys-stay-put/01-held-key-origin`: `fix(gui): keep a held key's repeats where it was pressed`
   - Finding: `held-enter-on-session-row-types-into-agent.md`.
   - Adds the held-key memory and the check in the interceptor.
   - Rules: R-TJPYT, R-DYCFS and R-Y35VV.
   - Tests, beside the existing ones in `focus_tests.rs` (`open_recording_terminal`, `held`) and `actions_tests.rs`: a
     held Enter on a session row sends the opened terminal nothing, and a fresh Enter afterwards arrives; a held Tab
     that walks into a terminal types nothing there, and one that walks into a chat view's message box stops there; a
     held letter, Backspace and Space first pressed elsewhere never reach a text field; a held Tab still walks through a
     dialog's fields and a held arrow through a menu; `a_held_number_key_acts_once_and_held_terminal_chords_repeat`
     still passes. That test never moves focus, so add one in `terminal/set/tests.rs` where a held tab chord moves focus
     from one shell tab to the next and keeps repeating. In `direct_agent/tests.rs`: Enter held on a session row neither
     sends a kept draft nor answers a waiting request.
   - Changelog fragment: `fixed`, worded for session rows and buttons that disappear, in terminals and chat views, since
     this change fixes them all.
2. `plan/held-keys-stay-put/02-vanishing-control`: `test(gui): prove a vanishing control's held key goes nowhere`
   - Finding: `held-enter-on-vanishing-control-types-into-agent.md`.
   - Adds the tests and states the behavior in the rule. The code came with the first pull request; use type `fix` and
     add a fragment instead if a route needed more code.
   - Rules: R-S0XCJ.
   - Tests: with a recording terminal as home, press Enter on a control that removes itself (the sidebar filter's Clear,
     a notice's Dismiss and an approval card's answer) and hold it: nothing arrives. Then a fresh Enter arrives at once.
     Run the first case for a control taken away by a pushed update too. In a directly integrated agent's session, a
     shell tab exits under a held letter and under a held Backspace: the message box's draft is unchanged.
3. `plan/held-keys-stay-put/03-sequence-end-key`: `fix(gui): stop a held key after it ends a launch sequence`
   - Finding: `held-sequence-end-key-reaches-agent.md`.
   - Arms the existing guard for the three keys that end a sequence, and lets it match a held repeat by its key alone.
   - Rules: R-22S0V.
   - Tests in `templates/armed_tests.rs`: for Enter on an empty sequence, Escape and a second prefix (also with its
     modifier let go while the letter stays down), the held repeats reach neither the terminal nor an open New session,
     and a fresh press of the same key does; a held non-sequence key that cancels still reaches its target.
   - Changelog fragment: `fixed`.
4. `plan/held-keys-stay-put/04-answer-key-pause`: `fix(gui): pause a request's answers when the message box empties`
   - Finding: `second-enter-after-send-approves-request.md`.
   - Starts the request's existing guard again when the draft goes.
   - Rules: R-N40W8, R-K1HWE and R-6V6DF.
   - Tests in `direct_agent/tests.rs`: send with Enter and press Enter again inside the pause (no answer goes out), then
     after it (one does); the same for a slash command, Ctrl+C and removing the last attachment; a click and Alt with a
     digit answer nothing inside the pause and answer after it; Alt with a digit still answers past a draft that stays;
     the bar is dimmed during the pause and nothing moves; typing during it reaches the message box. In
     `a_held_key_never_answers_across_a_click_and_a_fresh_press_does`, let the pause pass before the repeats, so that
     the test still proves the held flag and not the pause.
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

- R-WDPFA, `crates/gui/farhelm-gui/src/focus/INTERNALS.md`: a key press is recorded before anything acts on it.
- R-B6QNX, same file, and R-REG31, `CONTRACT/keyboard-focus.md`: Escape's half-second guard after a close is unchanged.
- R-QG05J, `crates/gui/farhelm-gui/src/focus/INTERNALS.md`: repeats of once-per-press shortcuts are dropped.
- R-9ZHBH, R-ZTWH0, R-08A13, R-17VXP and R-7H6BW, `crates/gui/farhelm-gui/src/focus/CONTRACT.md`: one interceptor, the
  key capture first, one list of once-per-press actions, and what `key_held` says.
- R-J71VR, same file: only the focus coordinator moves focus.
- R-9K1CK, `CONTRACT/keyboard-focus.md`: a held Enter never answers or confirms, and a fresh Enter goes to the new
  focus.
- R-QTNR6, R-CAC7H, R-G9FHQ and R-W4PPP, same file: home never takes focus from a control, choosing a session focuses
  its terminal, keys typed early apply in order, and scrollable regions scroll by keyboard.
- R-T9ZRX and R-R870F, `CONTRACT/terminal-tabs.md`: the tab chords repeat while held and never reach a program.
- R-6VHWT, `CONTRACT/voice-dictation.md`: dictation's keys and their repeats behave as before.
- R-APRGK and R-GSGD4, `CONTRACT/templates-quick-launch.md`: what cancels a sequence, which keys pass on, and the naming
  dialog.
- R-RQRZR, R-VWH4W and R-S4VRW, `crates/gui/farhelm-gui/src/templates/INTERNALS.md`: how the armed sequence takes and
  passes keys.
- R-YC4WY and R-ATSYP, `CONTRACT/direct-agents.md`: forms keep their own guard, and Escape and Ctrl+C act once per
  press.
- R-WSGMQ, `CONTRACT/agent-cli-approvals.md`: the ask bar takes no answer while an approval card waits.
- R-P8XKC, `crates/gui/farhelm-gui/src/direct_agent/CONTRACT.md`: what Enter does in the message box.
- R-DBDAA, `crates/gui/farhelm-gui/src/direct_agent/INTERNALS.md`: what Escape and Ctrl+C do in the message box.
- R-TS3VJ, `crates/gui/farhelm-gui/src/prompt/CONTRACT.md`: shown, not merely drawn.
- R-8MRC4, `crates/gui/INTERNALS.md`: GUI crates never sleep or read the system clock.

### Must change

Add each pull request's new tests to `enforced_by` of the rules it changes.

- R-TJPYT, `crates/gui/farhelm-gui/src/focus/INTERNALS.md`, pull request 1, follows from the settled decision.
  - Current summary: "A held key's repeat never crosses a focus handoff; a fresh press or a click ends the guard."
  - New summary: "A held key counts only where it was first pressed: once focus has moved, its repeats do nothing until
    a fresh press or a click, except for keys that walk through controls and shortcuts that repeat across tabs
    (detail)."
  - Current detail, first sentence: "Beyond R-9K1CK (a held or composing Enter never answers or confirms): for Enter and
    every other key the coordinator keeps a held repeat from crossing the focus handoff (the answering Enter's
    auto-repeat must not submit a terminal's draft), including a held Tab when a caret menu closes. Any other fresh key
    press or a click ends the guard."
  - Add after it: "The same holds for any other move of focus while the key is down: a session chosen from its row, a
    pressed control that goes away, a shell tab that exits. Only Tab, the arrows, Page Up, Page Down, Home and End, with
    or without modifiers, keep repeating after such a move, because moving on is what they were pressed for. They stop
    too when focus is now in a terminal or in a text field of a directly integrated agent's surface, where they mean
    something else. A tab shortcut that is meant to repeat across tabs still does."
- R-DYCFS, same file, pull request 1, follows from the settled decision and R-T9ZRX. It records where the new check runs
  and changes no obligation.
  - Current summary: "For keys left by focus guards, capture and dictation, the interceptor matches physical-key rows
    before any binding or listener and stops the key."
  - New summary: "For keys left by the after-close guards, capture and dictation, the interceptor matches physical-key
    rows before any binding or listener and stops the key; R-TJPYT's check for a key first pressed elsewhere comes after
    the rows."
  - Current detail, in part: "For keys left by focus guards, capture and dictation,"
  - New detail, in part: "For keys left by the after-close guards, capture and dictation,"
  - Add after that sentence: "The check that drops the repeats of a key first pressed elsewhere (R-TJPYT) comes after
    the rows, so a chord that repeats across tabs (R-T9ZRX) keeps repeating."
- R-Y35VV, `CONTRACT/keyboard-focus.md`, pull request 1, follows from the settled decision.
  - Current summary, in part: "except the configured voice shortcut, the key that cancels a held recording and its
    repeats (R-6VHWT), and plain Escape during active dictation."
  - New summary, in part: "except the configured voice shortcut, the key that cancels a held recording and its repeats
    (R-6VHWT), plain Escape during active dictation, and the repeats of a key first pressed elsewhere (detail)."
  - Add to the detail, after "Normally the press goes to the terminal's program.": "If focus moves into a terminal or a
    directly integrated agent's prompt editor while a key is down, by any route but a click, that key's repeats never
    reach it, whatever the key. A fresh press counts at once, and a click ends the guard (R-TJPYT)."
- R-S0XCJ, `CONTRACT/keyboard-focus.md`, pull request 2, confirmed by the maintainer: `TRIAGE_OUTCOMES.md`,
  `held-enter-on-vanishing-control-types-into-agent.md` ("Rules to change: R-S0XCJ").
  - Current text: "Accepted gap: because focus returns home on its own, a key can occasionally land in a terminal
    unexpectedly. That is accepted in exchange for never having to click back into the terminal. A short delay before
    the terminal takes focus back is a possible later mitigation, not a rule."
  - New text: "Accepted gap: because focus returns home on its own, a key the user presses then can occasionally land in
    a terminal unexpectedly. That is accepted in exchange for never having to click back into the terminal. It covers
    new presses only, which count at once: unless the user clicks in between, the repeats of a key held since before
    focus went home reach neither a terminal nor a directly integrated agent's prompt editor (R-Y35VV). A short delay
    before the terminal takes focus back is a possible later mitigation, not a rule."
  - The summary stays true and is kept.
- R-22S0V, `CONTRACT/templates-quick-launch.md`, pull request 3, follows from the settled decision.
  - Current summary: "Repeated held keys add nothing to a sequence and never launch again." There is no detail text.
  - New summary: "Repeated held keys add nothing to a sequence and never launch again, and the key that ends a sequence
    does nothing more until it is pressed again (exceptions in detail)."
  - New detail: "The Enter, Escape or second prefix that ends a sequence goes nowhere while it stays down, whatever has
    focus afterwards and even if its modifiers come up first. A new press counts at once, and a click ends the guard
    (R-TJPYT). A key that cancels a sequence and passes on (R-APRGK) keeps its repeats where it went."
- R-N40W8, `CONTRACT/direct-agents.md`, pull request 4, confirmed by the maintainer: `TRIAGE_OUTCOMES.md`,
  `second-enter-after-send-approves-request.md` ("Rules to change: R-N40W8"). The summary, which leaves the guard's
  restarts to the detail, is kept.
  - Current detail: "The guard also starts again when the request is presented on a new connection or a new request,
    changed action, changed details or changed or reordered answers appear."
  - New detail, added after it: "A permission request's guard starts again when the prompt editor empties too, however
    it does, so a quick second Enter after sending a message doesn't approve what the message was about. What the user
    types meanwhile goes to the editor."
  - Current detail, the next sentence: "An unchanged uncovered redraw in an active window leaves the guard alone."
  - New: "Otherwise an unchanged uncovered redraw in an active window leaves the guard alone."
- R-K1HWE, `crates/gui/farhelm-gui/src/direct_agent/INTERNALS.md`, pull request 4, follows from the settled decision.
  The summary is kept.
  - Current detail, in part: "Identical uncovered redraws in an active window keep the guard."
  - New detail: "Identical uncovered redraws in an active window keep the guard, unless the draft is gone since the last
    one: that restarts it, but keeps what the user has already seen of the options. Comparing draws sees every way the
    editor empties, because GPUI draws a changed window before it handles the next key."
  - Current detail, in part: "so a key held since before the click would otherwise answer, or walk the highlighted
    answer to another option, on its next repeat."
  - New detail: "so a key held since before the click would otherwise answer, or walk the highlighted answer to another
    option, as soon as the guard is over."
  - Current detail, about forms: "The guard starts over after everything that restarts a permission's, after a reconnect
    that shows the form again,"
  - New detail: "The guard starts over after everything that restarts a permission's but the editor emptying, after a
    reconnect that shows the form again,"
- R-6V6DF, `CONTRACT/keyboard-focus.md`, pull request 4, follows from the settled decision
  (`second-enter-after-send-approves-request.md`).
  - Current summary: "After the user dismisses, answers or submits something, a fresh press or click is ordinary input,
    subject to R-9K1CK and R-REG31."
  - New summary: "After the user dismisses, answers or submits something, a fresh press or click is ordinary input,
    subject to R-9K1CK, R-REG31 and the pause before a permission request takes an answer (R-N40W8)."
  - Add to the detail: "Right after a message is sent, a press or click doesn't answer a waiting permission request
    (R-N40W8). Keys still go to the prompt editor."
  - The plan `questions-need-a-fresh-click.md` adds the later clicks of a double-click to the same sentence. Whichever
    lands second keeps both exceptions.

### Concern answers

- R-3BX7G (supervisor wire): no. Only when the GUI sends an existing message changes, never its content.
- R-6D400 (terminal and agent host wire): no.
- R-RDJKN (release site and web): no.
- R-ZM4W8 (persisted state): no. The new state lives in memory while a key is down or a request is drawn.
- R-QMPWJ (running sessions): no.
- R-C5698 (installer and updater layout): no.
- What an older or newer component sees: no.
- What survives a restart: no.
- Installer, updater, bundle or release site layout: no.
- The command line agents are taught, or what an agent sees in its terminal: yes, in a narrow sense. A terminal's
  program no longer receives repeats of a key first pressed elsewhere. Contract: `CONTRACT/keyboard-focus.md` (R-S0XCJ,
  R-Y35VV). No command, flag or output changes.
- An outbound connection, credential flow, trust decision or destructive action: yes for the trust decision. Answering a
  permission request gets stricter, never looser. Contract: `CONTRACT/direct-agents.md` (R-N40W8).
- A per-harness or per-provider branch: no.

### Routing

```sh
scripts/spec-for crates/gui/farhelm-gui/src/focus.rs crates/gui/farhelm-gui/src/actions.rs crates/gui/farhelm-gui/src/templates/armed.rs crates/gui/farhelm-gui/src/direct_agent/view.rs
scripts/spec-for --part keyboard-focus
scripts/spec-for --part direct-agents
scripts/spec-for --part templates-quick-launch
```

## Release note

No release note needed.
