# Menus, marked sessions and Replace with…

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
`cargo xtask records path plan/menus-act-on-what-you-chose` prints, once you hold the plan's claim. Invoke the
`agent-resumeable` skill with that file's path. If the log exists, read it and resume where it left off, checking it
against the version control state and the open `plan/menus-act-on-what-you-chose/` pull requests. If it does not exist,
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

- Status file: `farhelm-plan-menus-act-on-what-you-chose-watchdog.json` in the parent directory of the executing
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

The sidebar's menus, the marked-session actions and "Replace with…" act on what the user picked, or do nothing. A
session's or group's menu closes when its choices change under the pointer
(`row-menu-shift-puts-delete-under-stop-click.md`, `group-menu-shift-puts-ungroup-under-move-down.md`). A bulk action
leaves out a session the user has already unmarked (`bulk-action-hits-session-just-unmarked.md`). "Replace with…" on one
session never opens another session's unfinished form, and that other form is kept
(`replace-with-opens-other-sessions-launch.md`).

Switching to another session also abandons a mouse press on a link or a text selection in a terminal tab, exactly as
switching tabs already does (`trailing-session-switch-keeps-shell-tab-link-press.md`).

## Acceptance criteria

Menus (`row-menu-shift-puts-delete-under-stop-click.md`, `group-menu-shift-puts-ungroup-under-move-down.md`):

- With a live session's menu open, the agent ending by itself closes the menu: its Mark read or Mark unread line goes,
  and Delete would move to where Stop was. A click there never deletes and never opens Delete's question.
- The same holds for any other change of what the menu offers: an item appears or goes, changes its name (Mark read/Mark
  unread, Pin/Unpin, Mute/Unmute), changes the text under its name (such as the reason it is unavailable), or moves.
