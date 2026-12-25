# Approval cards say everything the action does

When an agent asks to delete or restart a session, or to change a launch template, the approval card names every
consequence, including the ones it leaves out today. A refused answer shows its reason where the user can see it, and
opening another waiting request from the keyboard keeps the keyboard on that request.

## Goal

- An agent's Delete card for a session in a managed checkout says what happens to the checkout, in the same words as the
  app's own Delete question. When the helm is too old to say whether there is a managed checkout, the card says that
  instead of staying silent.
- An agent's Restart card for a session whose agent can fall back to a fresh start shows the start command too, labelled
  as what runs only if no saved conversation is found. Restart cards for other agents look as they do today.
- An agent that edits a launch template's resume command has to say with `--yolo` or `--no-yolo` whether it bypasses
  safety checks, as for a new launch command. Without that the write is refused before any card appears. Removing a
  resume command needs no answer. This also holds for agents that learned from an earlier release that no answer was
  needed; the refusal tells them what to add.
- When an answer on an approval card is refused, the reason is in view as soon as it appears, also on a card whose text
  scrolls and in a window so short that the whole request area scrolls. When the parts that stay in place leave the
  card's text almost no room, as much of the reason as fits is shown, and the line above the answers says that there is
  more.
- Choosing another waiting request with the keyboard leaves focus on the card that opens. The control that has focus is
  in view, the next Tab moves on inside that card, and nothing is typed into the agent. With a dialog or menu open,
  focus goes there, as today (R-EN4P4).
- "Another tunnel action is already in progress" goes away once the tunnel warning it is about has closed. It never
  hides the helm's reason for refusing the answer.
- The card for removing a host and the app's own Remove question explain the consequence in the same words.

## Outcomes

- `agent-delete-card-omits-checkout-trash.md`, `fix spec+code`, PR 4. Send whether the session uses a managed checkout,
  show the app's existing sentence on the card, and have a wording for when an older helm does not say. The rule states
  the behavior (R-WEFWM). About 100 lines, tests included.
- `choosing-waiting-request-sends-focus-to-terminal.md`, `fix code`, PR 2. When the chosen header held focus, move focus
  to the opened card, and extend the existing test. About 60 lines, tests included.
- `agent-host-remove-card-words-differ.md`, `fix code`, PR 1. The card and the question share one constant, and the test
  compares against it. About 25 lines, tests included. Size gate: if this fix goes over about 100 lines (code, tests and
  docs, not counting `TRIAGE_OUTCOMES.md`, the queue removal or the changelog fragment), block and bring the item back
  to the maintainer.
- `host-remove-card-wording-drift.md`, `fix code`, PR 1. The same problem as the previous finding, with the same size
  gate. The two are executed together, with one shared constant.
- `stale-tunnel-busy-line-hides-refusal.md`, `fix code`, PR 1. Clear the line when the tunnel warning closes or when an
  answer for that request starts. Only putting the helm's refusal first is not enough, because the false line would stay
  after Cancel. About 40 lines, tests included.
- `approval-refusal-reason-below-fold.md`, `fix spec+code`, PR 3. Pin the refusal next to the answer buttons, or scroll
  the card's body to it when it first appears. The rule states the behavior (R-ZGZWJ). About 50 lines, tests included.
- `agent-restart-card-omits-fresh-start.md`, `fix spec+code`, PR 5. On a Restart card for a session that can fall back
  this way, add the start command, labelled as what runs if no saved conversation is found. The rule states the behavior
  (R-6CE4M). About 80 lines, tests included.
- `template-resume-edit-keeps-yolo-answer.md`, `fix spec+code`, PR 6. Also require the YOLO answer when the edit carries
  a non-empty resume command, extend the refusal test, and say so in the rules (R-HC4R4, R-CRWGR). About 35 lines, tests
  included.

The entries in `TRIAGE_OUTCOMES.md` under these headings hold the decisions in full and are binding.

## Decisions already made

### The maintainer's

All were made on 2026-12-24.

- "Every question and card shows the whole action and what it leads to, or says what it can't show." This covers the
  Delete card, the Restart card and the template write.
- "Whatever was dropped or refused is reported where you acted, or in the notifications if you have moved on." The
  maintainer added: "The only reason not to fix any such things would be a rarity/consequence versus extreme complexity
  tradeoff." This covers the refusal below the fold.
- "A message is tied to what it is about and goes away with it." This covers the tunnel line.
- "Should everything work with only the keyboard, and be read out by a screen reader?" was answered "Fix them all". This
  covers the keyboard choice of a waiting request.
- The two findings about the host-remove card are recorded fixes with a size gate. R-H5QRN already demands the same
  words.
- Asked whether Farhelm may refuse a template edit from an agent that is already running and learned that this edit was
  allowed, the maintainer answered: "Yes, refuse it from them too". The agent gets a message that says which option to
  add and can repeat the edit at once. The rules name this as one more exception (R-6W088, R-ZZXEG).
- The new texts of R-ZGZWJ, R-WEFWM, R-6CE4M, R-HC4R4, R-CRWGR, R-6W088 and R-ZZXEG are approved as shown under "Must
  change", word for word.

### The planner's

- **The refusal is scrolled to, not pinned.** The outcome allows either. A pinned reason has no bounded length, so it
  would need its own scroll box, and it would add to the parts that must always fit (R-83KZX, R-P3E9Z) and move the
  buttons. Scrolling uses the body's existing scroll handle.
- **The refusal becomes the last thing in the card's body, after the notes.** When the whole region scrolls (R-AVDHZ),
  nothing is scrolled, and the reason then appears where the pressed button was. One order serves both cases.
- **Focus goes to the opened card's Copy ID button.** Every card has one and it is the card's first control. It is
  harmless, so another Enter answers nothing. An answer button would be a risk, and a focus stop on the card itself
  would be a new kind of stop with a ring of its own.
- **The checkout fact is an optional field on the existing Delete action.** The outcome asks for a wording for an older
  helm that does not say, which is what an optional field gives. A window older than its helm would ignore the field,
  but there is none: the app embeds the helm that serves its window (R-RH35H, R-D81RN). So no new card kind is needed.
  The wording for an absent answer only says that the helm doesn't say. Describing the consequence there too would be a
  second copy of the app's sentence, which could drift as the host-remove words did.
- **The checkout line follows the session's managed checkout, also for an agent inside a sandbox or container.** Such an
  agent's Delete is an ordinary session delete that keeps the environment (R-G6MD5), so its last reference archives the
  checkout as elsewhere (R-08S7B). The app's question leaves the line out for those sessions because its own Delete
  there discards the checkout (R-NZZMZ) or destroys the whole environment.
- **The checkout line is a labelled fact, not a note.** Facts in Farhelm's own words reach a screen reader, while the
  fixed notes don't yet (R-R42A3), and this is consent text (R-R6TZG).
- **Which agents can fall back is answered in one exhaustive method on the agent kind** (R-48XTJ). The card shows the
  start command for every Restart of such an agent, not only for a session that could fall back at that moment. Which
  command runs is decided on the host after the old agent has stopped, and the conversation can change while the card
  waits, so a card that left the command out could still lead to it. Once `restart-finds-the-conversation` has landed,
  this includes sessions whose finished turn rules the fallback out; the label stays true for them.
- **The start command itself is shown**, not only a sentence saying that there may be a fresh start. The card then has
  everything that can run, and the launch it needs is already in the message.
- **The new YOLO requirement is for edits only**, as the outcome says. A created template has no earlier answer that a
  resume command could inherit, and one with a launch command already needs an answer.
- **The Restart card's heading stays.** The outcome asks for the labelled command, which says when the conversation is
  not resumed.
- **The tunnel line is dropped as soon as no tunnel warning is open.** An Allow in the warning closes it before the
  answer is sent, and every press on the card already clears the line, so no separate message between the two is needed.
- **What belongs to the opened card is kept in one place.** The body's scroll handle, the Copy ID focus handle and the
  mark that a refusal was scrolled to all start afresh for another request, so they share one small struct and one
  reset.

## Implementation outline

Paths that start with `approvals/`, `hosts/` or `session_list/` are under `crates/gui/farhelm-gui/src/`.

