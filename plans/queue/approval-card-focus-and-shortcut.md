# Work through approval cards from the keyboard, and never land on a destructive answer when one closes

This is a goal file for one unattended run that builds the work as a stack of three draft PRs. You, the executing agent,
have none of the planning conversation, so everything you need is here or in a file this one names. All project paths
are relative to the root of the checkout the executing session runs in.

NOTE: This plan changes rules of the module spec tree. The changes it is allowed to make are listed under "Spec
compliance" near the end. Read that section before you design anything, not after.

## Goal

A keyboard user can reach a waiting approval card from anywhere in the window with one shortcut, work through all the
waiting cards without losing their place, and leave with Escape. When a card goes away over an open dialog, the keyboard
never ends up on a destructive answer. Two small wording and staleness defects on the cards go away in the same stack.

In product terms:

1. **Restart cards stop promising a resume that may not happen.** When an agent's Restart can fall back to a new
   conversation, the card's heading and its entry in the waiting list say so.
2. **Add host refusals go away when they stop being true.** "Another dialog is open" clears when that dialog closes.
   "Wait for the current host change" clears when the change ends, including when it fails.
3. **A closing card never drops the keyboard on a destructive button.** Focus returns to the control the user had in the
   dialog, or to its safe answer.
4. **Approvals can be worked from the keyboard.** One shortcut reaches the waiting card from a terminal, a dialog or
   anywhere else, focus carries on to the next waiting card, Tab stays in the cards while they are over a dialog, and
   Escape goes back without answering.

### Acceptance criteria

- A Restart card for a launch that can start fresh, and its waiting-list entry, read "Restart a session, resuming if a
  conversation was saved". With no launch details they read "Restart a session". A launch that can only resume keeps
  "Restart a session, resuming its conversation".
- The two Add host refusal lines disappear by themselves once their cause ends, and a later dialog or host change does
  not bring them back.
- When a focused control on a card disappears over an open dialog or menu and no other request waits, focus goes to the
  control the user had there, or to Cancel or another control that is not destructive if theirs is gone or destructive.
  The same holds when a warning or dialog opened from a card closes after that card has gone. This is tested against a
  real destructive confirmation dialog.
- If the dialog closes first, focus stays on the card, and later goes to the next open dialog, or home.
- Shift+Cmd+A on a Mac and Ctrl+Shift+A on Linux move the keyboard to the open card's Copy ID from a terminal, a prompt
  editor and an open dialog. The dialog stays open and its draft is kept. The shortcut does nothing when no card waits,
  while an input method is composing in whichever terminal or text field has focus, or while a raised SSH tunnel warning
  is open.
- When a card that holds keyboard focus closes, another request waits and the user's last press was a key, focus moves
  to the new card's Copy ID, also over an open dialog or menu. A mouse answer or a newly arriving request never moves
  the keyboard to a card.
- Tab and Shift+Tab stay in the cards while focus is on one over a dialog. Escape returns to where the user came from,
  or to a safe control or home when that is gone or destructive. It answers nothing and closes nothing.
- The shortcut is shown on the card and in Keyboard shortcuts.
- Every `### Must change` entry below is made in the PR it is assigned to, and the covered TODO entries and review-queue
  items are gone.

## The checkout

This goal runs inside a checkout of the GitHub repository `scode/farhelm`. The checkout is the nearest Git worktree or
jj workspace containing the session's working directory (a `.git` file counts as well as a `.git` directory); never try
an enclosing checkout after the nearest one fails. Your first action is to confirm that one of its remotes points at
that repository, compared as host, owner and name, over SSH or HTTPS, with or without `.git`. If none does, stop before
the resume protocol, write nothing (a log created from the wrong place would make the next run resume), and report that
the goal has to be started from a checkout of the project.

## Governing files

You run this plan as an executor of the planning system. `plans/AGENTS.md`, "Executor", lists what you read before you
start, and `plans/.agents/executing.md`, "Executing one plan", has the steps for claiming, setting up the base, pushing,
blocking, delivering and closing. Those files win over this one on procedure. This file says what to build.

A `## Decisions` section, if the plan has one, is part of the goal, and an entry there wins over anything in this file
it contradicts.

## Resume protocol

The working log is this plan's record, `plan/approval-card-focus-and-shortcut`. After you hold the claim, run
`cargo xtask records path plan/approval-card-focus-and-shortcut`; `log.md` in the directory it prints is the log, and
`notes/` beside it holds what earlier holders left (`plans/.agents/outside-files.md`, "Files outside the repository").
Never create a log beside the checkout.

Right after the checkout check and the claim, invoke the `agent-resumeable` skill with the path of that `log.md`:

- If the log exists, read all of it and resume where the previous session left off instead of starting over. Check what
  it says against reality first: VCS state and the open `plan/approval-card-focus-and-shortcut/*` PRs. GitHub is
  authoritative for what was pushed.
- If it does not exist, this is a fresh start.

Push the record when `plans/.agents/outside-files.md`, "When records are pushed", says to.

## Execution mode: no-workhorse

The maintainer chose no-workhorse mode for this plan. Do not send any unit of your own decomposition to a weaker model
or a lower effort than your own. Do not invoke, load or follow `scode-galaxy-brain` or `scode-model-routing` at any
point. If `scode-galaxy-brain` is already active in the session, this choice is the maintainer's instruction to stop it.

Sub-agents at your own model and effort are fine, and worth considering when they are likely to finish the work sooner
without costing quality. Whether to use them is your call. Concurrent agents that might conflict can work in separate
worktrees or jj workspaces whose results you merge back. You own the stack and every PR.

These sub-agents are required by `plans/AGENTS.md`, "Sub-agents this file requires", and are exempt from the restriction
above:

- the resume check;
- the cold read of a Blocked question, and the cold read of the report;
- the spec-compliance review;
- the final user-facing text review, on the model that `.agents/user-facing-text-review.md` fixes, never another one.

The review gate runs at the model and effort demanded under "Review gate". Scope reassessment runs at your own model and
effort. Launch a sub-agent natively where its model is available that way, and through the `scode-harness-shellout`
skill otherwise.

## Resource watchdog

Start this right after the resume protocol and before the first delegation, and keep it running until the plan closes.
It is mandatory. Unattended runs fan out worktrees and builds, and a full disk or an OOM kill ends a run with no signal
beyond a dead process.

Use the watchdog bundled with the `scode-build-goal` skill: `scripts/watchdog` next to that skill's `SKILL.md`, resolved
at run time with symlinks followed. Its module docs describe each subcommand. Do not write a watchdog of your own.

- **What it watches.** The status file is `farhelm-plan-approval-card-focus-and-shortcut-watchdog.json` in the parent
  directory of the executing checkout, derived the way that skill's "Placing the files" section derives it. It is never
  in the record's directory. Pass each of these to `sample` as its own `--path`: the root of the executing checkout, the
  home directory, the system temp directory, the directory holding the status file, your scratch directory, and any
  worktree or build directory you later create on another filesystem (restart the sampler with it added). Sample every
  60 seconds, with the script's default alert levels.
- **Claude Code.** Run `watchdog observe --status <file>` under the Monitor tool and
  `watchdog sample --status <file> --path <dir>...` under a second Monitor, both at the maximum timeout. Every line
  either prints is a notification. The observer reports `STALE` once the status file is two sample intervals old.
  Whenever one is re-armed or restarted, stop the other and arm both again, observer first, then run `check`. An expiry
  notice is routine; a monitor exit is a monitoring failure.
- **Codex.** Arm `watchdog observe --status <file> --exit-on-event` first and then the sampler, as two separate runs
  through the `skillette-codex-wake-on-exit` mechanism (load the `skillette` skill and follow that entry), then run
  `check` and keep working. The sampler never exits on purpose, so its run wakes you only if it dies. The observer exits
  with status 10 on the first new event or on a heartbeat going stale. On that callback, acknowledge it and arm a fresh
  observer. After a `STALE`, also stop the hung sampler with `wake-on-exit stop`, act on any alert in that run's
  `stdout.log`, and arm a new one. Then run `check` and act. Stop only this session's own runs, through their handles. A
  `codex exec` session has no connected client to wake, so it uses the fallback.
- **Fallback.** When the harness has neither mechanism, or the mechanism fails verification, say so in the log, run the
  sampler as a plain background process, and rely on `check` before launches and at boundaries. Do not poll the status
  file on a timer, do not lengthen the interval, and do not count a process-exit notification as delivering alerts from
  a sampler that is still running. Without `deno` there is no watchdog, which counts as a dead monitor: launches pause
  until it is installed.