- With a group's menu open, a change of its items (the group below goes, so Move down goes) closes the menu.
- A change that leaves the items as they are (a new status with the same items, such as a muted session's agent ending,
  another session's update, the row moving in the list, an item becoming unavailable with the same text) leaves the menu
  open, with its focus.
- A menu closed this way closes its submenu too, and focus returns as when the user closes it.

Bulk actions (`bulk-action-hits-session-just-unmarked.md`):

- A session unmarked, or no longer shown, before a press of Stop, Delete or Restart/Replace is handled gets no request,
  no not-started line, and no say in whether a question is asked. The other sessions proceed.
- A press left with no session does nothing.

Replace with… (`replace-with-opens-other-sessions-launch.md`):

- After a refused "Replace with…" on session A, choosing it on session B opens a fresh form for B.
- A's form is still there: "Replace with…" on A brings it back with its draft and error, and so does its notice while
  that is shown. This stays true when B's launch is refused too: both forms can be reached.
- A waiting form comes back only for the same action on the same session. A refused Restart with… on A does not come
  back through Replace with… on A.
- New brings back a refused new launch, as today, and does not open a Replace with form.
- While one launch is being prepared or waits for its reply, a waiting form can be brought back only from its notice,
  and its Launch is unavailable, with a reason, until that launch ends. The busy launch is never replaced, and its own
  refusal still comes back.
- A dismissed Replace with, Restart with or Clone form does not keep quick launches or the Cmd+J list unavailable.

Link presses (`trailing-session-switch-keeps-shell-tab-link-press.md`):

- Press a link in a shell tab, switch sessions with the keyboard, come back and release: nothing opens.
- An abandoned drag selection is not copied. A word already selected by a double-click is still copied, as on a tab
  switch.
- Downloads and saves that had already begun carry on.

## Settled decisions

### Decided by the maintainer

- One answer settled all five, on 2026-12-24, "Ignore stray input everywhere": "Fix all 21 with a handful of small
  shared guards: a press counts only for what it began on, the second half of a double-click never answers a question, a
  menu closes if its items change, and a held key counts only where it was first pressed."
- "As a principle, it is clearly correct. The only reason we would not fix something like this is if the consequences
  are tiny and it's a ton of complexity to actually make it completely correct." Each entry adds: "If this turns out to
  need a lot of complexity for a tiny consequence, block and bring it back."
- Row menu: "Close the menu when its items change", "shared with the next one". Group menu: "The same menu change".
- Bulk: "Use the check other bulk actions already make".
- Replace with: "Bring back a waiting form only for the same session and action".
- Link press: "Treat leaving the session like hiding the tab".
- Adopted on 2026-12-24 beyond the ledger, carried by PR 4: "Keep the unfinished "Replace with…" form. Opening "Replace
  with…" on another session keeps the first session's unfinished form. Without this, the fix throws it away."

### Repository constraints

- An open menu must survive unrelated updates from the helm (R-2805S, and the test
  `an_open_menu_follows_its_button_through_what_the_helm_pushes`).
- A bulk press can lose targets and never gain them (R-G7ACS, R-T6SEX, R-7VQSH).
- Drafts and open forms live in memory and end at a reset of the helm connection (R-J76YW, R-KD04V). Keeping a form does
  not mean storing it.
- After the user has moved on, a late result opens nothing by itself (R-V4P1S, R-1ZYR9, R-JEQ5E).
- Only one launch may be in preparation or waiting for its reply (R-S5F31).
- A double-clicked word is still copied when its gesture is cancelled (R-DVRZ1).
- Test changes follow `.agents/test-authoring.md`.

### The planner's choices

- **"Items change" means the ordered list of each item's id, its label and the text under it.** An unavailable item
  shows its reason there. A longer or shorter reason can take more or fewer lines, which moves every item below it.
  Availability alone and hover help do not count: they move nothing, and an unavailable item ignores a press.
- **The menu closes after the frame that shows the change, not while drawing.** A layer cannot be closed from inside a
  draw. The marked menu already does it this way.
- **New and Clone follow the same rule as Replace with.** The rule text covers all four actions, and one lookup is
  simpler than a special case. Nothing is lost, because waiting forms are now kept. Clone matches on the session it was
  opened from.
- **Several forms can wait, at most one per action and session.** One slot cannot hold A's form while B's is submitted
  and refused. The bound follows from the lookup: the same action on the same session brings the form back instead of
  opening another.
- **One notice per kind, as today.** There are three kinds (not started, may still start, outcome unknown). "Open
  launcher" opens the newest form waiting behind that notice, and the notice goes when none of its kind waits.
  Dismissing it keeps the forms.
- **Only a busy launcher or a waiting New form blocks quick launches and Cmd+J.** Today any waiting form does. Once New
  stops bringing back a Replace with form, a dismissed one would block quick launches with no way for the user to see
  why. This is why R-BSNBS and R-QC80N change.

### Fallbacks

- If matching Clone by session needs more than one added field on its mode, leave New and Clone as they are today
  (bringing back a waiting New or Clone form) and match strictly for Replace with and Restart with only. Record it in
  the decisions, and word R-G2CDR to fit.
- If the group menu turns out not to share the row menu's draw path, give it the same remembered list and the same
  deferred close. Do not build a general mechanism for all menus.
- The group destinations inside a session's "Move to group" submenu can also shift. No finding covers that. Do not fix
  it here; report it as a follow-up.

## Implementation outline

All code is in the desktop app, under `crates/gui/farhelm-gui/src/`. No protocol, helm, supervisor or stored state
changes.

**Menus.** `RowMenu` in `session_list/menu.rs` redraws from the store on every frame, through `contents` for a session
and `group_contents` for a group. Give it the list of ids, labels and descriptions it last drew. When a later draw
produces a different list, return the empty panel, as `contents` already does for a session that is gone, and defer a
close of the menu's layer. The changed frame then has nothing to press, so no handler needs a check of its own.
`SessionList::marks_projected` in `session_list/marking.rs` closes the marked menu with `window.defer` and
`layers::close` in the same way: follow it. The two stay separate because the marked menu compares its marks and the row
menu compares its items. Closing the layer already closes submenus and returns focus (R-DK175); check that focus still
returns after the empty frame.

The items come from the menu's own entries plus `pins::menu_items`, `pins::group_move_items`, `groups::move_menu`,
`mute_item` and `environment_items`. Build the list from the finished entries, not from each source.

**Bulk.** `SessionList::bulk_lifecycle` and `SessionList::bulk_start` in `session_list/bulk.rs` act on the drawn
targets. `confirm_bulk` already keeps only targets that are still marked and still shown, and `marking::admitted` does
the same for the environment actions. Apply that filter at the start of both functions, before any line is written and
before `asks` is computed. Use one shared helper if the types allow it without a new trait.

**Forms.** Today `LaunchSlot` in `launcher/launch.rs` holds one `Held` launcher per app session, whether it is being
prepared, waiting for a reply, or waiting for the user, and `open_waiting` returns it to any of the four entry points in
`launcher/entry.rs` (`open_with`, `open_clone`, `open_replace_with`, `open_restart_with`). Split it:

- `held` keeps only the busy launcher (preparing or awaiting its reply). `Waiting::User` goes, so `busy()` means that a
  launcher is held.
- A list beside it, also per app session, holds the launchers waiting for the user, each with the notice that offers it.
  `come_back` adds to the list instead of holding the slot.
- Each entry point asks the list for its own action and session, read from the draft's `Mode` in `launcher/draft.rs`.
  `ReplaceWith` and `RestartWith` already name their source. `Clone` gains its source.
- `open_launcher_banner` in `main_view.rs`, `withdraw_notices` and the slot's observer consider the list.
- `holding()`, which decides quick launches and Cmd+J, counts a busy launcher or a waiting New form.
- The launcher's `refusal` in `launcher/view.rs` gains the case of another launch being busy. Without it, submitting a
  waiting form would overwrite the held launcher (R-S5F31).

A form whose session has gone stays reachable through its notice, and goes at the next reset if that was dismissed.

**Link presses.** `TerminalSet::show_tab` in `terminal/set.rs` calls `tab_hidden` on the terminal or direct-agent view
it hides. `SessionPane::park` in `session_pane.rs` tells only the direct agent's view. Keep that call, and also tell the
shell terminal that is shown. A terminal agent's session drops its set when left, so it needs nothing.

**Out of scope:** held keys and double-clicks (other plans), the marked menu, saving forms across a reset, and naming
the session in the launch notice.

## Pull requests

1. **`plan/menus-act-on-what-you-chose/01-row-menu`**, `fix(gui): close a session's menu when its items change`
   - Finding: `row-menu-shift-puts-delete-under-stop-click.md`.
   - Adds the remembered list and the deferred close to `RowMenu`, used by session menus.
   - Rule: R-2805S (session menus).
   - Tests in `session_list/menu_tests.rs`: open a live, unmuted session's menu, push the session as exited, and the
     menu is closed; a press where Stop was, on the changed frame or after the close, sends nothing; a muted session's
     menu stays open; focus returns to the row's button; a label change (Mark read) closes it; so does a request on the
     session ending, which shortens the reasons above Stop; a status change with the same items does not.
     `an_open_menu_follows_its_button_through_what_the_helm_pushes` stays as it is. Other tests that hold a menu open
     across an item change are updated only where the new rule contradicts them.
2. **`plan/menus-act-on-what-you-chose/02-group-menu`**, `fix(gui): close a group's menu when its items change`
   - Finding: `group-menu-shift-puts-ungroup-under-move-down.md`.
   - Uses PR 1's mechanism in `group_contents`.
   - Rule: R-2805S (extends the sentence to group menus).
   - Test beside the existing group menu tests: with the menu open, the group below goes; the menu closes, and a press
     where Move down was does not ungroup.
3. **`plan/menus-act-on-what-you-chose/03-bulk-unmarked`**, `fix(gui): leave out sessions unmarked before a bulk action`
   - Finding: `bulk-action-hits-session-just-unmarked.md`.
   - Rules: none change (R-Q4DVY, R-G7ACS and R-T6SEX already fit).
   - Tests using `test_support::click_before_redraw`: in `bulk_tests.rs`, unmark one of two sessions and press Delete
     before the redraw, and only the other is deleted; an unmarked session that would have asked does not cause a
     question. In `bulk_start_tests.rs`, the same for Restart/Replace, with no line on the unmarked row.
4. **`plan/menus-act-on-what-you-chose/04-waiting-forms`**, `fix(gui): keep each session's unfinished replace form`
   - Finding: `replace-with-opens-other-sessions-launch.md`, and the maintainer's addition on keeping the form.
   - Splits the slot and matches waiting forms by action and session.
   - Rules: R-G2CDR, R-BSNBS, R-QC80N.
   - Tests in `launcher/entry_tests.rs`, `replace_with_tests.rs` and `restart_with_tests.rs`: B opens B's form and A's
     returns through A's action and through the notice; both refused, both reachable; a waiting New form is not opened
     by Replace with; a dismissed Replace with form leaves a quick launch available; with B's launch out, A's form
     opened from its notice cannot launch, and B's refusal still comes back; a reset drops all of them.
     `clone_brings_back_a_refused_launch_waiting_behind_its_notice` changes, because its waiting form is a New one.
     `new_waits_for_a_pending_launch_and_then_brings_back_its_refusal` stays.
5. **`plan/menus-act-on-what-you-chose/05-leave-session-press`**,
   `fix(gui): drop a held link press when leaving a session`
   - Finding: `trailing-session-switch-keeps-shell-tab-link-press.md`.
   - Rules: R-DVRZ1, R-CZFGC (the finding is a code fix; the rules name only the tab switch).
   - Tests beside `a_tab_switch_cancels_a_terminal_link_press` and
     `a_tab_switch_copies_a_word_double_clicked_and_still_held` in `terminal/set/tests.rs`: the same two through leaving
     and returning to a direct agent's session with a shell tab shown.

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

- R-KJ5VF (`CONTRACT/global.md`): the same operation on the same target behaves the same from every control.
- R-DK175, R-KR9GC (`CONTRACT/keyboard-focus.md`): a closed menu returns focus; focus stays inside an open one.
- R-V4P1S, R-JEQ5E (`CONTRACT/keyboard-focus.md`): after the user moves on, a refused launch is only a notice.
- R-M37S7 (`CONTRACT/hosts-ui.md`): what already closes the session menus and the marked menu. Unchanged.
- R-G9KB0 (`CONTRACT/helm-connection.md`): an action uses the frame the user was shown.
- R-5NHH8, R-YT23K (`CONTRACT/helm-connection.md`): the accepted sub-second window stays accepted; named guards hold.
- R-DT3YT, R-TS3VJ (`crates/gui/farhelm-gui/src/prompt/CONTRACT.md`): handlers carry what was drawn.
- R-Q4DVY, R-7VQSH, R-T6SEX, R-PTEYX (`CONTRACT/session-list.md`): marks after a batch, accepted rows, changed rows, and
  acting only on marked rows shown now.
- R-MSEN9, R-G7ACS, R-X4PSX (`CONTRACT/destructive-consent.md`): a bulk press can lose targets, never gain them.
- R-5939G (`crates/gui/farhelm-gui/src/session_list/CONTRACT.md`): guards come from the displayed snapshot.
- R-1ZYR9, R-S5F31, R-0762X (`CONTRACT/launcher-flow.md`): a refusal restores the draft; a pending launcher takes no
  second launch and is not replaced by a waiting form; a host change refuses the entry points.
- R-Y78T9 (`CONTRACT/templates-quick-launch.md`): a hidden quick launch consumes the chord without applying it.
- R-680DB (`crates/gui/farhelm-gui/src/templates/INTERNALS.md`): a prepared launcher also waits behind the notice.
- R-VXX1F, R-2PHC8 (`CONTRACT/sessions-lifecycle.md`): what Replace with opens, and its launch button's consent.
- R-J76YW (`crates/gui/farhelm-gui/src/store/CONTRACT.md`) and R-KD04V (`CONTRACT/helm-connection.md`): drafts and menus
  do not survive a reset.
- R-Y6G4A (`CONTRACT/terminal-links.md`): a drag across a link never opens it.

### Must change

- **R-2805S** (`CONTRACT/keyboard-focus.md`), PR 1, widened by PR 2.
  - Current summary: "Nothing closes a dialog, menu, popup list or confirmation it did not open, except when the thing
    it is about is gone, an anchored question's anchor goes, or the connection to the helm resets (Settings Save and
    configuration import exceptions in detail)."
  - Planned summary: "Nothing closes a dialog, menu, popup list or confirmation it did not open, except when the thing
    it is about is gone, a session's or group's sidebar menu would show different items, an anchored question's anchor
    goes, or the connection to the helm resets (Settings Save and configuration import exceptions in detail)." PR 1 says
    "a session's sidebar menu"; PR 2 adds "or group's".
  - Planned detail, after its first paragraph: "The sidebar's menu for a session or group closes when one of its own
    items appears, goes, is renamed, changes places or changes the text under its name, and a press on the changed menu
    does nothing. An item that only becomes available or unavailable does not close it, unless that changes its text: a
    longer or shorter reason moves the items below. Known gap: the destinations in its Move to group submenu can still
    shift while it is open. Why: the user's click could otherwise land on Delete where Stop was."
  - Follows from the settled decision; the ledger names the rule.