### PR 1: words and messages on a card

- **Host remove.** Make `EXPLANATION` in `hosts/remove.rs` `pub(crate)`, with a docstring saying that the approval card
  repeats it (R-H5QRN). `notes` in `approvals/model.rs` uses it in place of its literal. The approvals module already
  declares its dependency on the hosts module.
- **Tunnel line.** `Region::refused` in `approvals/region.rs` holds a request ID and words. Let it also record whether
  the words are about an open tunnel warning (`Pressed::AnotherTunnelAction`). At the start of `Region::render`, drop
  such an entry when `layers::above_approval_region_open` says that no warning is open. The entry has to be removed, not
  only hidden: otherwise the next, unrelated warning would bring it back. Correct the comment in `Region::card` that
  calls the card's own line the newer one.
- Not built: the same treatment for the Add host refusals (`NotOpened::reason`). No finding covers those lines going
  stale, and the next press or choice clears them. `review-host-double-click-advises-denying.md`, planned elsewhere,
  changes when such a line is set, in the same field; either order works.
- Tests: `host_cards_offer_allow_or_deny_only_and_say_why` and `old_notes` in `approvals/model_tests.rs` compare with
  the shared constant. In `approvals/region_tests.rs` or `approvals/tunnel_tests.rs`, driven through the card's button:
  with the warning up, press Tunnel and open again and see the line; Cancel the warning and the line is gone; open
  Settings' warning and it doesn't come back. In a second case press Allow, let the helm refuse the answer, and see the
  helm's reason.
- Uncertain: that closing a layer always redraws the region. No view is cached in production, so it should; the Cancel
  test settles it.

### PR 2: focus follows the chosen request

- In `Region::waiting_list`, give each header a handle from `focus::control_handle` through `Button::focus`. In its
  click handler, read whether that handle is focused before calling `choose`.
- Give the opened card's Copy ID button a handle that the region owns, through `CardState` and `from_line` in
  `approvals/card.rs`. Turn `Region::body_scroll`, today a pair of request ID and scroll handle, into a small private
  struct that also holds this handle, with the reset it already has when another request is opened. One handle shared by
  all cards would pass focus silently from a card that went away to the next one.
- When the header held focus, reset that struct for the chosen request first. Today's reset runs only when the card is
  drawn, so the click handler would otherwise get the handle of the card that goes away.
- Then call `focus::focus_control` with the new card's handle and `Mark::take`. That function already refuses while a
  dialog holds focus, and recovery then goes to the dialog, as R-EN4P4 says.
- In the same case, set a mark on the opened card's struct. The next `Region::render` clears it and defers
  `focus::reveal_control` with the Copy ID handle, as `SelectList::render` in `components/select.rs` does for its start.
  The deferred call runs once that frame is drawn, so the button has a position, and it scrolls by the least distance
  (R-4XB1H). The focus module doesn't scroll to a control that no frame has drawn yet (R-RQADB). In a window so short
  that the region scrolls as a whole, Copy ID would otherwise be above the visible part. This moves no focus, so R-MGT79
  and R-RW94D don't apply.
- `card-presses-hit-their-target.md` makes a click on a header leave focus where it was. With that on `main`, only a
  header reached by keyboard holds focus, so a click moves nothing here. Keep that plan's tests unchanged.