- **Verification.** In each session, before the real monitors, prove the mechanism on throwaway status files in your
  scratch directory with `--interval 5`, run the same way as the real ones. A sampler with `--synthetic-alert` delivers
  an `ALERT`. A sampler killed through the `pid` in its status file is reported as an exit. A sampler with
  `--stall-after 2`, watched by its own observer armed first, produces `STALE` within two sample intervals of the sample
  it missed. Stop the throwaway runs afterwards.
- **Acting on it.** A shortage (an `ALERT` or `WORSE` line, or `check` reporting a resource short) is an instruction to
  act: stop launching new work, remove finished worktrees and build caches this run owns, wait for or kill the job most
  likely responsible, and resume launches only once `check` passes. If nothing the run owns can free enough, log the
  shortage as a blocker and keep launches paused; `plans/.agents/executing.md`, "Executing one plan", says what to do
  with the claim when a disk alert cannot be cleared. A monitoring failure (`STALE`, `ERROR`, a monitor exit, or `check`
  failing on heartbeat age or an unreadable source) also pauses launches until monitoring is restored and `check`
  passes. Stop a hung sampler before starting another, so two never write the same status file. A sampler that dies
  again before writing a sample, or a source still unreadable after a restart, is logged as a blocker and not retried
  before the next natural boundary. `RECOVERED` and `FRESH` need nothing beyond a `check`. Run
  `watchdog check --status <file>` before every new workload and at natural boundaries (a sub-agent returning, a PR
  finished, a handoff).
- **Lifecycle.** Record the monitor handles, the status file, the watched paths and the delivery mechanism in the log,
  and carry the watchdog's state in every handoff note. If the heartbeat is still fresh when a session starts, an
  earlier session's monitors are still running: stop them through the recorded handles where that works, otherwise kill
  the `pid` the status file names, before starting your own. Ignore callbacks from runs this session did not arm. A
  resumed session runs `check` before its first launch, because the sampler does not repeat an alert it already
  delivered. Stop your monitors when the plan closes.

## Where the requirements come from

Four sources, kept apart so that you and a reviewer can challenge the planner's interpretation instead of only checking
compliance with it. When they conflict, the maintainer's decisions win over the TODO text, and both win over the
planner's choices.

### The TODO entries this plan covers, verbatim

> - **Return keyboard focus safely to the underlying dialog when a focused approval card disappears.** Plan this after
>   `screen-readers-reach-controls` lands. Whenever a focused control on an approval card disappears over an open dialog
>   — whether focus arrived via a screen reader or a future keyboard shortcut, and whether the user answered the card,
>   the request expired, or another request replaced it — return keyboard focus to the dialog's prior control (or its
>   safe default answer if that control is gone or destructive) instead of falling back to whichever button sits closest
>   on screen. Handle the underlying dialog closing first cleanly, and test all four cases against a real destructive
>   confirmation dialog. From plan `card-presses-hit-their-target`.

> - **Keep keyboard focus across waiting approval cards and add a global shortcut to reach them.** When working on an
>   approval card from the keyboard and it closes while another waiting request opens in its place, keep keyboard focus
>   on a harmless control on the new card (such as Copy ID or a focusable card heading where Enter approves nothing)
>   instead of dropping focus back into the terminal or a shell tab; never steal focus from someone typing in a terminal
>   or answering with the mouse, and return focus once the queue is empty. In the same follow-up, add a dedicated
>   window-wide keyboard shortcut that focuses the waiting approval card on that harmless control from anywhere in the
>   window — including a terminal or an open dialog — without closing the dialog or losing drafts
>   (`review_feedback_queue/no-shortcut-reaches-approval-cards.md`). Show the shortcut on the card and in Keyboard
>   shortcuts, keep Tab and Shift+Tab navigating inside the card while focused over a dialog, let Escape return focus to
>   where you came from without answering, and protect any SSH tunnel consent warning raised above the cards so the
>   shortcut cannot activate controls behind it. Confirm the cross-platform key chord during planning. From plan
>   `approval-cards-tell-everything`.