- **R-G2CDR** (`CONTRACT/launcher-flow.md`), PR 4.
  - Current summary: "While a notice offering a failed or questioned launch is unopened, New and Clone stay available
    and bring back that waiting launcher with its draft and error instead of a fresh one."
  - Planned summary: "A failed or questioned launch waiting for the user comes back, with its draft and error, through
    its notice or, whenever that action is available, through the same action on the same session (New, Clone, Replace
    with, Restart with); any other action opens a fresh form and keeps the waiting one."
  - Planned detail replaces "While the notice is unopened, New and Clone are not refused: each brings back the waiting
    launcher with its draft and error instead of opening a fresh draft." with "A waiting form does not make any of the
    four actions unavailable: the same action on the same session brings it back; anything else opens a fresh form, and
    every waiting form is kept until it is opened or the connection to the helm resets. While another launch is busy
    (R-S5F31) or a host change is in flight (R-0762X), the four actions are unavailable and only the notice brings a
    form back, which cannot launch until that ends. A notice opens the newest form behind it, and dismissing it keeps
    the forms." The sentence on prepared launchers becomes "A launcher a template prepared out of sight also waits
    behind the notice, as a New form (R-680DB). R-BSNBS says when the Cmd+J list stays closed." The title loses "through
    New and Clone". The why becomes "a fresh draft for the same session and action would hide the error the user has not
    seen, and another session's form could replace the wrong session."
  - Follows from the settled decision (the ledger names the rule) and from the maintainer's addition of 2026-12-24.