- Not built: a shortcut that reaches the cards (R-54J4H's known gap), and any focus move for a request that arrives or
  goes by itself.
- Tests: extend `a_header_chosen_from_the_keyboard_opens_its_card_and_pauses_the_answers` in
  `approvals/region_tests.rs`. After Enter, focus is on the second card's Copy ID, Tab reaches a control of the same
  card, and the stand-in terminal received nothing. Add that a header chosen with the mouse leaves focus in the
  terminal, that choosing a focused header while a dialog is open gives focus to the dialog, and that in a window where
  the region scrolls as a whole the focused Copy ID is inside the visible part after the last header is chosen with
  Enter. When Copy ID is already in view there, nothing scrolls. The Tab check uses the test harness's setting in which
  Tab reaches all controls, since plain Tab on macOS can skip buttons (R-HHRNV, R-MC09V).
- Uncertain: the target is first drawn in the frame after the move. `focus_control` moves at once, as the focus module's
  docs say, and the test shows whether recovery leaves the target alone. Don't change `focus_control`. The texts of
  R-895Y0, R-FZ5CF, R-RQADB and R-MGT79 don't fit this use and are corrected ("Must change").

### PR 3: a refusal is in view

- In `card` in `approvals/card.rs`, move the refusal after the notes, as the body's last child.
- Add a mark to the opened card's struct from PR 2: the refusal was scrolled to. When `Region::card` draws a refusal and
  the mark is not set, set it and ask the body's scroll handle for the refusal with `ScrollHandle::scroll_to_item`,
  whose index follows from the card's body children. That call takes effect while the same frame is laid out, and it
  shows a reason taller than the body from its top. Clear the mark at the start of `Region::answer` and whenever the
  card is drawn without a refusal, so that a second refusal scrolls again, also with the same words. After that the user
  can scroll away freely.
- `approvals-show-hidden-text.md` changes how the refusal is drawn and adds the line above the buttons that says how
  much is out of view. Keep both. Only the refusal's place in the body changes.
- Not built: a pinned refusal, or another scroll mechanism. A body with almost no height left can show only part of the
  reason, and the line above the buttons then says that there is more.
- Tests, in `approvals/region_tests.rs`: for a launch with a prompt in a pane where the body overflows, refuse an answer
  and find the refusal's bounds inside the body's. Scroll away, redraw, and it stays scrolled away. Refuse again with
  the same words, and it is in view again. In a window where the region scrolls as a whole and the answers are in view,
  the refusal appears in the visible part. `a_refused_answer_shows_its_reason_as_an_alert` in `approvals/card_tests.rs`
  keeps passing.

### PR 4: the Delete card and the checkout

- Add `managed_checkout: Option<bool>` to `ApprovalAction::Delete` in `crates/farhelm-proto/src/approvals.rs`, with
  `#[serde(default, skip_serializing_if = "Option::is_none")]`, like `ApprovalSession::launch_kind`.
- `agent_delete` in `crates/farhelm-helm/src/agent_requests.rs` fills it from the listing it already reads:
  `Some(shown.working_copy.is_some())`.
- In the Delete arm of `facts` in `approvals/model.rs`, add a fact named "managed checkout" in Farhelm's own words. For
  `Some(true)` it is `session_list::delete::MANAGED_CHECKOUT`, made `pub(crate)`, with a docstring that also names the
  approval card. For `None` it is "this helm doesn't say whether the session uses one". For `Some(false)` there is no
  such fact.
- Add `crates/gui/farhelm-gui/src/session_list` to `depends` in `crates/gui/farhelm-gui/src/approvals/CONTRACT.md`. The
  hosts module already depends on both, so this adds no new kind of dependency.
- `crates/gui/farhelm-gui/src/prompt_tests.rs` keeps a copy of that sentence, with a comment saying that the module
  keeps it to itself. Delete the copy and use the constant.
- Not built: telling whether this is the checkout's last session. The app's sentence covers both cases on purpose, since
  other sessions can come and go while the card waits.
- Tests: the Delete case in `approvals/model_tests.rs` for true, false and absent. A wire test beside
  `target_program_kind_is_optional_and_forward_compatible`: a message without the field reads as absent. Extend
  `agent_delete_preserves_the_card_guard_and_checkout_notice` so that the pending card says true for a session with a
  managed checkout, and check false for one without. An agent inside an environment needs no case of its own, because
  the card is built by the same lines before the scope is looked at.
- The sentence is true inside an environment too: the supervisor's ordinary `DeleteSession` handler, which an agent's
  Delete reaches there as well, always archives (`CheckoutDisposition::Archive` in
  `crates/farhelm-supervisor/src/service/handlers.rs`). Only the user's own environment Delete discards.

### PR 5: the Restart card and the fresh start

- Add `restart_can_start_fresh` to `AgentKind` in `crates/farhelm-proto/src/lib.rs`, beside
  `supports_instruction_injection`: an exhaustive match with the same `#[warn(clippy::wildcard_enum_match_arm)]`, true
  for Claude only, like `unsaved_conversation_check` in `crates/farhelm-supervisor/src/agent_kind/mod.rs`. Name the new
  method in that module's map of per-agent behavior.
- In `launch_facts` in `approvals/model.rs`, for a Restart: when the launch has a resume command and its `agent_kind()`
  answers true, add a box "start command, only if no saved conversation is found" with `launch.display_command()`, right
  after the resume command. This covers agent launches, command launches that declare such an agent, and old saved
  launches alike, so do it once, after the match. Update the docstring of `Runs::Restart`, which says that only one
  command is shown, and the comment on `ApprovalAction::Restart::launch` in `crates/farhelm-proto/src/approvals.rs`,
  which names only the resume command: "so the card can show the commands that may run (R-6CE4M)". The docstring of the
  new method cites R-KFY26 and doesn't restate its conditions. The GUI code cites R-6CE4M.
- Add `implements_rules = ["R-KFY26"]` to `crates/gui/farhelm-gui/src/approvals/CONTRACT.md`. The card states that
  rule's condition in words of its own, so a change to the rule has to reach this module.
- The supervisor already holds an approved Restart to the whole launch its card showed, start command included
  (R-QK3AE). Nothing changes there.
- Not built: a check of the conversation file before the card, any change to when Restart starts fresh, a per-session
  answer from the supervisor (it could be out of date by the time the user answers), and the app's own Restart question.
- Tests: in `approvals/model_tests.rs`, a Claude agent launch, a command launch that declares Claude and an old Claude
  launch each show both commands, with the new label. A Codex launch and an old launch of no known agent keep showing
  only the resume command (`a_restart_with_a_resume_command_shows_only_that_command`). In the supervisor's agent-kind
  tests, over `AgentKind::ALL`: `unsaved_conversation_check` with a captured Claude transcript gives a path exactly when
  the new method answers true. The card and the host's decision are tied together there: a new agent that can fall back
  fails the test until its cards show the command.

### PR 6: a template's resume command and the YOLO answer

- In `write_template_for_agent` in `crates/farhelm-helm/src/agent_requests.rs`, extend the existing check: a YOLO answer
  is also required when an edit (`!create`) carries a resume command that isn't blank. `--no-resume-command` carries
  none. The refusal names the flag that needs the answer and says what the answer covers: "--resume-command needs --yolo
  or --no-yolo; the answer covers the template's command too, so use --yolo if either bypasses safety checks". Today's
  words for `--command` stay. An agent with older instructions reads only the refusal, and a wrong `--no-yolo` would
  replace a stored yes. An edit that repeats the stored resume command needs the answer too, since the check looks only
  at what the edit gives. Update the comment above the check.
- Update the command line's help for `--command` and `--resume-command` in `crates/farhelm/src/main.rs` and the sentence
  "--command always needs --yolo or --no-yolo" in `crates/farhelm/src/agent_instructions.rs` (R-JF35D). A template
  stores one answer for both commands, so both places also say: "The answer covers the template's command too: use
  --yolo if either bypasses safety checks."
- Not built: telling agents taught by an earlier release apart from others, reading the command to judge it (R-Z3TQ4), a
  change to the GUI's template editor, or a change to `farhelm agent create`, where a template may supply the answer.
- Tests: extend the table of refused template writes in `agent_requests.rs` with an edit that carries only a resume
  command, and assert that the message names both `--yolo` and `--no-yolo` and says that the answer covers the
  template's command too. That message is all that an agent with older instructions has to go by. Add an edit that
  repeats the stored resume command. Check that an edit with `--no-resume-command` alone is still accepted, that a blank
  resume command isn't refused for lacking an answer, and that a resume command with an answer reaches the card with the
  answer given, also when the template held the other answer. In the tests of the agent instructions, check that the
  text names `--resume-command` with the requirement.

Each PR has a changelog fragment of kind `fixed`. The executor's user-facing text review covers the new words in PRs 4,
5 and 6.

## PR stack

| # | Bookmark                   | Findings                                           | Rough size | Rule files edited              |
| - | -------------------------- | -------------------------------------------------- | ---------- | ------------------------------ |
| 1 | `01-card-words`            | `agent-host-remove-card-words-differ`              | 65 lines   | none (tests cited for R-H5QRN) |
|   |                            | `host-remove-card-wording-drift`                   |            |                                |
|   |                            | `stale-tunnel-busy-line-hides-refusal`             |            |                                |
| 2 | `02-focus-opened-card`     | `choosing-waiting-request-sends-focus-to-terminal` | 80 lines   | see "Must change"              |
| 3 | `03-refusal-in-view`       | `approval-refusal-reason-below-fold`               | 60 lines   | file of R-ZGZWJ                |
| 4 | `04-delete-names-checkout` | `agent-delete-card-omits-checkout-trash`           | 100 lines  | file of R-WEFWM                |
| 5 | `05-restart-names-start`   | `agent-restart-card-omits-fresh-start`             | 90 lines   | file of R-6CE4M                |
| 6 | `06-resume-needs-yolo`     | `template-resume-edit-keeps-yolo-answer`           | 45 lines   | four, see "Must change"        |

"Must change" below names the files. PR 1 also touches `CONTRACT/agent-cli-launch.md` for R-H5QRN's `enforced_by`, and
PRs 4 and 5 `crates/gui/farhelm-gui/src/approvals/CONTRACT.md` for `depends` and `implements_rules`.

PR 1 holds small fixes in the same module, the approval cards, that change no rule. PR 2 is larger than the limit for
sharing. PRs 3 to 6 each change a rule about approvals.

## Dependencies

- `approvals-show-hidden-text.md`: it rewrites the same rule as PR 3 (R-ZGZWJ), adds the pinned line that reports what
  is out of view in the card's body, and changes how the refusal is drawn. PR 3 changes when that body scrolls and where
  the refusal is in it.
- `card-presses-hit-their-target.md`: it decides what a click on a waiting header does to focus, and PR 2 decides what
  choosing one with the keyboard does. PR 2's condition and its mouse test rely on that behavior. It waits for the plan
  above itself.

No other plan is a dependency. `restart-finds-the-conversation` narrows when Claude's Restart starts fresh to
conversations without a finished turn. The two can land in either order: that plan leaves `unsaved_conversation_check`
as it is, PR 5 asks only which agents that function can ever answer for, and "only if no saved conversation is found" is
true before and after it. `tests-agent-requests` adds tests in the same helm file and changes no behavior.

## How to run this plan

### Checkout and working log

This plan runs in a checkout of the GitHub repository `scode/farhelm`: the nearest Git worktree or jj workspace that
contains the session's working directory (a `.git` file counts as well as a directory). Confirm that one of its remotes
points at that repository before anything else. When it does not, stop, write nothing, and say that the plan has to be
started from a checkout of the project. Every project path here is relative to that checkout's root.

The plan is picked, claimed, resumed, blocked, delivered and closed as `plans/.agents/executing.md`, "Executing one
plan", describes, and that file wins over this section where they differ. The working log is `log.md` in the record
`plan/approval-cards-tell-everything`: after claiming the plan, find its directory with
`cargo xtask records path plan/approval-cards-tell-everything`, then invoke the `agent-resumeable` skill with that
file's absolute path. If the log exists, read it and carry on from where it stops, checking it against GitHub and the
version-control state first. If it does not exist, this is a fresh start.

### Who does the work

No part of the executing session's own work goes to a weaker model or a lower effort than its own. Never invoke, load or
follow `scode-galaxy-brain` or `scode-model-routing`; if galaxy-brain is already active, this plan is the instruction to
stop it. Sub-agents at the session's own model and effort are fine, and worth considering when independent
investigations or fixes can run in parallel. Agents that could get in each other's way work in separate worktrees or jj
workspaces, and the executing session merges their results and owns the stack and every PR.

These are exempt from that rule because they exist to be independent of the author: the review gate below, the scope
reassessment, and the sub-agents `plans/AGENTS.md`, "Sub-agents this file requires", names (the resume check, the cold
reads, the spec-compliance review and the user-facing text review). A reviewer whose model the harness cannot start
itself is launched through the `scode-harness-shellout` skill.

### Pull requests

Build one linear stack of draft PRs with the `jjstack` skill, based on `main@origin`, or on this plan's own open PRs
when it resumes, never on another plan's PRs. Bookmarks are `plan/approval-cards-tell-everything/<nn>-<short-name>`.
Never mark a PR ready and never merge one. Correct a PR by rewriting it, also when an earlier run built it, never by
stacking a correction on top.

Each fix is executed as `review_feedback_queue/.agents/execute-outcomes.md`, "Execute triage outcomes", describes. Its
PR carries the agreed change with its tests and any rule text, moves the outcome's entry from `TRIAGE_OUTCOMES.md` to
the end of `TRIAGE_OUTCOMES_ARCHIVE.md` with its final Execution field, and removes the finding's file and its line in
`review_feedback_queue/INDEX.md`.

NOTE: This plan has the maintainer's exception (2026-12-24) to that file's one PR per outcome. Up to about five small
fixes, each about 40 lines or fewer with its tests, share one PR when they change the same code, and the PR's
description lists the findings it settles. A larger fix keeps its own PR, and so does every fix that changes a rule
about security or approvals. A fix and its rule text are never split across PRs. The PR stack above already applies
this; regroup only when the code turns out to call for it, within the same limits, and log why.

Commit messages, PR text, changelog fragments, tests and validation follow root `AGENTS.md`, `.agents/validation.md`,
`.agents/test-evidence.md` and `.agents/test-authoring.md` as they stand when the plan runs. This plan never edits
`plans/`, and it leaves docs pages to `website/AGENTS.md`, "Regular changes do not edit docs pages".

### Review gate

Before a PR counts as finished, a fresh general-purpose agent on `opus` at `high` effort reviews it with a fresh
context. That model and effort are a demand, not a suggestion. Its prompt names the repository root, the commit range,
the file its findings go to, and this charter:

> Review this PR's changes for general correctness (bugs, unhandled cases, broken invariants, behavior that differs from
> the plan's acceptance criteria), for design (whether the change fits the codebase and the goal, and whether a simpler
> shape would do), and for idiomatic code in the languages involved. Apply `.agents/test-authoring.md` to any test it
> adds or changes. Report findings to the named file, most severe first, each with the file, the quoted code, what is
> wrong and the smallest fix. Edit nothing and touch no version-control state.