> - **Fix the Restart approval heading for fresh-start sessions and auto-clear stale Add host refusal lines.** Update
>   the Restart approval card heading and its label in the waiting-requests list whenever a fresh conversation is
>   possible (such as Claude sessions) so it does not unconditionally promise to resume while the details below warn it
>   may start a new conversation. In the same small follow-up, automatically clear stale Add host refusal lines ("close
>   the other dialog first" and "wait for the host change to finish") as soon as the blocking dialog closes or the host
>   change ends, matching how the tunnel warning line clears
>   (`review_feedback_queue/add-host-refusal-line-stays-stale.md`). From plan `approval-cards-tell-everything`.

The plan `screen-readers-reach-controls`, which the first entry waits for, has landed.

### What the maintainer decided

Do not reverse these. A change to one of them is a block.

1. **The shortcut is Shift+Cmd+A on a Mac and Ctrl+Shift+A on Linux.** It lands on Copy ID, so a stray Enter approves
   nothing. The maintainer was told before choosing that the chord can no longer be used for voice dictation: a stored
   voice shortcut equal to it goes back to Right Option, and an exported configuration that contains it is refused on
   import. They were also told that macOS has a Services shortcut of its own on Shift+Cmd+A.
2. **When a focused card closes over an open dialog or menu and another request waits, focus stays on the next waiting
   card**, on its Copy ID, and Escape returns to the dialog or menu. This settles a disagreement between the first two
   TODO entries, and overrides the first one's words "or another request replaced it". The safe return to the dialog
   applies once no request waits, or on Escape.
3. **The spec updates that follow from this plan are authorized**, so every entry under `### Must change` is covered. A
   rule change that is not listed there and needs the maintainer is not covered.
4. **The review gate is Opus at high effort**, and the plan runs in no-workhorse mode.
5. **The work needs no release note**, meaning no highlight. Each PR still carries the changelog fragment that
   `AGENTS.md`, "Changelog fragments", asks for.

### Constraints from the repository

The module spec tree is authoritative. The rules that bind this work are under `### Must honor`. These matter most to
the design:

- Only the focus coordinator (`crates/gui/farhelm-gui/src/focus.rs`) moves focus, and area code never defers a focus
  move (`R-J71VR`, `R-MGT79`). Elements track focus only through `focus::track` (`R-GTEKC`).
- Requests that arrive never take focus (`R-GF2M4`).
- When a control inside a dialog disappears, focus moves to the closest one there. That stays as it is (`R-KR9GC`).
- The raised SSH tunnel warning is protected from everything behind it (`R-4PRNS`, `R-1Q5TH`).
- Agent behavior is asked through `AgentKind`, never by comparing agents in shared code (`AGENTS.md`, "Code rules";
  `R-48XTJ`).

### What the planner chose

These are implementation choices and small defaults, not maintainer decisions. The design below is made of them. You may
replace one with something simpler when the goal, the decisions and the specs still hold; log that as a DECISION.

- With no dialog open, focus moves on to the next waiting card however the last one closed (answered, expired or
  withdrawn). The TODO entry says so without distinguishing them.
- Answering with the mouse never moves the keyboard to the next card, even if a card had keyboard focus.
- The safe return covers open menus and questions beside a control as well as dialogs.
- The shortcut lands on the existing Copy ID, not on a new focusable heading.
- The shortcut is taken from terminal programs even when nothing waits, as Farhelm's other shortcuts are.
- Danger menu items count as destructive for the return, like danger buttons.
- With no dialog or menu open, the return skips a destructive page control too, and focus goes home instead. A user who
  came from the session header's Delete, or from the confirming answer of the interrupted card's Replace question,
  therefore does not get that button back. This keeps the authorized promise that focus leaving the cards never lands on
  a destructive control.
- When a warning or dialog opened from a card closes after that card has gone, focus returns safely and does not move on
  to the next waiting card, because it was not on a card.
- The Restart wording. The final user-facing text review can still adjust it.
- Three PRs.

## Implementation outline

Paths without a directory are under `crates/gui/farhelm-gui/src/`. There is no protocol, schema or cross-process change.
The risk is in the window's shared keyboard-focus code, where a mistake can put the keyboard on a destructive answer.

The work extends what exists: the refusal-line lifetimes in `approvals/region.rs`, Copy ID's focus handle on the open
card, the coordinator's recovery and Tab walk in `focus.rs`, the layer stack in `layers.rs`, and the shortcut tables in
`actions.rs`. It adds no registry, no subsystem and no second per-window map. The new state is a few weak focus handles,
one record of whether focus was on a card, and whether a layer was opened from a card.

### PR 1: Restart wording and stale refusals

**Restart** (`approvals/model.rs`)

- Extract one private helper, `restart_can_start_fresh(launch: &SessionLaunch) -> bool`, from the condition already in
  `launch_facts` (`display_resume().is_some() && agent_kind().restart_can_start_fresh()`). `action_words` and
  `launch_facts` both call it, so the heading and the "runs only if no saved conversation is found" box cannot disagree.
  `action_words` already feeds both the heading and the waiting list.
- Wording: "Restart a session, resuming if a conversation was saved" when it can start fresh, "Restart a session" when
  the launch is unknown, and otherwise the present "Restart a session, resuming its conversation".

**Add host refusals** (`approvals/region.rs`)

- Add `Holds::WhileFocusLayerOpen` and `Holds::WhileHostChangeInFlight`, settled in `drop_settled_refusal` from
  `layers::focus_layer_open` and `hosts::host_change_in_flight`. Those are the same two conditions
  `hosts::add::open_for_agent` refuses on.
- `add_host_not_opened` maps the ordinary `AnotherDialog` and `HostChangeInFlight` refusals to them. The existing
  "finish the other request first" case and the "own dialog is open, say nothing" case stay as they are.
- `Region` must also redraw when an operation ends without a store push, such as a failed probe. Follow
  `session::current_operations` with a `session::PerSession<Option<Subscription>>` inside `Region::observe`, as
  `HostsPanel` and `SessionList` do. Do not widen `session::observe_current`: its other callers do not want a wakeup for
  every operation.
- Remove the entry instead of hiding it, so that a later dialog or host change does not bring the line back.

### PR 2: Safe return to the dialog

**Knowing which controls are destructive** (`components/button.rs`, `components/menu_item.rs`, `focus.rs`)

- `ControlKind::Button` gains a `destructive: bool`. `Button` sets it for `Tier::Danger`, `Tier::DangerOutline` and
  `Tier::DangerGhost`; `MenuItem` sets it for `danger()`.
- Both go through one internal helper shared with `focus::track`. Do not copy `track`'s mouse-down wiring into a second
  tracking function.
- A danger option in a radio group is not destructive here: choosing it only changes a form value.

**Knowing where the user was** (`layers.rs`, `prompt.rs`)

- `Layer` gains `last_focused` and `safe_return`, both weak handles.
- `last_focused` is updated only while focus is on a control inside that layer's own container, never on the container
  itself (a click on empty space can focus it, `R-K8WN2`), so neither a card nor the container overwrites it. Update it
  in the observation path that updates `WindowFocus::in_layers`, plus once as focus leaves for the cards.
- `layers::open` sets `safe_return` from the `start` handle it already receives.
- `layers::set_safe_return(id, &target, window, cx)` overrides it. Only `prompt.rs` calls it, with `cancel_focus`, right
  after `open_dialog` or `open_anchored`, so centered and anchored questions are both covered. `Dialog`,
  `AnchoredDialog` and `Popover` get no new field, and no dialog opener changes.

**Choosing where to return** (`focus.rs`)

One helper, used whenever focus leaves the cards for an open layer. In the topmost layer that takes focus, pick the
first that applies:

1. `last_focused`, if it is drawn inside the container and not destructive;
2. `safe_return`, if it is drawn inside the container and not destructive;
3. the closest drawn control inside the container that is not destructive;
4. the container.

Record this invariant at the helper: a prompt's container runs its main action on Enter, and that action can be
destructive (`R-JM7S7`). Step 1 never picks the container, because `last_focused` never holds it, and step 2 always
catches a prompt before step 4, because every centered and anchored question draws a focusable Cancel, also while an
answer is in flight. So the container is never reached for a prompt.

With no such layer open, focus goes home as today. PR 3 adds the return to the page control the user came from.

**When to use it** (`focus.rs`)

- Add one record: whether the last allowed focused control was in the approval region. PR 3 reuses it.
- `focus::recover` splits by cause:
  - a card control vanished (`on_focus_lost`, `settle_home`'s undrawn-handle branch, and `undo_stray_focus` when the
    control it would return to is a vanished card control): the safe return above;
  - a layer opened from a card control closes and that control is gone (`focus::return_to`; the raised tunnel warning
    closes by itself when its request expires): the safe return above. Record that the layer was opened from a card when
    it opens, because the opener's handle can be dead by the time it closes. If the handle is still alive, `return_to`
    focuses it and the next frame reports the loss; that has to end in the same safe return, and in PR 3 it does not
    count as a focused card closing, so the result never depends on which of the two happened;
  - a control inside a dialog or menu vanished: unchanged, `preferred_target` and then `closest_control` (`R-KR9GC`,
    `R-RW94D`);
  - a press on the page's empty space: unchanged, it goes home even when focus was on a card, and never snaps back.
- Keep `in_layers` separate from `last_focused`. `in_layers` has to remember a card control so that a stray
  screen-reader request returns to the card; `last_focused` must not.

If the dialog closes first, focus stays on the card and the closed layer takes its two handles with it. When the card
goes later, focus returns to the next open dialog, or home.

### PR 3: Shortcut, continuity, Tab and Escape

**Landing control.** The expanded card's Copy ID (`OpenCard::copy_id`). It exists for this already, answers nothing on
Enter, and adds no tab stop.

**One record of the landing control.** `layers::Region` gains `landing: Option<WeakFocusHandle>`, set through a narrow
`layers::set_approval_landing` as `approvals::region::Region` draws, and cleared when no card is expanded, on inert
frames and in `layers::close_all`. It must not notify when nothing changed, since it runs on every draw. The shortcut
and the continuity rule both read it.

**The shortcut** (`actions.rs`, `main_view.rs`, `focus.rs`, `crates/farhelm-proto/src/voice.rs`)

- `FocusApprovalCard`, bound in `CONTEXT` to `cmd-shift-a` on a Mac and `ctrl-shift-a` on Linux. List it in
  `ONCE_PER_PRESS` and in `TERMINAL_KEYS` as `KeyOwner::App`. Put both chords in `RESERVED_VOICE_SHORTCUTS`.
- `main_view.rs` consumes it every time and does nothing while the terminal or text field that holds focus is composing,
  in a dialog or on the page as well as in the shown session. `SessionPane::surface_is_composing` sees only the shown
  terminal and a direct agent's editor and form, so it is not enough alone. Otherwise it calls
  `focus::focus_approval_card(window, cx)`.
- `focus_approval_card` does nothing when `layers::above_approval_region_open` is true or no drawn landing control
  exists. Otherwise it enters the region.
- Entering the region records where focus was (`pre_card_focus`) only when focus is not already on a card, so pressing
  the shortcut twice does not lose the way back. It closes nothing and clears no draft.
- Keep `pre_card_focus` while focus is on a card or in a layer opened from a focused card control (the tunnel warning,
  Add host, and anything opened from them). Clear it as soon as focus is seen anywhere else, by any route, so that an
  old value is never used later. When such a layer closes and its card has gone, focus returns by the return rule under
  "Continuity", without moving on to the next card.

**Continuity.** When a focused card control vanishes and a card is expanded, focus moves to the landing control and
scrolls it into view, if all of these hold:

- the control that vanished was on a card;
- the user's last press was a key (`last_input_was_keyboard`);
- no raised tunnel warning is open.

This applies whether the card was answered, expired or was withdrawn, and also over an open dialog or menu. Otherwise
focus returns: into the open layer by PR 2's helper, else to `pre_card_focus` if it is still drawn and not destructive,
else home. A late-answer notice on its own is not a waiting card.

Choosing a waiting header that holds focus uses the same move, so it now also works over a dialog. Its current rule for
a click on a header that already holds focus is unchanged.

**Tab.** In `focus::walk`, when a layer traps Tab, focus is on a card and no raised tunnel warning is open, the trap is
the approval region's container instead. With no dialog open Tab walks the page as before. With a raised warning open,
Tab from a card goes into the warning as before.

**Escape.** `layers::region_wrapper`'s handler for `Dismiss` leaves the cards through the return rule above, answers
nothing, closes nothing, and calls `focus::note_closing(false, ...)`. That call already does the right thing in both
cases: with no layer open a quick second Escape goes nowhere, and with a dialog open only held repeats are swallowed, so
a fresh second Escape closes the dialog. Active dictation with no focus-taking layer open still takes Escape first.

**Showing it.** A `key_chip` in the card header beside the waiting count, inside the measured header so that narrow
cards still wrap and measure correctly, and a "Focus waiting approval" row under **Sessions** in Keyboard shortcuts.

## PR stack

Split the work into a linear stack with the `jjstack` skill. Bookmarks are
`plan/approval-card-focus-and-shortcut/<nn>-<short-name>`. This plan depends on no other plan.

- PRs are drafts. Never mark one ready and never merge one.
- Set the base up once, per `plans/.agents/executing.md`, "Executing one plan", step 6, and stay on it. Never rebase
  onto `main@origin` between PRs or before delivery; the landing monitor does that when the plan lands. If `main` moves
  in a way that affects the stack, note it for the report.
- When a PR needs correcting, restructure the stack instead of correcting on top. Code added in one PR and deleted in a
  later one means the stack was shaped wrong. This covers every open PR of this plan, including ones an earlier run
  built.
- Before every push of a bookmark, do what step 9 of that section says, the claim check included.
- Never edit `plans/`.
- Never edit `website/src/content/docs/` or `scripts/docs-shots/`. No custom-agent contract changes here, so the
  exception for `custom-agent-contract.md` does not apply. The docs pages on keyboard shortcuts and on approving agent
  requests will lag until the next docs refresh. The diff and the specs make that plain, so no docs note is needed.
- Commit messages and PR titles follow `AGENTS.md`, "Conventional Commits". Fragments follow `AGENTS.md`, "Changelog
  fragments", including its rule for amending unreleased work. Validation follows `AGENTS.md`, "Tests and validation",
  and the files it names. Read them as they stand when you run.
- New rule IDs are minted during execution, the way the spec tree's tooling expects.

Another plan from the same planning batch, `menu-escape-focus-and-waiting-forms`, also edits `focus.rs`, `layers.rs`,
`actions.rs` and the text of `R-B6QNX`. Neither needs the other's code. Whichever lands second has to keep both
additions to that rule, so say in the report that this plan edits it.

### PR 1: `01-restart-heading-and-add-host-refusals` (`fix`)

- Code: "PR 1: Restart wording and stale refusals" above.
- Specs: `R-6CE4M` and `R-G4PW5`.
- Tests, each added to the `enforced_by` of its rule:
  - `approvals/model_tests.rs`: the heading and the waiting label for a launch that can start fresh, an unknown launch
    and a resume-only launch.
  - `approvals/region_tests.rs`: closing the dialog clears the line, and a later dialog does not restore it. A host
    change ending clears the line, including one that fails without a store push, and a later change does not restore
    it.
- Remove `review_feedback_queue/add-host-refusal-line-stays-stale.md` and its entry in `review_feedback_queue/INDEX.md`.
- Leave `review_feedback_queue/impossible-agent-restart-still-asks.md` alone. It quotes the same heading, but it is
  about asking for a restart that cannot work, which this plan does not fix.

### PR 2: `02-safe-approval-focus-return` (`fix`)

- Code: "PR 2: Safe return to the dialog" above.
- Specs: `R-XBPQ5`, the new `prompt` and `components` rules, and the parts of `R-EN4P4`, `R-0FVHQ` and `R-8GH0R` about
  focus recovery, which this PR already makes false.
- Tests, each added to the `enforced_by` of the rule it checks, against a real destructive confirmation (`prompt::ask`,
  with the danger Confirm placed nearest the card, and Cancel):
  - the prior control is still there and harmless: focus returns to it;
  - the prior control is destructive (a question that starts on Delete): focus goes to Cancel;
  - the prior control is gone: focus goes to Cancel;
  - the dialog closes first: focus stays on the card, then goes to the next dialog or home when the card goes;
  - a destructive question without the empty-space rule (tab close), its empty space clicked before focus goes to the
    card: focus goes to Cancel, not to the question's container;
  - the raised tunnel warning is opened from a card with the keyboard over the confirmation, and the request expires:
    focus goes to the confirmation's prior control, or to Cancel when that is destructive.
  - Cover the card being answered and the card expiring. Leave the replaced card to PR 3, so that PR 2 writes no test
    that PR 3 inverts.
  - A control vanishing inside a dialog still moves focus to the closest one there. A press on empty page space while a
    card has focus goes home. A danger menu item is never chosen.
- Comments this PR makes false: the `NOTE` in `approvals/card.rs` about where focus goes, `keeps_focus_on_press`'s doc
  comment in `components/button.rs`, `recover`'s doc comment in `focus.rs`, and what the module docs of `focus.rs` and
  `layers.rs` say about recovery and the approval region. The new comments cite `R-EN4P4` instead of restating it.

### PR 3: `03-approval-focus-continuity-and-shortcut` (`feat`)

- Code: "PR 3: Shortcut, continuity, Tab and Escape" above.
- Specs: every other entry under `### Must change`, the manifest edits and the history entries.
- Tests, each added to the `enforced_by` of the rule it checks:
  - the shortcut from a terminal, a prompt editor and an open dialog, with the dialog still open and its draft kept;
  - nothing happens when no card waits, while composing in a terminal, in a dialog's text field and in the session
    filter, or while the tunnel warning (or a layer over it) is open; a click on a card beside the warning still works;
  - an armed shortcut capture in Settings takes the chord and rejects it;
  - with Right Command as the dictation key and a terminal focused, the real sequence Right Command, Shift, A discards
    the recording when Shift joins, and A then runs the shortcut and focuses Copy ID (`R-6VHWT` consumes only the key
    that cancels). Send both modifier changes, not just one before the A, and do not change dictation to swallow the A;
  - from an open tunnel list, the shortcut lands on Copy ID and the list closes without taking focus back;
  - continuity after a keyboard answer, an expiry and a withdrawal, with and without a dialog open, including the
    replaced card over a destructive confirmation; no continuity after a mouse answer or for a user typing in a
    terminal; the return once the queue is empty;
  - with focus on a card's Deny over a dialog, a mouse click on another waiting header returns focus to the dialog, not
    to the card that opens;
  - from a page control, the shortcut, then opening and cancelling a layer from the card, then Escape: focus is on the
    page control. If the card goes with that layer (Escape in Add host denies the request), focus is on the page control
    too, also when another request waits;
  - with the interrupted card's Replace question open and focus on its confirming answer, the shortcut then Escape, and
    the shortcut then answering the last card, both send focus home;
  - Tab and Shift+Tab stay in the cards over a dialog, and go into the warning when one is raised;
  - Escape over a dialog returns without answering or closing, a held repeat does nothing, and a fresh second press
    closes the dialog. Escape with no dialog returns to the prior control, and a quick second press reaches no terminal.
    Escape during dictation cancels dictation and leaves focus on the card.
- These existing tests assert the old behavior. Rewrite them, with their `enforced_by` citations:
  `approvals/region_tests.rs::a_card_that_opens_by_itself_takes_no_focus` (keep a test that an unsolicited card and a
  mouse answer move no focus),
  `approvals/region_tests.rs::a_header_chosen_over_a_dialog_leaves_the_keyboard_in_the_dialog`, and the Tab-from-a-card
  and Escape-on-a-card cases in `layers_tests.rs`.
- Goldens: regenerate, inspect and publish the approval-card captures and any other scene the change alters, as
  `plans/AGENTS.md`, "Trivial fixes go in the work, not the report", describes.
- Comments this PR makes false: `region_wrapper`'s doc comment (Escape), `Region::choose`'s doc comment, the rest of
  what the module docs of `focus.rs` and `layers.rs` say about the approval region, the module docs of
  `approvals/region.rs`, and `CardState::copy_id`'s doc comment in `approvals/card.rs`. The new comments cite `R-EN4P4`,
  `R-613A0` and `R-P1QYF` instead of restating them.
- Remove these review-queue items, each with its entry in `review_feedback_queue/INDEX.md`:
  `review_feedback_queue/no-shortcut-reaches-approval-cards.md` and
  `review_feedback_queue/answered-approval-sends-focus-to-terminal.md`. The TODO entries do not cite the second one, but
  continuity is the fix it asks for.
- This is the last code PR, so it removes all three covered entries from `TODO.md`:
  - "Return keyboard focus safely to the underlying dialog when a focused approval card disappears."
  - "Keep keyboard focus across waiting approval cards and add a global shortcut to reach them."
  - "Fix the Restart approval heading for fresh-start sessions and auto-clear stale Add host refusal lines."

If what you build leaves part of a review-queue item unfixed, narrow the item to what remains instead of removing it.

## Scope reassessment

Before you implement a substantial departure from the outline, get a fresh-context review with the charter below, at
your own model and effort. Give it the TODO entries, the maintainer's decisions, the outline, the current diff and the
proposed departure: what changed, why it is necessary, and which simpler alternative you ruled out.

A new parser, registry, recovery protocol or compatibility layer can signal such a departure. So can a new mechanism
that does the job of an existing one, or a generalization the outline did not plan. These are examples, not a blacklist.
A close call between reusing and duplicating that planning did not foresee is a routine fork when every option stays
within the agreed scope: decide it after the reassessment and log it as DECISION. Repeated corrective reviews of the
same component also require reassessing whether it is needed before another repair round. Reuse an existing review
checkpoint that can answer the question. Do not schedule periodic reviews or review every helper.

Give sub-agents bounded units within the outline. New mechanisms nobody approved are outside their task. If a sub-agent
finds that it needs one, it leaves that part unimplemented and reports the dependency, with checks and incomplete work
stated honestly.

The charter, to include in full in the review prompt:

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

Name a private findings file in the prompt. The reviewer cannot authorize weaker behavior; "Unattended fallback" decides
what you may do with the findings.

## Review gate

Before you finish any PR, have its changes reviewed by a single fresh-context agent on `opus` at `high` effort. This is
an explicit demand for that model and effort: never substitute another one, and never turn it into a swarm. "Fresh
context" means the reviewer starts with none of your conversation. Launch it as a native sub-agent, or through the
`scode-harness-shellout` skill, which owns the launch mechanics.

The charter, to include in full in the review prompt:

> review the PR's changes for general correctness (bugs, unhandled cases, broken invariants, wrong behavior against the
> goal's acceptance criteria), design (whether the shape of the change fits the codebase and the goal, and whether a
> simpler shape would), and idiomatic code for the languages involved; report findings to a named file, most severe
> first, with the file, the quoted code, what is wrong, and the smallest fix; edit nothing and touch no VCS state.