- **R-BSNBS** (`crates/gui/farhelm-gui/src/templates/INTERNALS.md`), PR 4.
  - Current summary: "The Cmd+J list does not open while the launcher slot holds an unseen launcher (preparing, awaiting
    a reply, refused behind its notice) or during a host change in flight."
  - Planned summary: "The Cmd+J list does not open while an unseen launcher is preparing or awaiting a reply, while a
    New form waits for the user (refused, questioned or prepared by a template, whether or not its notice still shows),
    or during a host change in flight." The detail says the same and adds: "A waiting Clone, Replace with or Restart
    with form does not hold it, since New does not bring that form back."
  - Follows from the settled decision: a module rule that would otherwise block quick launches for good.
- **R-QC80N** (`crates/gui/farhelm-gui/src/templates/INTERNALS.md`), PR 4.
  - Current detail: "no quick launch being prepared, no launch pending, no refused launch waiting behind its notice, no
    host change in flight."
  - Planned detail: "no quick launch being prepared, no launch pending, no New form waiting for the user (R-BSNBS), no
    host change in flight." The summary stays.
  - Follows from the settled decision, as R-BSNBS does.
- **R-DVRZ1** (`crates/gui/farhelm-gui/src/terminal/INTERNALS.md`), PR 5.
  - Planned summary: "any other mouse press or non-left release anywhere in the window, or hiding the tab, cancels"
    becomes "any other mouse press or non-left release anywhere in the window, hiding the tab, or leaving its session
    while its terminals stay parked, cancels".
  - Current detail: "Switching away from a main terminal or shell tab (`AttachedTerminal::tab_hidden`) cancels the same
    gesture state."
  - Planned detail: "Switching away from a main terminal or shell tab, or from its session while its set stays parked
    (`AttachedTerminal::tab_hidden`), cancels the same gesture state."
  - Follows from the settled decision.