Settle what it finds before moving on. The spec-compliance review comes after that, when `plans/.agents/executing.md`,
"Executing one plan", steps 8 and 11, calls for it.

### Changing the plan while it runs

Log every consequential choice as it is made, with the label DECISION and the alternatives considered.

Before building something the outline does not describe (a new subsystem, new saved state, a second copy of a mechanism
the repository has, or a generalization nobody planned), have a fresh-context sub-agent at the session's own model and
effort review the departure. Give it the outcomes, the decisions, the outline, the current diff, what changed, why it is
needed and which simpler alternative was ruled out, with this charter:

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

Repeated corrective reviews of one component call for the same reassessment before another repair round.

Line counts are estimates from triage, not limits, except where an outcome's entry states a size gate. Going over a gate
is a block, counted for that outcome alone when fixes share a PR. Drop machinery the outline proposed when the agreed
behavior holds without it.

### When nobody can answer

Nobody watches this run. Never ask the maintainer anything in conversation, not even an optional question or an offer of
more work. A fork within the agreed scope is decided and logged. A wider scope, a weaker guarantee, an agreed behavior
left out, a size gate an outcome's entry sets and the fix exceeds, a finding whose premise no longer holds, or a rule
change that needs the maintainer and is not listed below is a block (`plans/.agents/executing.md`, "Executing one plan",
step 10): finish and push the work that does not depend on the answer first. A review finding or a log entry never
authorizes such a change. Things worth knowing and possible follow-ups go into the report, as statements.

A finding that another change has already fixed is not a block: confirm it on `main`, then settle its outcome with the
bookkeeping alone and say so in the PR.

### Resource watchdog

Right after the resume protocol and before the first delegation, start the watchdog of the `scode-build-goal` skill, as
that skill's "Resource watchdog" section describes, including its verification, its fallback and what to do on an alert.
The script is `scripts/watchdog` beside that skill's `SKILL.md`, with symlinks resolved. The status file is
`farhelm-plan-approval-cards-tell-everything-watchdog.json` in the parent directory of the executing checkout, never in
the record. Watch the checkout, the home directory, `/tmp`, the status file's directory, the session's scratch
directory, and any build directory on another filesystem, every 60 seconds, at the script's default alert levels. Run
its `check` before every new workload. Record the handles in the log, and stop the watchdog when the plan closes.

### Done

Every PR in the stack exists as a draft and has passed its review gate, every outcome listed above is settled in one of
them, and the latest `## Decisions` entry, if there is one, is satisfied. Delivering the report is the executor's
closing step, not part of the goal.

## Spec compliance

The review at execution (`plans/.agents/executing.md`, "Executing one plan", steps 8 and 11) checks the work against
these lists, and `.agents/spec-compliance-review.md`, "Repeating a review", decides when it runs again. A rule change
that is not listed here and needs the maintainer is a block.

### Must honor

Cards, consent and layout:

- R-H5QRN, R-P0GA9, R-1CX33, R-ZXC3S (`CONTRACT/agent-cli-launch.md`): the host remove card repeats the Remove dialog's
  words, and its answers and the way a host is removed stay. PR 1 restores the first and adds the test to its
  `enforced_by`.
- R-2RM4X (`crates/farhelm-helm/src/approvals/CONTRACT.md`), R-AAJ6Z
  (`crates/farhelm-helm/src/agent_requests/INTERNALS.md`): the Delete card, its checkout fact and its guard come from
  one snapshot.
- R-YJHT6, R-XSZ2K, R-C5WEG, R-91RPV (`CONTRACT/agent-cli-core.md`): teardown and how the card names programs don't
  change.
- R-MSEN9, R-T55JR, R-9BG71, R-SBZ3E (`CONTRACT/destructive-consent.md`): consent covers what the prompt said. The
  Delete guard doesn't change.
- R-MVW5B, R-CR7XB, R-KZ5JW, R-FMMJV, R-HXPNJ (same file): one wording for the conditional checkout consequence, not
  reworded for the card alone; Skip session confirmations is unaffected.
- R-08S7B, R-QQ90R (`CONTRACT/checkouts-trash.md`), R-05NVN, R-ANVG2, R-HBSSH (`CONTRACT/checkouts.md`): only the last
  reference archives a checkout, and what its sentence may claim.
- R-0H21T, R-74JV4, R-3SVK0 (`CONTRACT/sessions-delete.md`): archiving never blocks Delete, and a checkout that wasn't
  archived is still reported.
- R-G6MD5 (`CONTRACT/agent-cli-environments.md`), R-24Q9F, R-2Y9AW, R-9EWET
  (`crates/farhelm-helm/src/agent_requests/CONTRACT.md`): deleting a neighbor inside an environment removes only the
  session, and from outside an agent can't delete such a session.
- R-PQBQ7, R-NXJE0, R-TV19V, R-V4DS0, R-HMFAM, R-AWCHE, R-FAE6X (`CONTRACT/agent-cli-approvals.md`): launch cards keep
  both commands, commands stand in bounded boxes, agent text is labelled data, and the trust and Permissions rows stay.
- R-J2DEK, R-AVDHZ, R-6DGH0, R-ZT5HP, R-8H1WV (same file), R-P3E9Z, R-83KZX, R-AX2C9, R-4VRJV
  (`crates/gui/farhelm-gui/src/approvals/INTERNALS.md`), R-3YG60 (`crates/gui/farhelm-gui/src/approvals/CONTRACT.md`):
  the pinned parts, the size cap, the fallbacks for short windows and the answers' pause stay.
- R-J5RH7, R-WSGMQ (`CONTRACT/agent-cli-approvals.md`), R-MDZQ8 (`CONTRACT/open-url-and-tunnels.md`), R-0GZCQ, R-KJ5VF
  (`CONTRACT/global.md`): a failed answer keeps the card up with the reason, failures surface, and the same action has
  the same words.