The prompt also gives the reviewer everything else it needs: the root of the checkout, the commit range or bookmark to
review, this goal file, and the file the findings go to. All three PRs change tests, so it includes the full text of
`.agents/test-authoring.md`, as `AGENTS.md`, "Tests and validation", requires.

Address what the review finds before you move on. This gate is separate from the spec-compliance review, and it finishes
first (`plans/.agents/executing.md`, "Executing one plan", step 8).

## Decision logging

Log major design decisions in the working log as they happen, labelled DECISION, with the alternatives you considered.
Log especially the ones that could reasonably have gone another way. The maintainer goes through them later, so an
unlogged decision is a hidden one.

## Unattended fallback

Nobody is watching this run. Never ask the maintainer anything in conversation: no direct question, no question tool, no
approval or plan-mode prompt, no optional offer ("want me to also ...?"), no menu of next steps, and no turn that ends
waiting for a confirmation. A question asked there is one nobody answers. Every fork goes one of two ways:

- **You decide it and log it.** This covers routine implementation forks within the agreed scope. Take the option that
  best fits this goal, its Decisions and the specs, log it as DECISION, and carry on. Remove planner-invented machinery
  that turns out to be unnecessary when the requested behavior and the repository's constraints still hold.
- **It is a block.** This covers a decision only the maintainer can make: a material scope expansion, a weakened
  guarantee, required behavior left out, a reversal of a maintainer decision above, or a rule change that needs the
  maintainer and is not covered here. Pause only the work that depends on it, finish the independent work, and then
  block per `plans/.agents/executing.md`, "Executing one plan", step 10. A review finding or a logged decision is not
  authorization.