- **R-CZFGC** (`crates/gui/farhelm-gui/src/direct_agent/CONTRACT.md`), PR 5.
  - Current detail: "its shell tabs stay attached, and a download, a Cmd-click save that then opens the file, or a
    contents copy that then writes the clipboard finishes rather than being cut off by the switch."
  - Planned: adds after it "A mouse press still held on a shell tab's link or text selection is the exception: it is
    abandoned, as on a tab switch (R-DVRZ1)." The summary stays.
  - Follows from the settled decision ("Treat leaving the session like hiding the tab").

Each rule's `enforced_by` list gains the PR's new tests. R-G2CDR's list keeps `clone_brings_back_…` only if that test
keeps its name.

### Concern answers

- R-3BX7G (supervisor wire): no. Only the desktop app changes.
- R-6D400 (terminal and agent host wire): no.
- R-RDJKN (release site and web): no.
- R-ZM4W8 (persisted state): no. Waiting forms are in memory only.
- R-QMPWJ (running sessions): no. Requests and their contents are unchanged.
- R-C5698 (installer and updater layout): no.
- What an older or newer component sees: no.
- What survives a restart: no.
- Installer, updater, bundle or release site: no.
- Commands agents are taught, or what an agent sees: no.
- Outbound connection, credential, trust decision or destructive action: yes. Stop, Delete, Restart and Replace reach
  fewer sessions than before, never more. Contract: `CONTRACT/destructive-consent.md`.
- A branch per harness or provider outside its place: no.

### Routing

- `scripts/spec-for crates/gui/farhelm-gui/src/session_list/menu.rs crates/gui/farhelm-gui/src/session_list/pins.rs crates/gui/farhelm-gui/src/session_list/bulk.rs crates/gui/farhelm-gui/src/session_list/marking.rs crates/gui/farhelm-gui/src/launcher/entry.rs crates/gui/farhelm-gui/src/launcher/launch.rs crates/gui/farhelm-gui/src/launcher/draft.rs crates/gui/farhelm-gui/src/main_view.rs crates/gui/farhelm-gui/src/templates/INTERNALS.md crates/gui/farhelm-gui/src/session_pane.rs crates/gui/farhelm-gui/src/terminal/set.rs`
- `scripts/spec-for --part keyboard-focus`
- `scripts/spec-for --part session-list`
- `scripts/spec-for --part launcher-flow`
- `scripts/spec-for --part sessions-lifecycle`
- `scripts/spec-for --part terminal-links`
- `scripts/spec-for --part templates-quick-launch`
- `scripts/spec-for --part destructive-consent`

## Release note

No release note needed.