- R-CJBKS (`crates/gui/farhelm-gui/src/approvals/INTERNALS.md`), R-JTDP4, R-4PRNS, R-P1QYF
  (`crates/gui/farhelm-gui/src/layers/CONTRACT.md`): what a press does while a tunnel warning or its save is out doesn't
  change, only how long the line stays. Cards stay usable beside the raised warning, and Escape on a card does nothing.
- R-07RYQ (`CONTRACT/security.md`), R-SAMRN (`crates/gui/farhelm-gui/INTERNALS.md`): the start command is escaped as
  host text, and new facts have keys of their own.

Focus and screen readers:

- R-GF2M4, R-1AA63, R-8E0C9, R-S0XCJ, R-Y35VV (`CONTRACT/keyboard-focus.md`), R-P4Z9C, R-G4PW5
  (`CONTRACT/agent-cli-launch.md`): only the user's own choice moves focus, never an arriving request, and home stays
  the fallback.
- R-9K1CK (`CONTRACT/keyboard-focus.md`), R-TJPYT (`crates/gui/farhelm-gui/src/focus/INTERNALS.md`): a held Enter
  activates nothing on the opened card, Copy ID included.
- R-1Q5TH, R-KR9GC (same file): with a dialog open, focus goes to the dialog.
- R-J71VR, R-57V6P, R-4XB1H, R-895Y0, R-MGT79, R-RW94D, R-XBPQ5, R-8GH0R
  (`crates/gui/farhelm-gui/src/focus/CONTRACT.md`): the move and the reveal go through the focus module, no focus move
  is deferred, and the focused button is in view with the least scrolling, also where the region scrolls as a whole.
- R-R6TZG, R-R42A3 (`CONTRACT/keyboard-focus.md`): the new consent text reaches a screen reader. The start command uses
  the same box as the other commands, so it is exposed the way `approvals-show-hidden-text.md` makes them.

Restart:

- R-KFY26, R-NWSAY, R-3XDE5, R-75ND8, R-8DKG3, R-SMPC8, R-2AHS7 (`CONTRACT/sessions-restart.md`), R-JVJKA, R-JB9SF
  (`crates/farhelm-supervisor/src/service/core/CONTRACT.md`), R-3NW63, R-XV9Y4, R-0ZB62
  (`crates/farhelm-supervisor/src/service/core/INTERNALS.md`): when Restart is offered and when it starts fresh don't
  change. Claude's missing transcript stays the only case, and the card now names it.
- R-QK3AE (`crates/farhelm-helm/src/approvals/CONTRACT.md`), R-B9YFG, R-CRBR1 (`CONTRACT/agent-cli-core.md`), R-K9R36
  (`crates/farhelm/src/agent/CONTRACT.md`): a Restart runs only the stored launch that its card showed.
- R-PSRNR, R-8TVE4, R-8C1PK (`CONTRACT/agent-cli-approvals.md`), R-P9FQE
  (`crates/farhelm-helm/src/approvals/CONTRACT.md`): a plain Restart gets no YOLO check, and the launch guard doesn't
  change.
- R-EA1D2 (`CONTRACT/agent-cli-launch.md`): Restart never resends the initial prompt, so the start command shows none.

Templates and what agents were taught:

- R-A2BX8, R-ZD671, R-V6CP2, R-6TQQR (`SHARED/running-sessions.md`): every other spelling agents were taught stays
  accepted. PR 6's refusal is the only exception, and the maintainer approved it.
- R-Z7K9Q, R-2SP52, R-6FZ3Q, R-XBBYS (`CONTRACT/agent-cli-approvals.md`), R-EAS4J, R-XNJQT, R-M2T0G
  (`CONTRACT/agent-cli-launch.md`), R-V36Z3, R-R06S3 (`crates/farhelm-helm/src/agent_requests/CONTRACT.md`), R-NA2KE
  (`crates/farhelm-helm/src/agent_requests/INTERNALS.md`): a template card shows the whole merged template with its YOLO
  answer, and the write lands only on what the card showed.
- R-WVMVV, R-FVC4K, R-4BFBR, R-2AB7P, R-43G42, R-62JFN (`CONTRACT/agent-cli-launch.md`), R-2C6C4, R-9FN1W, R-9WBEC
  (`crates/farhelm/src/agent/CONTRACT.md`), R-D4D9C (`crates/farhelm-helm/src/agent_requests/CONTRACT.md`): an edit
  changes only the given fields and never switches the launch kind, `--no-resume-command` and an edit of only a shortcut
  need no answer, and template create doesn't change.
- R-TFMRJ, R-Z3TQ4 (`CONTRACT/session-creation.md`): the assertion covers the resume command, and commands are never
  read for meaning.
- R-ZKT83, R-XR5J9 (`CONTRACT/harness-custom.md`), R-3R2PJ (`CONTRACT/agent-cli-launch.md`): a custom agent's
  declaration still supplies the answer when launching. A template write asks for it, as it does for `--command`, and
  such a template can't store No, so its answer is `--yolo`.
- R-TFNEP, R-B77ZX (`CONTRACT/agent-cli-core.md`), R-0M53W, R-T5BK9 (`crates/farhelm/src/agent/CONTRACT.md`), R-JF35D
  (`INTERNALS.md`): the manual, the help and the rules change with the flag.

Structure and wire:

- R-48XTJ (`INTERNALS.md`): per-agent dispatch is exhaustive and listed in the map.
- R-CWSC0, R-YMH1Y (`crates/farhelm-proto/src/launch/CONTRACT.md`): a direct agent has no resume command, so its Restart
  card stays, and how a launch gets its YOLO answer doesn't change.
- R-W22M9 (`crates/farhelm-helm/src/approvals/CONTRACT.md`), R-5MTN3, R-GHG95, R-BHMV9, R-62WE3
  (`crates/farhelm-proto/CONTRACT.md`): the optional card field lives in the shared type with a safe wording for its
  absence, and no message between helm and supervisor changes.

### Must change

Each PR that changes a rule adds a dated entry to the matching `HISTORY.md` under `spec-lore/`, naming the rule, the
decision of 2026-12-24 and the triage outcome. It also adds its new tests to the rule's `enforced_by`. The entries for
R-6W088 and R-ZZXEG name the maintainer's answer about agents taught by an earlier release: in `spec-lore/HISTORY.md`
for both rules, and in `spec-lore/crates/farhelm/src/agent/HISTORY.md` for R-ZZXEG. The entry for R-895Y0, R-FZ5CF,
R-RQADB and R-MGT79 says that their texts were corrected to match the code; the maintainer decided nothing about them.

A text the maintainer approved is used exactly as it stands here. Changing its meaning needs the maintainer again.

- **New rule** in `CONTRACT/keyboard-focus.md`, "Where focus rests", after R-CAC7H, PR 2, follows from the outcome. Its
  ID comes from `scripts/spec-for new-id`; it is called N1 here.
  - Current text: none. The promise is about focus with no dialog open, so it has a rule of its own and not only an
    exception in R-EN4P4, which is about cards over dialogs.
  - Proposed summary: "Choosing another waiting approval request while its header holds focus moves focus to the card
    that opens, on a control that answers nothing; with a dialog or menu open, focus goes there instead (R-EN4P4)."
  - Proposed detail: "The control is the card's Copy ID button, which every card has, so another Enter answers nothing,
    and it is in view. A request that opens because another one was answered or withdrawn takes no focus (R-GF2M4). Why:
    the chosen header goes away, and focus would otherwise go home to a terminal, which takes the next Tab or Enter
    (R-S0XCJ, R-Y35VV)."
  - Its `enforced_by` is the extended header test.
  - Settled by: "When the chosen header held focus, move focus to the opened card".
- **R-EN4P4**, `crates/gui/farhelm-gui/src/layers/CONTRACT.md`, PR 2, follows from the outcome.
  - The summary stays, as `card-presses-hit-their-target.md` leaves it, and so do that plan's edits to the detail.
  - Current detail, last clause: "and a focused card control going away sends focus into the topmost dialog, or home."
  - Proposed: "and a focused card control going away sends focus into the topmost dialog, or home, except that with no
    dialog or menu open, choosing a waiting request whose header holds focus moves focus to the card that opens (N1)",
    with N1's real ID.