Things the maintainer should know and possible follow-ups are not questions. They go into the report as statements. When
a decision reduces the scope, rewrite the active obligations and remove the excluded code and checks.

One thing belongs in the report whatever happens: that Farhelm gets Shift+Cmd+A before the macOS Services shortcut on
the same chord ("Search man Page Index in Terminal") was concluded from reading the source, not from trying it on a Mac.
Farhelm's focused bindings get keys before the menu, and its menu bar has no Services item. Say so, unless you have
better evidence by then.

## Done criterion

The goal is achieved when all three PRs exist as an open, unmerged, linear stack that together meets the acceptance
criteria, each PR has passed its review gate, and the latest `## Decisions` entry, if there is one, is satisfied.
Delivering the report is your closing step as the executor, not part of the goal.

## Spec compliance

The spec-compliance review ran on the draft of this plan, over six shards, and again on this goal file after the
maintainer's answers, with five reviewers. Every reviewer's coverage was complete. This section is the joined result
plus the maintainer's answers, with the second pass's corrections applied.

During execution the review runs as `plans/.agents/executing.md`, "Executing one plan", steps 8 and 11, say. When a pass
is finished, and what a fix needs afterwards, is decided by `.agents/spec-compliance-review.md`, "Repeating a review".
Verified local text and spec corrections do not restart ordinary code review, scope reassessment or unaffected runtime
checks.

A rule change that is not listed under `### Must change` and needs the maintainer (`.agents/spec-compliance-review.md`,
"Rules that need the maintainer") is a block. An unlisted change that does not meet that bar is made in the same work.

### Must change

Each entry is an explicit step of the PR it is listed under, because that PR's code makes the old text false. The
maintainer authorized all of them with the plan. "Maintainer-confirmed" marks the ones whose content comes from one of
the maintainer's two answers (the chord, and staying on the next card). "Routine" marks the ones that follow directly
from the settled behavior. The review after the answers added entries 26 and 27 and corrected the wording of entries 4,
5, 6, 9, 12 and 21; those edits follow from the same answers and the TODO entries, so maintainer decision 3 covers them.

#### PR 1

1. **`R-6CE4M`** (`crates/farhelm-helm/src/approvals/CONTRACT.md`). Routine.
   - Current summary, last sentence: "A Restart that may start fresh shows the start command too."
   - New: "A Restart that may start fresh shows the start command too and does not promise resume unconditionally in its
     heading or waiting-list label."
   - Detail, added after "...the start command labelled as what runs only if no saved conversation is found.": "Its
     heading and waiting-requests label also say that resuming depends on a saved conversation, and a Restart card with
     no launch details does not promise to resume."
   - One line in that module's history (`spec-lore/crates/farhelm-helm/src/approvals/HISTORY.md`): the heading now
     follows the 2026-12-24 decision that a card shows what its action leads to.