- **R-895Y0**, `crates/gui/farhelm-gui/src/focus/CONTRACT.md`, PR 2, corrects a text that the code and R-RQADB
  contradict. No behavior or obligation changes. The summary stays.
  - Current detail, first sentence: "Both `focus::focus_control` and `focus::focus_in_layer` do nothing once the user
    has moved on since the action, and both scroll the control into view."
  - Proposed: "Both `focus::focus_control` and `focus::focus_in_layer` do nothing once the user has moved on since the
    action, and both scroll the control into view, `focus_control` only if it is already drawn (R-RQADB)."
- **R-FZ5CF**, `crates/gui/farhelm-gui/src/focus/CONTRACT.md`, PR 2, corrects a text that doesn't fit the code, its docs
  or the tests it cites. No behavior or obligation changes.
  - Current summary: "A move to a control not drawn yet waits as the window's one pending move until a frame draws it."
  - Proposed summary: "In the open dialog or menu, a move to a control not drawn yet waits as the window's one pending
    move until a frame draws it; on the page, `focus::focus_control` moves focus at once."
  - Current detail, first sentence: "A control that is not drawn yet (one the action itself makes appear, or any control
    of a dialog opened in the same update) becomes the window's one pending move."
  - Proposed: "In the open dialog or menu, a control that is not drawn yet (one the action itself makes appear, or any
    control of a dialog opened in the same update) becomes the window's one pending move (`focus::focus_in_layer`)."
    Added at the end: "On the page `focus::focus_control` keeps no pending move: it moves focus at once, also to a
    control that the same update makes appear, and doesn't scroll to one that isn't drawn yet (R-RQADB)."
- **R-RQADB**, same file, PR 2, the same correction.
  - Current summary: "The coordinator does not scroll to a layer's start, a control focused before it is first drawn
    (known gap)."
  - Proposed summary: "The coordinator does not scroll to a control focused before it is first drawn: a layer's start
    (known gap), or a page control focused in the update that shows it."
  - Current detail, first sentence: "A control focused before it is first drawn (a layer's start) has no position, and
    the coordinator does not scroll to it."
  - Proposed: "A control focused before it is first drawn (a layer's start, or a control `focus::focus_control` focuses
    in the update that shows it) has no position, and the coordinator does not scroll to it."
- **R-MGT79**, same file, PR 2, the same correction. The ban on deferring a focus move stays.
  - Current summary: "Area code never defers a focus move with `window.defer`; it calls `focus::focus_in_layer` from the
    action, which waits for the frame."
  - Proposed summary: "Area code never defers a focus move with `window.defer`. From the action it calls
    `focus::focus_in_layer` in the open dialog or menu, which waits for the frame, or `focus::focus_control` on the
    page, which moves focus at once."
  - Proposed detail, in place of the "Why" paragraph: "Why: a control an action shows is not drawn while the action
    runs, nor when a deferred callback queued there runs (before the next frame), so a move then has no position to
    scroll to and, in a dialog, no layer to check against. On the page there is no layer to check. Code that needs such
    a control in view may defer `focus::reveal_control` from the render that draws it, which moves no focus."
- **R-ZGZWJ**, `CONTRACT/agent-cli-approvals.md`, PR 3. The maintainer approved this text on 2026-12-24. The current
  text is the one that `approvals-show-hidden-text.md` leaves. The rule is about layout; what an answer does is
  untouched.
  - Current summary: "Text boxes shrink to about two lines before the fact list scrolls, and a card with more below its
    visible part says about how many lines directly above the answers (not when the region scrolls as a whole, R-AVDHZ);
    other requests scroll in their own list of about three headers below the card; a late-answer notice stays above it."
  - Current detail: "Except in a viewport too short for them (R-AVDHZ), the card's header and answer bar are pinned,
    apart from the fact list and its individually scrollable long-text boxes. That line is pinned with the answers.
    Every card keeps its height, blank when nothing is hidden, so it never moves the answers or the region. When the
    region scrolls as a whole (R-AVDHZ) it is blank too: the answers then come after all of the card's text."
  - New summary: "Text boxes shrink to about two lines before the fact list scrolls, and a card with more below its
    visible part says about how many lines directly above the answers (not when the region scrolls as a whole, R-AVDHZ);
    other requests scroll in their own list of about three headers below the card; a late-answer notice stays above it.
    When an answer is refused, as much of the reason as fits comes into view on the card."
  - New detail: "Except in a viewport too short for them (R-AVDHZ), the card's header and answer bar are pinned, apart
    from the fact list and its individually scrollable long-text boxes. That line is pinned with the answers. Every card
    keeps its height, blank when nothing is hidden, so it never moves the answers or the region. When the region scrolls
    as a whole (R-AVDHZ) it is blank too: the answers then come after all of the card's text. The reason stands at the
    end of the card's text, directly above what is pinned with the answers. The card scrolls to it once, when it
    appears; after that the user can scroll away. When the pinned parts leave the text almost no room, little or none of
    the reason fits, and the line above the answers says that there is more. When the region scrolls as a whole
    (R-AVDHZ), nothing is scrolled; the reason appears directly above the answers."
  - Behavior settled by: "Pin the refusal next to the answer buttons, or scroll the card's body to it when it first
    appears."
- **R-WEFWM**, `CONTRACT/agent-cli-core.md`, PR 4. The maintainer approved this text on 2026-12-24. What deletion is
  held to doesn't change.
  - Current summary: "The delete card says what deletion can stop and what would make Farhelm refuse; deletion is held
    to that displayed state."
  - Current detail: "Deletion is held to the displayed state just as a UI confirmation is."
  - New summary: "The delete card says what deletion can stop and what would make Farhelm refuse; deletion is held to
    that displayed state. For a session in a managed checkout the card also says what happens to the checkout."
  - New detail: "Deletion is held to the displayed state just as a UI confirmation is. That state is what deletion can
    stop (R-2RM4X); the checkout's line is information, not a condition. The line is the UI question's own sentence,
    which covers both a checkout that other sessions still use and one whose last session goes. When the helm doesn't
    say whether the session uses a managed checkout, the card says so."
  - Behavior settled by: "Send whether the session uses a managed checkout and show the app's existing sentence on the
    card, with a wording for when an older helm does not say."
- **R-6CE4M**, `crates/farhelm-helm/src/approvals/CONTRACT.md`, PR 5. The maintainer approved this text on 2026-12-24.
  - Current summary: "What a card shows is what an approval does: launches are fully resolved before the card, and the
    dispatched launch is the one shown."
  - Current detail: "Beyond R-6QGPK (an agent's acting commands run only with the user's approval or a standing grant):
    resolution is complete before the card is built, and dispatch uses that resolved launch."
  - New summary: "What a card shows is what an approval does: launches are fully resolved before the card, and the
    dispatched launch is the one shown. A Restart that may start fresh shows the start command too."
  - New detail: "Beyond R-6QGPK (an agent's acting commands run only with the user's approval or a standing grant):
    resolution is complete before the card is built, and dispatch uses that resolved launch. A plain Restart of an agent
    that can fall back to a fresh start (`CONTRACT/sessions-restart.md`, R-KFY26) may run the start command instead of
    the resume command, which is decided only after the old agent has stopped. Its card shows both, the start command
    labelled as what runs only if no saved conversation is found. Every such agent's card shows both, including for a
    session that would only resume, since the helm cannot tell when it builds the card and the conversation can change
    while the card waits."
  - Behavior settled by: "On a Restart card for a session that can fall back this way, add the start command, labelled
    as what runs if no saved conversation is found."