2. **`R-G4PW5`** (`CONTRACT/agent-cli-launch.md`). Routine.
   - Current summary: "A host-add request never opens the dialog by itself, opening it is not approval, and an existing
     draft or modal is kept; while another dialog is open or host work is in flight, the card's action is refused with a
     reason (for another waiting request's dialog, to finish it, since closing it denies that request), but while the
     request's own dialog is open it does nothing."
   - New summary: "A host-add request never opens the dialog by itself, opening it is not approval, and an existing
     draft or modal is kept; while another dialog is open or host work is in flight, the card's action is refused with a
     reason that clears once that dialog closes, that other waiting request finishes, or the host change ends (for
     another waiting request's dialog, to finish it, since closing it denies that request), but while the request's own
     dialog is open it does nothing."
   - Detail, added after the sentence that cites `R-DJJX6`: "Each such line clears by itself once its cause ends, and
     does not come back if a later dialog opens or another host change starts."

#### PR 2

3. **`R-XBPQ5`** (`crates/gui/farhelm-gui/src/focus/CONTRACT.md`), detail. Routine.
   - Current: "Focus returns to the control that had it, on an approval card included, or to the closest one in the
     topmost layer if that is gone."
   - New: "Focus returns to the control that had it, on an approval card included. If a control inside the topmost layer
     is gone, focus moves to the closest remaining one there (R-KR9GC); if a control on an approval card is gone, focus
     returns as R-EN4P4 says, so it never lands on a destructive control by proximity."
4. **New rule** (`crates/gui/farhelm-gui/src/prompt/CONTRACT.md`). Routine.
   - Current: no rule.
   - New summary: "Centered and anchored questions register Cancel as their layer's safe-return control, so returning
     focus from an approval card never lands on an answer marked destructive."
   - New detail: "This holds even when a question starts on its confirming answer (R-YNKQ8): when focus returns to a
     question from an approval card (R-EN4P4), it goes to Cancel if the question's prior control is gone or destructive.
     An inline question has no layer of its own: in a dialog, its owner's layer supplies the safe-return control; on the
     page, focus goes home instead of back to a destructive answer (R-EN4P4)."
5. **New rule** (`crates/gui/farhelm-gui/src/components/CONTRACT.md`). Routine.
   - Current: no rule.
   - New summary: "Danger-tier buttons and danger menu items register as destructive with the focus coordinator, so safe
     focus return from an approval card never lands on them."
   - New detail: "Marking them where they are drawn lets that return (R-EN4P4) skip destructive controls in every dialog
     and menu without a list per dialog. A danger option in a radio group is not marked, since choosing it only changes
     a form value. Only these count as destructive: an answer drawn in another tier, such as Discard in Settings'
     unsaved-changes question, can get focus back if the user had put it there."

#### PR 2, completed in PR 3

In PR 2, write only the part that PR 2's code makes true, so that each PR's specs are right on their own.

6. **`R-EN4P4`** (`crates/gui/farhelm-gui/src/layers/CONTRACT.md`). Maintainer-confirmed (next card first over a
   dialog); the rest routine.
   - Current summary: "Approval cards over a dialog keep their presses, and focus that is on them; a press on a card
     leaves focus where it was; Tab goes from a card into the dialog only."
   - Summary in PR 2: "Approval cards over a dialog keep their presses, and focus that is on them; a press on a card
     leaves focus where it was; Tab goes from a card into the dialog only; a focused card control going away never
     leaves focus on a destructive control (detail)."
   - Final summary, in PR 3: "Approval cards over a dialog keep their presses, and focus that is on them; a press on a
     card leaves focus where it was; over a dialog or menu, Tab from a card stays in the approval region, or goes into a
     raised tunnel warning; when Escape leaves the cards, or a focused card control goes away and focus moves to no
     other card (R-613A0), focus returns to the topmost open dialog or menu, or with none open to where the user came
     from or home, never to a destructive control (detail)."
   - Current detail, from "Tab from a card" to the end: "Tab from a card goes back into the dialog, while the dialog's
     own Tab never reaches it; and a focused card control going away sends focus into the topmost dialog, or home,
     except that with no dialog or menu open, choosing a waiting request whose header holds focus moves focus to the
     card that opens (R-613A0)."
   - Detail in its place in PR 2: "Tab from a card goes back into the dialog, while the dialog's own Tab never reaches
     it; and when a focused card control goes away, or a layer opened from one closes after that card has gone, focus
     returns to the topmost focus-taking layer: its last focused control unless that is gone or destructive, else its
     safe-return control (Cancel for a question), else its closest control that is not destructive, else its container.
     With no such layer it goes home, except that choosing a waiting request whose header holds focus moves focus to the
     card that opens (R-613A0)."
   - Final detail in its place, in PR 3: "while focus is on a card over a dialog or menu, Tab and Shift+Tab stay inside
     the approval region, while the dialog's own Tab never reaches it (with a raised tunnel warning open, R-4PRNS, Tab
     goes into the warning instead); and when Escape leaves the cards (R-P1QYF), or a focused card control goes away
     without focus moving to another card (R-613A0), or a layer opened from one closes after that card has gone, focus
     returns to the topmost focus-taking layer: its last focused control unless that is gone or destructive, else its
     safe-return control (Cancel for a question), else its closest control that is not destructive, else its container.
     With no such layer it returns to the page control the user came from, or home when that is gone or destructive."
7. **`R-0FVHQ`** (`crates/gui/farhelm-gui/src/layers/CONTRACT.md`), detail. Routine.
   - Current: "It opens no layer and is not counted by `layers::any_open`, Tab's trap, focus recovery or Escape."
   - New: "It opens no layer and is not counted by `layers::any_open`; while focus is inside it, Tab's trap, focus
     recovery and Escape follow R-EN4P4, R-613A0 and R-P1QYF."
   - PR 2 changes only the focus-recovery part.
8. **`R-8GH0R`** (`crates/gui/farhelm-gui/src/focus/CONTRACT.md`), detail. Routine.
   - Current: "A card is any control inside the layer manager's approval region; that region is the one place outside
     the layer the invariant accepts, and nothing else in the coordinator treats it specially."
   - New: "A card is any control inside the layer manager's approval region; that region is the one place outside the
     layer the invariant accepts. How the coordinator enters it, keeps Tab in it, moves between waiting cards and
     returns from it is in R-EN4P4, R-613A0 and R-P1QYF."
   - PR 2 cites only the return.

#### PR 3

9. **`R-613A0`** (`CONTRACT/keyboard-focus.md`). Maintainer-confirmed.
   - Current summary: "Choosing another waiting approval request while its header holds focus moves focus to the card
     that opens, on a control that answers nothing; with a dialog or menu open, focus goes there instead (R-EN4P4)."
   - New summary: "Choosing another waiting approval request while its header holds focus, or a focused approval card
     going away while another request waits and the user's last press was a key, moves focus to the open card's Copy ID,
     which answers nothing, also over a dialog or menu but never behind a raised tunnel warning (R-4PRNS); arriving
     requests and mouse answers move no focus to a card (R-GF2M4)."
   - Current detail: "The control is the card's Copy ID button, which every card has, so another Enter answers nothing,
     and it is in view. A request that opens because another one was answered or withdrawn takes no focus (R-GF2M4).
     Why: the chosen header goes away, and focus would otherwise go home to a terminal, which takes the next Tab or
     Enter (R-S0XCJ, R-Y35VV)."
   - New detail: "Every card has Copy ID, so another Enter answers nothing, and it is in view. When the focused card
     goes away, focus carries on whether it was answered from the keyboard, expired or was withdrawn, but only if the
     user's last press was a key. Choosing a waiting request moves focus only if its header held focus, with a key or a
     click alike. When focus does not move to another card, and on Escape, it returns to where it was before it went to
     the cards, or to a safe control or home when that is gone or destructive, never to a destructive one (R-EN4P4).
     Why: focus would otherwise go home to a terminal, which takes the next Tab or Enter (R-S0XCJ, R-Y35VV), and the
     user would have to find the next card again."
10. **`R-GF2M4`** (`CONTRACT/keyboard-focus.md`). Maintainer-confirmed as to its scope over dialogs.
    - Current summary: "Things the user did not start never take focus and never open over what the user is doing, even
      while a dialog is open (SSH question exceptions in R-2A0B1 and R-AMC9A, a direct agent's form under an idle prompt
      editor in R-YC4WY)."
    - New summary: "Things the user did not start never take focus and never open over what the user is doing, even
      while a dialog is open (SSH question exceptions in R-2A0B1 and R-AMC9A, a direct agent's form under an idle prompt
      editor in R-YC4WY, and keyboard focus already on an approval card moving on to the next waiting one, R-613A0)."
    - Detail, added at the end of the first paragraph: "Keyboard focus that is already on an approval card may move on
      to the next waiting card's Copy ID (R-613A0). A newly arriving request, or a card answered with the mouse, still
      never takes focus."
11. **`R-1AA63`** (`CONTRACT/keyboard-focus.md`). Maintainer-confirmed as to its scope over dialogs.
    - Current summary: "Only the user moves focus: results that finish later and things the user did not start wait to
      be reached, except a result the user sat and waited for (R-DJG9G), the SSH question exceptions in R-2A0B1 and
      R-AMC9A, and a direct agent's form, which can open under an idle prompt editor (R-YC4WY)."
    - New summary: "Only the user moves focus: results that finish later and things the user did not start wait to be
      reached, except a result the user sat and waited for (R-DJG9G), the SSH question exceptions in R-2A0B1 and
      R-AMC9A, a direct agent's form, which can open under an idle prompt editor (R-YC4WY), and keyboard focus moving
      from one waiting approval card to the next (R-613A0)."
    - Current detail, the list: "The exceptions: a result the user sat and waited for (R-DJG9G), the SSH questions
      R-2A0B1 and R-AMC9A allow to open or take focus, and the form a directly integrated agent waits on (R-YC4WY). That
      form can open in the prompt editor's place, ..."
    - New: add "keyboard focus moving from one waiting approval card to the next (R-613A0)" to that list, before the
      form, so that "That form" still refers to the form.
12. **`R-54J4H`** (`CONTRACT/keyboard-focus.md`). Maintainer-confirmed.
    - Current summary: "A waiting item is reached with the pointer or a shortcut that answers or focuses it (known gap:
      how each kind announces itself and which shortcuts reach it is not settled)."
    - New summary: "A waiting item is reached with the pointer or a shortcut that answers or focuses it; Shift+Cmd+A on
      a Mac and Ctrl+Shift+A on Linux focus the open approval card's Copy ID from anywhere in the window, except behind
      a raised tunnel warning (known gap: how each kind announces itself, and which shortcuts reach the other kinds, is
      not settled)."
    - Current detail: "Known gap: this part does not settle how each kind of waiting item announces itself, or which
      shortcuts reach it."
    - New detail: "The approval shortcut answers nothing, closes no dialog and loses no draft. It works from a focused
      terminal or prompt editor (R-Y35VV). It does nothing when no approval waits, while an input method is composing,
      or while a raised tunnel warning or a layer over it is open (R-4PRNS, R-1Q5TH). An armed shortcut capture
      (R-ZTWH0) comes first. If one of the chord's modifiers is the dictation key and started a recording, the second
      modifier cancels that recording (R-6VHWT) and the shortcut still runs. Escape goes back (R-P1QYF). Known gap: this
      part does not settle how each kind of waiting item announces itself, or which shortcuts reach the other kinds."
13. **`R-Y35VV`** (`CONTRACT/keyboard-focus.md`). Maintainer-confirmed.
    - Current summary, the two sentences that change: "While a terminal has focus, Tab, Escape, Enter and ordinary keys
      go to its program, even while an item waits, except the configured voice shortcut, the key that cancels a held
      recording and its repeats (R-6VHWT), plain Escape during active dictation, and the repeats of a key first pressed
      elsewhere (detail)." and "A waiting item takes none of a directly integrated agent's prompt editor's keys either."
    - New: "While a terminal has focus, Tab, Escape, Enter and ordinary keys go to its program, even while an item
      waits, except the configured voice shortcut, the approval-card shortcut (R-54J4H), the key that cancels a held
      recording and its repeats (R-6VHWT), plain Escape during active dictation, and the repeats of a key first pressed
      elsewhere (detail)." and "Apart from that shortcut, a waiting item takes none of a directly integrated agent's
      prompt editor's keys either." In the second sentence, name the approval-card shortcut if "that shortcut" is
      unclear where it stands. The rest of the summary is unchanged.
    - Detail, added to the first paragraph: "The approval-card shortcut (R-54J4H) is the app's own from a focused
      terminal or prompt editor, and its chord never reaches the program, whether or not a card waits."
14. **`R-REG31`** (`CONTRACT/keyboard-focus.md`). Routine.
    - Current summary, first sentence: "After Escape closes the last open dialog or menu or cancels voice dictation, a
      held Escape or a second tap within half a second goes nowhere."
    - New: "After Escape closes the last open dialog or menu, cancels voice dictation, or leaves an approval card with
      no dialog or menu open, a held Escape or a second tap within half a second goes nowhere." The rest is unchanged.
    - Detail, added: "Leaving an approval card with Escape while no dialog or menu is open arms the same guard
      (R-P1QYF)."
15. **`R-RPNXY`** (`CONTRACT/keyboard-focus.md`). Routine.
    - Current summary: "While another dialog or menu is still open, a second Escape closes that one."
    - New summary: "While another dialog or menu is still open, one under a focused approval card included (R-P1QYF), a
      fresh second Escape closes that one."
    - Current detail: "The half-second guard of R-REG31 applies only once the last one has closed."
    - New detail: "The half-second guard of R-REG31 applies only once no dialog or menu is open. Over an open one, the
      first Escape leaves the card, its held repeats do nothing, and a fresh second one closes the dialog or menu."
16. **`R-FSJA7`** (`CONTRACT/keyboard-focus.md`). Routine.
    - Current summary: "Every modal dialog keeps Tab and Shift+Tab within its visible, enabled controls and keyboard
      scroll regions."
    - New summary: "Every modal dialog keeps Tab and Shift+Tab within its visible, enabled controls and keyboard scroll
      regions; while focus is on an approval card over it, they stay in the approval region instead, unless a raised
      tunnel warning is open (R-EN4P4)."
17. **`R-1Q5TH`** (`CONTRACT/keyboard-focus.md`). Routine.
    - Current summary: "The page behind a modal dialog cannot receive focus or clicks; independent agent approval cards
      stay usable (known gap: under a layer opened over the raised tunnel warning, the UI is behind, R-R42A3)."
    - New summary: "The page behind a modal dialog cannot receive focus or clicks; independent agent approval cards stay
      usable, except that the approval-card shortcut reaches none while a raised tunnel warning is open (R-54J4H) (known
      gap: under a layer opened over the raised tunnel warning, the UI is behind, R-R42A3)."
    - Detail, added: "While the raised tunnel warning is open, cards beside it still take clicks (R-JTDP4), but the
      shortcut does nothing, so it cannot put the keyboard on something behind the warning."
18. **`R-1W0T8`** (`CONTRACT/desktop-chrome-and-ui.md`), detail. Maintainer-confirmed (the chord follows the operating
    system).
    - Current: "The quick switcher, the template list, ⚡, terminal text size, terminal tab switching, paste via file
      upload and this dialog follow the operating system (Cmd on macOS, the Linux chord on Linux)."
    - New: "The quick switcher, the template list, ⚡, focusing a waiting approval card, terminal text size, terminal
      tab switching, paste via file upload and this dialog follow the operating system (Cmd on macOS, the Linux chord on
      Linux)."
19. **`R-WSGMQ`** (`CONTRACT/agent-cli-approvals.md`). Routine.
    - Current summary, the end: "..., and cards stay answerable over open dialogs."
    - New: "..., and cards stay answerable over open dialogs and reachable from the keyboard with one shortcut
      (R-54J4H)."
    - Detail, added: "While a request waits, the approval-card shortcut moves the keyboard to the open card from
      anywhere in the window, without closing a dialog or losing a draft, and Escape goes back without answering.
      R-54J4H and R-P1QYF have the exceptions."
20. **`R-8H1WV`** (`CONTRACT/agent-cli-approvals.md`). Routine.
    - Current summary, the end: "the card shows how many wait."
    - New: "the card shows how many wait and the shortcut that focuses it."
    - Detail, added: "The shortcut is shown beside the waiting count, in this platform's form."
21. **`R-P1QYF`** (`crates/gui/farhelm-gui/src/layers/CONTRACT.md`). Routine.
    - Current summary: "An approval card ignores Escape and prevents dismissal behind it. Without a layer, active
      dictation can still take Escape (R-X7RG1)."
    - New summary: "Escape on an approval card returns focus to where the user came from, or to a safe control or home
      when that is gone or destructive (R-EN4P4), without answering a card or closing a layer behind it; without a
      focus-taking layer, active dictation still takes Escape first (R-X7RG1)."
    - Current detail: "The card itself ignores Escape and prevents it from closing a dialog behind the card. With no
      focus-taking layer open, active dictation can still take Escape (R-X7RG1)."
    - New detail: "Focus returns safely into the topmost focus-taking layer, or to the page control the user came from,
      or home (R-EN4P4). With no focus-taking layer open, leaving the card arms the after-close guard (R-REG31); over an
      open one only the held key's repeats do nothing (R-RPNXY). With no focus-taking layer open, active dictation takes
      plain Escape first (R-X7RG1)."
    - `enforced_by` moves from `review` to PR 3's Escape tests.
22. **`R-X7RG1`** (`crates/gui/farhelm-gui/src/layers/CONTRACT.md`). Routine.
    - Current summary, the parts that change: "...unless the topmost layer's dismissal hook or focus on an approval card
      prevents it. With no focus-taking layer, active dictation takes plain Escape after the half-second guard;
      otherwise a focused terminal keeps Escape unless dictation consumes the key under R-6VHWT (exceptions in detail)."
    - New: "...unless the topmost layer's dismissal hook prevents it or focus is on an approval card, which returns
      focus instead (R-P1QYF). With no focus-taking layer, active dictation takes plain Escape after the half-second
      guard, then an approval card with focus returns it (R-P1QYF); otherwise a focused terminal keeps Escape unless
      dictation consumes the key under R-6VHWT (exceptions in detail)."
    - Detail, added under Exceptions: "With focus on an approval card, and once armed capture and, with no focus-taking
      layer open, active dictation have had it, Escape returns focus and closes no layer or popover (R-P1QYF)."
23. **`R-B6QNX`** (`crates/gui/farhelm-gui/src/focus/INTERNALS.md`). Routine.
    - Current summary, first sentence: "After Escape closes the last dialog or menu (a direct agent's slash menu
      included, a link display not) or cancels voice dictation, the interceptor swallows a second Escape within 500 ms
      inclusive."
    - New: "After Escape closes the last dialog or menu (a direct agent's slash menu included, a link display not),
      cancels voice dictation, or leaves an approval card with no focus-taking layer open, the interceptor swallows a
      second Escape within 500 ms inclusive." The rest is unchanged.
    - Detail, added: "Leaving an approval card with Escape arms the same guard when no focus-taking layer is open. With
      one open, only held repeats are swallowed."
24. **Manifests.** Routine. Add `"R-WSGMQ"` to `implements_rules` in `crates/gui/farhelm-gui/src/focus/CONTRACT.md` and
    in `crates/gui/farhelm-gui/CONTRACT.md`. Neither lists it today.
25. **History.** Routine. Record both maintainer answers (`R-SMCM7`) in `spec-lore/HISTORY.md` and in the `layers`
    history (`spec-lore/crates/gui/farhelm-gui/src/layers/HISTORY.md`). Note in the `layers` history that remembering a
    dialog's last control replaces the 2026-12-24 choice not to; the decision that a click on a card leaves the keyboard
    alone stands. Note the `R-XBPQ5` and `R-B6QNX` changes in the `focus` history
    (`spec-lore/crates/gui/farhelm-gui/src/focus/HISTORY.md`), and in `spec-lore/HISTORY.md` that a focused approval
    card going away is now an exception to `R-S0XCJ`, which the maintainer confirmed on 2026-11-10 (entry 26). No
    narration of review rounds. The `R-XBPQ5` note goes with its edit in PR 2.
26. **`R-S0XCJ`** (`CONTRACT/keyboard-focus.md`). Routine.
    - Current summary, the end: "whatever the cause (shell-tab exit and accepted gap in detail)."
    - New: "whatever the cause (shell-tab exit, a focused approval card going away (R-613A0) and accepted gap in
      detail)." The rest is unchanged.
    - Detail, added at the end of the first paragraph: "When an approval card that holds focus goes away, or a layer
      opened from a focused card control closes after that card has gone, focus goes where R-613A0 and R-EN4P4 say
      instead."