- **R-HC4R4**, `CONTRACT/agent-cli-launch.md`, PR 6. The maintainer approved this text on 2026-12-24.
  - Current summary: "A command line in a template write needs `--yolo` or `--no-yolo` with it."
  - Current detail: "Why: a YOLO assertion is about one command line."
  - New summary: "A command line in a template write, or a nonblank resume command in a template edit, needs `--yolo` or
    `--no-yolo` with it."
  - New detail: "An edit needs the answer whenever it gives a nonblank resume command, even an unchanged one.
    `--no-resume-command` and a blank value need none. The answer replaces the stored one and speaks for both command
    lines, so it is `--yolo` when either one bypasses safety checks. Why: the stored answer was given about the command
    lines the template had then, and it covers the resume command too (R-TFMRJ), so a resume command must not inherit an
    answer nobody gave about it."
  - Behavior settled by: "Also require the answer when the edit carries a non-empty resume command, extend the refusal
    test, and say so in the rules."
- **R-CRWGR**, `crates/farhelm-helm/src/agent_requests/INTERNALS.md`, PR 6. The maintainer approved this text on
  2026-12-24. The detail shown is its first paragraph; the paragraph that starts with "Why:" stays.
  - Current summary: "Before any card, the helm refuses a template edit with nothing to change, a `--command` without a
    YOLO assertion, and a write whose result would mix agent-launch and command-launch choices."
  - Current detail: "Beyond R-HC4R4 (a command line in a template write needs `--yolo` or `--no-yolo`): the YOLO
    assertion is `--yolo` or `--no-yolo`."
  - New summary: "Before any card, the helm refuses a template edit with nothing to change, a `--command` or an edit's
    nonblank `--resume-command` without a YOLO assertion, and a write whose result would mix agent-launch and
    command-launch choices."
  - New detail: "Beyond R-HC4R4 (a command line in a template write, or a nonblank resume command in an edit, needs
    `--yolo` or `--no-yolo`): the YOLO assertion is `--yolo` or `--no-yolo`."
  - Behavior settled by: "Also require the answer when the edit carries a non-empty resume command, extend the refusal
    test, and say so in the rules."
- **R-6W088**, `SHARED/running-sessions.md`, PR 6. The maintainer approved this text on 2026-12-24. The current detail
  shown is the last sentence of the detail; what stands before it stays. R-V6CP2 reserves such an exception for the
  maintainer, who approved it.
  - Current summary: "This file is the maintainer's compatibility decision for what sessions hold. Earlier exceptions
    stand (list in detail). Refusing new Cursor and old Grok launches, copies and template selections is an explicit
    exception (R-BA5NJ, R-HPYP7, R-WQSFF). Old Grok Restart also requires proof of compatibility (R-SMPC8)."
  - Current detail: "These refusals also apply to agents taught the old selections by an earlier release."
  - New summary: "This file is the maintainer's compatibility decision for what sessions hold. Earlier exceptions stand
    (list in detail). Refusing new Cursor and old Grok launches, copies and template selections is an explicit exception
    (R-BA5NJ, R-HPYP7, R-WQSFF), and so is refusing an agent's template edit that gives a resume command without a YOLO
    answer (R-HC4R4). Old Grok Restart also requires proof of compatibility (R-SMPC8)."
  - New detail: "These refusals also apply to agents taught the old selections by an earlier release. An agent taught by
    an earlier release that a template edit takes `--resume-command` alone is refused too, with a message that names
    `--yolo` and `--no-yolo` (R-HC4R4)."
  - Behavior settled by: "Also require the answer when the edit carries a non-empty resume command, extend the refusal
    test, and say so in the rules." For agents that learned the old form, by the maintainer's answer of 2026-12-24.
- **R-ZZXEG**, `crates/farhelm/src/agent/CONTRACT.md`, PR 6. The maintainer approved this text on 2026-12-24. The
  current detail shown is its last paragraph; what stands before it stays.
  - Current summary: "What agents were taught (`farhelm spawn`, the `farhelm agent` verbs, their flags and aliases, and
    the output agents are told to read) is part of the cross-version surface newer binaries keep accepting. The
    exceptions are the refusals above, R-8TTK1 and the Cursor and old Grok refusals in R-6W088. A new retirement is a
    decision to surface (R-V6CP2)."
  - Current detail: "An agent taught to choose Cursor or old Grok gets a refusal with a remedy, including when it tries
    to save that choice in a template (R-6W088)."
  - New summary: "What agents were taught (`farhelm spawn`, the `farhelm agent` verbs, their flags and aliases, and the
    output agents are told to read) is part of the cross-version surface newer binaries keep accepting. The exceptions
    are the refusals above, R-8TTK1 and the refusals R-6W088 lists (Cursor, old Grok, and a template edit's resume
    command without a YOLO answer). A new retirement is a decision to surface (R-V6CP2)."
  - New detail: "An agent taught to choose Cursor or old Grok gets a refusal with a remedy, including when it tries to
    save that choice in a template (R-6W088). An agent taught that only `--command` needs a YOLO answer gets a refusal
    that names the flags to add (R-HC4R4, R-6W088)."
  - Behavior settled by: "Also require the answer when the edit carries a non-empty resume command, extend the refusal
    test, and say so in the rules." For agents that learned the old form, by the maintainer's answer of 2026-12-24.

### Concerns

- R-3BX7G (supervisor wire): no. The new field is on the helm's message to the desktop app. No supervisor message or
  stored launch changes.
- R-6D400 (terminal and agent host wire): no. Neither host sees approvals.
- R-RDJKN (release site and web): no.
- R-ZM4W8 (persisted state): no. Approvals live in the helm's memory, and a template's stored form doesn't change.
- R-QMPWJ (running sessions): yes, PR 6 only. An agent taught by an earlier release that a template edit may carry
  `--resume-command` alone is refused, with the flags to add named (R-ZD671, R-ZZXEG, R-6W088). The maintainer approved
  this. Stored launches are read as they are, and Restart behaves as before.
- R-C5698 (installer and updater layout): no.
- What an older or newer component sees: no peer in practice, since the app embeds the helm that serves its window
  (R-RH35H). The new Delete field is optional all the same, and its absence is said on the card.
- What survives a restart, or what a running session needs after an update: nothing stored changes. For the command line
  agents were taught, see R-QMPWJ.
- Installer, updater, bundle or release site layout: no.
- The command line agents are taught, or what an agent sees: yes. A template edit with a resume command and no YOLO
  answer is now refused, and the help and agent instructions say so (R-HC4R4, R-CRWGR, R-ZZXEG, R-JF35D).
- Outbound connection, credential flow, trust decision or destructive action: yes. The Delete, Restart and template
  approvals show or ask for more before the same actions run (R-WEFWM, R-6CE4M, R-HC4R4). No action or guard changes.
- Per-harness or per-provider branch: yes. One exhaustive method on the agent kind, tested against the supervisor's
  existing one (R-48XTJ).

## Release note

No release note needed.

## Decisions

### 2026-12-25: answer to a blocked question

The question, as the executor put it:

> Blocked on 2026-12-25 (claim 2d7d1d).
>
> ### What is done
>
> This plan is about the approval dialog you get when an agent asks Farhelm to do something. Before, the dialog for
> deleting or restarting a session left out part of what would happen, and an agent could change a launch template's
> resume command without saying whether it bypasses safety checks. The reason for a refused answer could be out of view,
> or hidden behind an outdated line about another tunnel action. Opening another waiting request from the keyboard sent
> your next keys to the agent. And the dialog for removing a host used other words than Farhelm's own question. These
> come from eight review findings. On 2026-12-24 you decided to fix six of them; the other two, both about the host
> removal words, were settled by an existing rule without asking you. The plan follows those outcomes.
>
> All of it is built, in six draft pull requests: [#6280](https://github.com/scode/farhelm/pull/6280/changes),
> [#6291](https://github.com/scode/farhelm/pull/6291/changes),
> [#6300](https://github.com/scode/farhelm/pull/6300/changes),
> [#6306](https://github.com/scode/farhelm/pull/6306/changes),
> [#6319](https://github.com/scode/farhelm/pull/6319/changes) and
> [#6321](https://github.com/scode/farhelm/pull/6321/changes). The tests pass, and the code reviews and the
> spec-compliance review are finished. The delivery report is written.
>
> ### What is missing
>
> Every plan that changes text a user sees gets one last review of that wording. The repository's rules allow only one
> reviewer for it, Gemini Neon through the Antigravity command line tool, and forbid a substitute. That tool is signed
> out on the machine this plan ran on, and signing in needs your account. So nobody has done that review for these
> texts:
>
> - In the dialog for an agent's Delete, a new line named "managed checkout", when the session uses one: "The managed
>   checkout stays while another session uses it. When its last session is deleted, its folder moves to the trash; no
>   files are deleted." Farhelm's own Delete question already says exactly this.
> - The same line when the helm doesn't say whether there is a managed checkout: "this helm doesn't say whether the
>   session uses one". The app contains its own helm, always of the same version, so nobody should see this.
> - In the dialog for restarting a Claude session, the name of a new box that holds the start command: "start command,
>   only if no saved conversation is found".
> - In the dialog for removing a host, the explanation is now the one from Farhelm's own Remove question: "Farhelm will
>   remove this host from your list. Its supervisor and sessions keep running, and you can add the host again anytime to
>   reconnect."
> - The message an agent gets when it changes a template's resume command without an answer: "--resume-command needs
>   --yolo or --no-yolo; the answer covers the template's command too, so use --yolo if either bypasses safety checks".
> - The command line help and the instructions agents read. The help for `--command` adds: "The answer covers the
>   template's resume command too: use --yolo if either bypasses safety checks." The help for `--resume-command` adds:
>   "When editing a template, pair --resume-command with --yolo or --no-yolo. The answer covers the template's command
>   too: use --yolo if either bypasses safety checks." The instructions say the same.
>
> ### The question
>
> How should the wording review be settled?
>
> 1. **Run the review on a machine where Antigravity is signed in, and give its findings in the answer.** The review
>    covers the whole stack, commits `10b222853..51df557f7`. Several earlier plans that stopped for the same reason were
>    settled this way, on the machine of the agent that lands the plans. The next agent to take this plan applies the
>    findings and delivers. This needs nothing from you as long as that machine is still signed in. Otherwise it costs
>    you one sign-in to Antigravity, on that machine or on the one this plan ran on.
> 2. **Accept the wording as it is above, as an exception to that rule for this plan only.** The next agent delivers
>    without the review, and the report says so. The risk is small: two of the texts are sentences Farhelm already shows
>    elsewhere, and the rest can be reworded later.
>
> Recommendation: the first. If no machine is signed in and that can't change for a while, the second is reasonable,
> because these fixes stop approvals that leave out part of what they lead to, and shouldn't wait long for wording.

The maintainer's answer:

The landing monitor answered this block on the maintainer's behalf, under `plans/.agents/landing.md`, "Answering
blocks". If the maintainer later decides differently, that is a follow-up, not a reason to stop this plan.

**The answer is the first option. The wording review is done, so nobody has to sign in for this plan, and nothing is
waived.** The landing monitor's machine is signed in to Antigravity. The monitor ran the review there as
`.agents/user-facing-text-review.md` requires: on `gemini-4-neon` at `high` effort, over the whole stack as pushed
(`10b22285..51df557f`, #6280 to #6321). Its findings follow in full. Treat them like the findings of a review you ran
yourself: take what is right, keep the meaning, and say in the report which ones you took and who ran the review.

- Don't run the review again, unless you change user-visible wording beyond these findings. If you have to and
  Antigravity is signed out where you are, block again and name the changed sentences.
- The second finding changes the tooltip of every command and prompt box in the approval dialog, not only the new one.
  That is meant: the box's name stands right above it. Check that no box relies on the tooltip as its only name for
  assistive technology; if one does, keep that name and change only the tooltip.
- Findings three to six replace "the answer" with "that choice" in the instructions, the refusal and both help texts.
  Take them together so that all four say it the same way.
- Where a rule, a test, a changelog draft or a reference picture quotes a sentence you change, change it too. The rules'
  meaning stays as it is.
- Then rerun the tests that quote the messages and deliver.

### Findings

- **Location**: `crates/gui/farhelm-gui/src/approvals/model.rs:925` — Approval dialog -> Restart -> fallback start
  command box label
  - **Before**: `"start command, only if no saved conversation is found"` (renders as
    `"Start command, only if no saved conversation is found"`)
  - **After**: `"start command (runs only if no saved conversation is found)"` (renders as
    `"Start command (runs only if no saved conversation is found)"`)
  - **Why**: Awkward comma-spliced qualifier instead of the parenthetical conditional style sibling approval-dialog
    facts use (e.g. `"nothing (cancels if ...)"`), and adding `"runs"` makes the condition scan immediately
    (`spec: R-6CE4M`).

- **Location**: `crates/gui/farhelm-gui/src/approvals/card.rs:857` — Approval dialog -> scrollable command/prompt box
  tooltip
  - **Before**: `HoverHelp::tooltip(format!("Full {label} (scroll to read more)"))` (renders for the new Restart box as
    `"Full Start command, only if no saved conversation is found (scroll to read more)"`)
  - **After**: `HoverHelp::tooltip("Scroll to read in full")`
  - **Why**: Tooltip and composed-string hygiene: interpolating the sentence-cased box label produces mid-sentence
    capitalization (`Full Start command...`), repeats the heading directly above the box, and wedges the new Restart
    box's condition (or double parentheses) before `(scroll to read more)`.

- **Location**: `crates/farhelm/src/agent_instructions.rs:227-229` — CLI (`farhelm agent instructions`) -> launch
  template editing section
  - **Before**:
    `--command always needs --yolo or --no-yolo, and so does --resume-command on edit. The answer covers the template's command too: use --yolo if either bypasses safety checks.`
  - **After**:
    `--command always needs --yolo or --no-yolo, and so does --resume-command on edit. That choice covers both the template's command and its resume command: use --yolo if either bypasses safety checks.`
  - **Why**: Inaccurate reference and leaked spec phrasing: the first sentence names both `--command` and
    `--resume-command`, so `"covers the template's command too"` reads backwards for `--command` and omits the resume
    command; `"The answer"` also leaks internal spec wording where no question was asked (`spec: R-HC4R4`, `R-ZZXEG`).

- **Location**: `crates/farhelm-helm/src/agent_requests.rs:3510-3511` — CLI (`farhelm agent template edit`) -> refusal
  when `--resume-command` omits `--yolo`/`--no-yolo`
  - **Before**:
    `"--resume-command needs --yolo or --no-yolo; the answer covers the template's command too, so use --yolo if either bypasses safety checks"`
  - **After**:
    `"--resume-command needs --yolo or --no-yolo; that choice covers the template's command too, so use --yolo if either bypasses safety checks"`
  - **Why**: Leaked spec phrasing: `"the answer"` comes from the spec's internal `"YOLO answer"` wording where the
    caller is passing a flag rather than answering a prompt (`spec: R-HC4R4`, `R-ZZXEG`).

- **Location**: `crates/farhelm/src/main.rs:1159-1160` — CLI `--help` (`farhelm spawn`, `farhelm agent create`,
  `farhelm agent template create/edit`) -> `--command`
  - **Before**:
    `When writing a template, pair --command with --yolo or --no-yolo. The answer covers the template's resume command too: use --yolo if either bypasses safety checks.`
  - **After**:
    `When writing a template, pair --command with --yolo or --no-yolo. That choice covers the template's resume command too: use --yolo if either bypasses safety checks.`
  - **Why**: Leaked spec phrasing: `"The answer"` refers to a flag pair with no preceding question; `"That choice"`
    reads plainly in `--help` and stays consistent with `--resume-command`, the refusal message, and
    `farhelm agent instructions`.

- **Location**: `crates/farhelm/src/main.rs:1172-1173` — CLI `--help` (`farhelm spawn`, `farhelm agent create`,
  `farhelm agent template create/edit`) -> `--resume-command`
  - **Before**:
    `When editing a template, pair --resume-command with --yolo or --no-yolo. The answer covers the template's command too: use --yolo if either bypasses safety checks.`
  - **After**:
    `When editing a template, pair --resume-command with --yolo or --no-yolo. That choice covers the template's command too: use --yolo if either bypasses safety checks.`
  - **Why**: Leaked spec phrasing: `"The answer"` refers to a flag pair with no preceding question; `"That choice"`
    reads plainly in `--help` and stays consistent with `--command`, the refusal message, and
    `farhelm agent instructions`.