27. **`R-P4Z9C`** (`CONTRACT/agent-cli-launch.md`), summary. Routine.
    - Current, first clause: "A host-add request shows its card without opening a dialog or moving focus;"
    - New: "A host-add request shows its card without opening a dialog or, as it arrives, moving focus (keyboard focus
      already on a card may move on to it, R-613A0);" The rest is unchanged.

### Must honor

**Root and global principles**

- `R-STXSN`, `R-SMCM7`, `R-F64VS`, `R-4DGJ9`: conflicts with confirmed decisions are surfaced, recorded and reconciled.
  The one this plan had, between the first two TODO entries, is settled by maintainer decision 2.
- `R-48XTJ`: whether a Restart can start fresh is asked only through `AgentKind::restart_can_start_fresh()`; no branch
  on a specific agent.
- `R-7NVTN`: no start-up sweep or inter-process lock.
- `R-KJ5VF`, `R-0GZCQ`, `R-569FE`, `R-CZJE4` (`CONTRACT/global.md`): one source for the Restart wording; only settled
  refusals are cleared; no accidental destructive activation; no unsolicited focus.

**Keyboard focus and destructive consent**

- `R-MSEN9`, `R-YNKQ8`, `R-4PAGG`, `R-JM7S7`, `R-2J825`: where a confirmation starts focus is unchanged; returning from
  a card never lands on a destructive answer.
- `R-WDCMN`, `R-0Q647`: leaving a card over a bulk question keeps the question and the marks.
- `R-K8WN2`: some dialogs still focus their container on a click on empty space, so a container is never remembered as
  the control to return to.
- `R-DK175`, `R-KR9GC`, `R-QTNR6`, `R-2805S`, `R-RBT5F`, `R-8E0C9`, `R-6V6DF`, `R-9K1CK`, `R-R6TZG`, `R-R42A3`,
  `R-ZQNZD`: recovery inside a dialog, drafts, held keys, accessible names and the known gaps stay as they are.

**Approvals, tunnels and Restart**

- `R-6DGH0`, `R-4VRJV`: the 700 ms answer pause is kept, and scrolling Copy ID into view does not restart it.
- `R-PMH0P`, `R-TV19V`, `R-J2DEK`, `R-ZGZWJ`, `R-AVDHZ`, `R-83KZX`: card placement, wrapping and measuring hold with the
  new chip.
- `R-FAE6X`, `R-3PVQA`, `R-V4DS0`, `R-AWCHE`, `R-BT402`, `R-HMFAM`, `R-KWAT6`, `R-DKHMF`, `R-S3KVR`, `R-B9RH8`: card
  facts, answers, expiry and Copy ID's text are unchanged.
- `R-DJJX6`, `R-BMVF5`, `R-K4QZE`, `R-2Q33Z`, `R-PEB3G`, `R-3YG60`, `R-V116B`, `R-EK3W9`, `R-PF3M9`, `R-AHDMD`,
  `R-XKQCM`, `R-P1Y6J`, `R-AX2C9`, `R-P3E9Z`, `R-CJBKS`: the Add host flow is unchanged, and a refused open is never
  queued.
- `R-NM54E`, `R-Z0J91`, `R-34JY5`, `R-Q7TQ3`, `R-HEH9R`, `R-3WMPV`, `R-MDZQ8`, `R-Z7T07`: the tunnel warning and link
  answers are unchanged; leaving the tunnel list by shortcut closes it.
- `R-75ND8`, `R-3XDE5`, `R-KFY26`, `R-8DKG3`, `R-NWSAY`, `R-QK3AE`, `R-98CDX`, `R-H5JWD`, `R-2K7GT`, `R-PHHHK`: Restart
  itself and the helm's approval lifecycle are unchanged.

**Focus, layers, components and prompt modules**

- `R-J71VR`, `R-MGT79`, `R-GTEKC`: every focus move is in `focus.rs`, with no `window.defer` around a move, and tracking
  goes through `focus::track`.
- `R-57V6P`, `R-V4D20`, `R-895Y0`, `R-FZ5CF`, `R-RW94D`, `R-60DWB`, `R-4XB1H`, `R-RQADB`, `R-C6Q1P`, `R-QA2VK`,
  `R-TJPYT`: late moves still refuse while a card has focus; one-frame preferences, opener returns, reveals and rings
  are unchanged.
- `R-VWZ6A`, `R-BKMZE`, `R-R3P45`, `R-834EB`, `R-AMSNJ`, `R-17VXP`, `R-R94TA`, `R-VDCN9`, `R-XQ00Q`, `R-54985`,
  `R-ZTWH0`, `R-08A13`, `R-KMZ31`, `R-9ZHBH`: one declared, modified, single-stroke action. The chosen chord is a
  letter, so it needs no `PHYSICAL_KEYS` row.
- `R-YNWCW`, `R-8JN3P`, `R-4PRNS`, `R-JTDP4`, `R-Z5KZB`, `R-PB8A8`, `R-XNZ0F`, `R-6Z885`, `R-HW2AY`, `R-RWZ0K`,
  `R-9B0KF`, `R-D2GV0`, `R-GZTRS`, `R-B0G0D`, `R-AXZPT`, `R-MJM9P`, `R-35JH4`, `R-48FS7`, `R-M97AP`: the drawing order
  and the raised warning's protection hold for the shortcut, continuity and Tab alike.
- `R-NJES0`, `R-PQ114`, `R-ZXHK1`, `R-CEG08`, `R-44AXK`: clicks on cards move no focus; the chip uses theme tokens;
  goldens are updated.
- `R-0WP18`, `R-QBE86`, `R-45WFZ`, `R-4F46F`, `R-GYPW2`, `R-VMEW7`, `R-HJR7J`, `R-53Q3V`, `R-PT006`: question behavior
  is unchanged apart from the safe-return control.
- `R-PFA82`, `R-TA0MY`, `R-1ASHS`, `R-H800G`, `R-NY4Y2`: the new subscription follows session resets and caches nothing.

**Shortcuts, dictation and stored settings**

- `R-8SP9C`, `R-E5T6H`, `R-SWD0C`, `R-NV6YA`, `R-WTM2M`, `R-VM3S6`, `R-X3S14`, `R-QZBPF`, `R-JV4T2`, `R-SSWX3`,
  `R-RSZ8T`, `R-SM9VF`, `R-4J7VJ`, `R-RKT1Z`, `R-NPQ44`, `R-E70HJ`, `R-QTZK0`, `R-QHKAV`, `R-WQ1JJ`: the shortcut is
  listed, collides with nothing, and leaves help and terminal keys alone.
- `R-6VHWT`, `R-AM5N4`, `R-CTAZT`, `R-2P4J5`, `R-D30DP`, `R-27FD6`, `R-QSGV2`: dictation keeps its precedence.
- `R-TQJ0F`, `R-X423Y`, `R-D864S`, `R-QSAZ4`, `R-5YFKT`, `R-818J3`, `R-D49ES`, `R-WK3VG`, `R-XQSR9`, `R-YQD2C`,
  `R-CC2S1`, `R-FZ8NX`, `R-7J8AC`: the chord is reserved in the one shared validator; formats are unchanged.
- `R-W79B6`: the maintainer was told about the voice-shortcut reset and the refused import before choosing the chord
  (maintainer decision 1).

### Answers to the planning checklist of concerns

- **Supervisor wire, terminal or agent host wire, release site, running sessions across builds, installer and updater
  layout** (`R-3BX7G`, `R-6D400`, `R-RDJKN`, `R-QMPWJ`, `R-C5698`): no. Nothing on those paths changes.
- **Persisted state** (`R-ZM4W8`): yes, narrowly. Reserving the chord means a stored voice shortcut equal to it reads as
  unset, so dictation goes back to Right Option, and a configuration export holding it is refused on import. No schema
  or format changes. Opened: the `store`, `preferences` and `gui_api` contracts, `CONTRACT/durability-and-upgrades.md`,
  `CONTRACT/voice-dictation.md` and `CONTRACT/settings-and-preferences.md`.
- **What an older or newer component sees; snapshots:** only the reserved list above and the approval-card goldens.
- **Survival of a restart:** no. All new state lives in the window.
- **What agents are taught or see in a terminal:** yes, narrowly. A program in a terminal never receives the chord. No
  command or agent instructions change. Opened: `R-Y35VV` in `CONTRACT/keyboard-focus.md`.
- **Outbound connection, credential, trust decision or destructive action:** yes, as protection only. Focus no longer
  falls on destructive answers, landing on a card answers nothing, and the shortcut does nothing behind the tunnel
  warning. Opened: the rules under "Keyboard focus and destructive consent" and "Approvals, tunnels and Restart" above.
- **Per-agent or per-provider branches:** no.
- **Did a contract change with `RESERVED_VOICE_SHORTCUTS`?** No contract changed, because `R-TQJ0F` and `R-D864S`
  already say that fixed shortcuts are reserved, without listing them.

## Release note

No release note needed.
