# Typing in the Farhelm interface does what the screen says

Keys and pastes in Farhelm's text boxes do only what they are for: copying copies, pasted text stays editable, and a
paste that comes too late says so. Hover help and link addresses in a transcript stay while you type or cross a link.

## Goal

- With the pointer resting on a link in an agent's transcript, pressing a key does not count as the pointer leaving. The
  link's address still goes away on Escape and stays away until the pointer leaves the link; after any other key the
  link under a resting pointer is still followed when rows move, and a refused click's explanation stays above the
  approval cards.
- A transcript line, a drawer title and a table's arrows show their hover help again after the pointer crossed a link in
  the line, or after the table was panned to its end and back. While a link is under the pointer, the line's help is not
  shown.
- With a block selection whose top line is empty, Ctrl+C in an agent's message box copies the selected text and keeps
  the draft, and Cmd+X in the session launcher cuts instead of starting a template sequence.
- On Linux, Ctrl+Insert in an agent's message box only copies. With nothing selected there it neither clears the draft
  nor stops the agent.
- Text whose paste finishes after the agent's session has closed is not put into the hidden draft. Farhelm says that it
  was not added, and leaves the clipboard alone.
- Pasting text with Windows line endings into a growing text box, such as the first message in the launcher or in a
  template, gives ordinary line breaks.
- A first message, or a template field, that the user has typed or pasted into stays editable when it holds hidden
  characters, and shows each one as a code such as `<U+200D>` as soon as it arrives. This holds for every text field of
  the template editor but a custom agent's effort, also while a quote in it is still open. A loaded value that nobody
  has touched still shows as read-only when it holds one.

## Outcomes

- `trailing-direct-agent-scroller-missing-hover-modality.md` (`fix code`, PR 1): set the same hover mode as the terminal
  on the transcript, with tests that press a real key while the pointer rests on a link. **Size gate**: if the diff goes
  over about 100 lines (code, tests and docs, not counting `TRIAGE_OUTCOMES.md`, the queue removal or the changelog
  fragment), execution blocks and brings the item back to the maintainer.
- `transcript-help-gone-after-crossing-link.md` (`fix code`, PR 2): always attach the hover listener and let the help be
  empty while a link is under the pointer; one test for lines and one for table arrows. No size gate.
- `block-selection-with-empty-top-row-ignored.md` (`fix code`, PR 3): treat the selection as empty only when every
  selection is empty, and add a multi-line case to the tests of both keys. **Size gate**: the same as above, over about
  100 lines, counted for this outcome alone.
- `ctrl-insert-interrupts-direct-agent.md` (`fix code`, PR 3): act only when the key pressed was Ctrl+C, as on the Mac,
  or bind Ctrl+Insert in text fields to an action that only copies; check the Edit menu's Copy with it. No size gate.
- `trailing-direct-agent-async-text-paste-closed.md` (`fix code`, PR 5): don't put a paste that finishes after the view
  has closed into the hidden draft; the text stays on the clipboard, and Farhelm says that it wasn't pasted. One test.
  No size gate.
- `pasted-line-endings-lock-prompt.md` (`fix spec+code`, PR 4): turn Windows line endings into plain ones on paste, keep
  a field the user is editing editable with hidden characters shown as codes, and lock only a loaded value nobody has
  touched. The rules (R-C4JRZ, R-FFS9P) state the behavior. No size gate.
- `trailing-template-editor-paste-leaves-hidden-chars-unescaped.md` (`fix code`, PR 4): switch a template field to its
  escaped form as soon as hidden characters arrive. No size gate.

The entries in `TRIAGE_OUTCOMES.md` under these headings hold the decisions in full and are binding.

## Decisions already made

The maintainer's, from the triage of 2026-12-24:

- "Your last choice wins, Launch waits for or includes what you see being filled in, and focus and typed text stay where
  they are" (pasted line endings).
- "Fix all": every question and card shows the whole action, or says what it can't show (hidden characters pasted into a
  template field).
- "Go with the council's opinion" on ignoring stray input: Ctrl+Insert and the late paste are fixed.
- "A message is tied to what it is about and goes away with it" (transcript help).
- The transcript's hover mode and the block selection were recorded without asking, because a rule already states the
  behavior.
- A code that the user types by hand in the launcher's editable fields stands for its character (2026-11-18, extended to
  the folder and two name fields on 2026-12-24).
- 2026-12-24, `typed-code-in-message`: when a first message or a template field contains a code such as `<U+200B>` as
  ordinary text, should editing the field turn it into the hidden character it names? The maintainer chose "Yes, as in
  the launcher's other fields".

The planner's:

- The two outcomes about hidden characters share PR 4. The first says to decide it with the second, and both change
  `Editor::typed`. The escaped form that the second asks for is the editable one, because the first says that a field
  the user is editing stays editable. This is not a grouping of small fixes, and so no departure from "a larger fix
  keeps its own PR": the first outcome's own change to the template editor is the second one's whole fix, and neither
  can be built without the other.
- Ctrl+C is recognized by its key on Linux as on the Mac, the outcome's first option. That removes the Linux special
  case, and the Edit menu's Copy, which goes through the same Copy action, can no longer interrupt either.
- Every text field of the template editor but a custom agent's effort gets the same treatment as its initial message,
  not only the message. R-FFS9P treats them as one group, and the outcome says "a field the user is editing". The effort
  box shows no codes today and refuses such characters at save.
- The launcher's wrapper prefix keeps its lock, typed text included. The outcome's rules to change are only R-C4JRZ and
  R-FFS9P, and its assessment is about the message and the template editor. So pasting a hidden character into the
  launcher's prefix still locks that field until it is cleared.
- A lone carriage return in pasted text becomes a line break too, as it already becomes a space in one-line fields.
- The conversion covers every growing box of a form, those in Settings and the feedback form included. It sits in the
  shared field, and limiting it would take an extra switch. It applies to what is pasted. A stored value that already
  holds carriage returns, such as a post-clone command, keeps them through every edit (R-GG4C8).
- When codes replace characters in the box, Undo starts afresh there, as it does in the launcher's command fields. The
  caret stays behind the text just entered. Keeping the history would let Undo bring the raw character back, which the
  box would turn into a code again at once, so Undo could never get past it.
- A late paste into a view that is only covered, not closed, is left as it is; the outcome is about a closed one.
- The note about a late paste does not say that the text is still on the clipboard, because the user may have copied
  something else meanwhile. Farhelm never changes the clipboard for it, which is what the outcome asks.
- The late paste has a PR of its own, because it changes other code than the two message box keys.
- On 2026-12-24 the maintainer approved the new wording of these rules as quoted under "Spec compliance": R-FFS9P,
  R-C4JRZ, R-YQCPT, R-3K9DF, R-MHSFN, R-5W6NH.

## Implementation outline

### PR 1: a key press is not the pointer leaving

- In `crates/gui/farhelm-gui/src/direct_agent/view.rs`, on the transcript's `scroller`, add
  `.hover_listener_mode(HoverListenerMode::InputModalityIndependent)` beside its `on_hover`, as `terminal/attached.rs`
  does, with the reason in a comment. `TranscriptLinks::left` and `repainted` in `direct_agent/links.rs` need no change:
  they are right once `left` is called only when the pointer leaves.
- Tests in `direct_agent/tests.rs`, each with a real key press and the pointer resting on a link: Escape takes the
  address away and it does not come back until the pointer moved off the link; after a typed key, output that moves
  another link under the pointer gives that link its hover; a refused click's explanation raised over an approval card
  stays there after a key press.
  `moving_straight_to_another_copy_of_an_address_shows_its_own_display_after_the_first_was_dismissed` calls
  `layers::dismiss_top` directly today; press Escape there instead.
- Rules: R-NFHM0, R-FV5SS, R-99F5K. No rule text changes.
- Not built: any change to hover behavior elsewhere.

### PR 2: help comes back after a link

- GPUI keeps an element's "hovered" state while the element has no hover listener and reports only changes, so help that
  is attached only sometimes is never registered again. The listener has to be there in every frame.
- In `crates/gui/farhelm-gui/src/components/mod.rs`, let `with_hover_help` take `impl Into<Option<&HoverHelp>>`, so that
  no other caller changes. Without help there is no accessible description, and the listeners are still attached.
- In `crates/gui/farhelm-gui/src/layers/tooltip.rs`, make `Hovered::help` an `Option<Hint>`. The control whose help
  shows is the innermost hovered one that has help (`settle_hover`, `pointer_pressed`). `help_drawn` stores the new
  value and, only when help came or went, calls the existing `settle_after_this_event`. Then a control that lost its
  help has its tooltip taken down, and one that got it back starts the usual wait. `hover_moved` begins nothing for a
  control without help.
- In `direct_agent/view.rs`, use it in the three places that attach help conditionally: the drawer title,
  `line_control`, and `arrow` in `table_rail`.
- Tests in `direct_agent/tests.rs`: rest on a line's text, move onto its link and back, and expect the line's help after
  the delay; pan a wide table to its end and back with the pointer resting on the arrow, and expect the arrow's help. In
  `layers/tooltip_tests.rs`: help that goes away while it shows takes the tooltip down.
- Rules: R-KYSGE (changed below), R-7WYCK, R-T3YQ8, R-42WBP, R-MJM9P, R-S87Y5, R-7H79X, R-V54WN, R-6A4K7.
- Uncertain: an arrow without help gets mouse listeners and may appear to the test bridge as an interactive element. If
  a test counts those, give the bare arrow no role and adjust nothing else.

### PR 3: message box keys

- Block selection: in `components/text_input.rs`, `TextInputState::selection_empty` returns true only when every range
  of Kit's public `selections()` is empty, for each kind of field. The four interceptors that use it need no change.
  Tests in `components/tests/text_input.rs`: a growing box with several selections, the first one empty, for the
  sequence prefix and for the interrupt, each under the Mac and the Linux rule. Give `prefix_field` a growing variant.
  The existing `add_cursor_for_test` adds only a caret; add a test helper that sets the ranges with Kit's
  `set_selections`.
- Ctrl+Insert: Kit binds both Ctrl+C and Ctrl+Insert to its Copy on Linux, and the Linux arm of `on_interrupt` listens
  for Copy. Delete that arm and use the Mac's, which matches the Ctrl+C key-down, on both platforms.
  - It works because Kit's Copy lets the key go on when nothing is selected, and GPUI then delivers the key-down to
    listeners (`dispatch_key_event` in `vendor/gpui/src/window.rs`). With text selected, Kit takes the key.
  - The platform argument of `on_interrupt_on` and the use of `focus::key_held` there go too; the key-down says itself
    whether it is a repeat. Update the module docs under "The composer".
  - Tests: Ctrl+Insert and Kit's Copy with nothing selected leave the text and never call the handler; with a selection
    they copy it. The existing Ctrl+C tests, held repeats and a waiting form included, must pass unchanged on Linux.
  - Uncertain, because it was only read, not run: if the key-down does not arrive on Linux, keep the Copy arm and give
    Ctrl+Insert a binding of its own that only copies, the outcome's second option. Log it as a decision.
- Rules: R-NJ651, R-V68XJ, R-DBDAA, R-ATSYP, R-RP3S2, R-KB6F9, R-1JGRX, R-NZ6AQ. No rule text changes. The block
  selection's tests go into the `enforced_by` of R-NJ651, R-V68XJ and R-DBDAA, and the Ctrl+Insert test into R-DBDAA's.
- The changelog fragment covers the block selection. Ctrl+Insert concerns only Linux, where the desktop app is not
  supported.

### PR 4: pasted text stays editable

- Line endings, in `components/text_input.rs`: give the growing box (`Field::Area`) an `on_paste` on its `Textarea`, the
  hook the one-line field uses for `paste_without_line_end`. When the clipboard text holds a carriage return, insert it
  with `\r\n` and lone `\r` turned into `\n`, as one edit that Undo takes back; drop it when the field is read-only.
  Leave the paste to Kit when there is no carriage return, and when there are several cursors and as many lines, because
  Kit strips the carriage returns itself there. On Wayland, text copied in another program reaches the box without
  passing this hook. So `TextInputState::subscribe` makes the same conversion in the box, keeping the caret, before it
  reports a change that brought a carriage return into a text that held none, judged by the text the state last reported
  or set. A box whose text already held one is left as it is, because R-GG4C8 keeps a stored post-clone command as
  stored. Undo starts afresh only when that conversion runs. The Rename field keeps line breaks for its supervisor to
  judge (R-EGXWB) and does not change. The agent's message box and the text box of a form an agent shows are composer
  boxes with their own paste path, and do not change. Nor does a recipe's label field. Update the module docs' NOTE.
- Caret: add a sibling of `set_text` that also places the caret, for a box whose text is respelled under the user: Kit's
  `set_value`, which puts the caret at the start of a multi-line field, then `set_selected_range`. The place is the end
  of the respelled text before the old caret.
- The launcher, in `launcher/view/shown_text.rs`:
  - `Opened` also keeps the first message as the user last edited it (`Launcher::edited` sets it). `Input::spelling`
    gives the prompt `Lock { multiline: true }` unless the draft's prompt equals that text, and otherwise the editable
    spelling with newline and tab left alone. A template that sets another prompt locks it again without any code in
    `templates/apply.rs`, and Undo of a permission change that brings the user's text back leaves it editable.
  - `Spelling::Editable` and `spelled` take the same `multiline` switch as `Lock`. `edited_text` runs before the draft
    changes, so it must decode every edit of the prompt, the first one included, whatever the prompt's spelling was
    until then.
  - Use the caret-keeping setter in `sync_fields` for the field that was just edited.
  - The help line and "Clear initial prompt" already follow `read_only`. Update the module docs: the lists of read-only
    and editable fields and the sentence about 2026-11-18, citing R-YQCPT.
- The template editor, in `templates/editor.rs`:
  - Keep the set of text inputs the user has edited. `typed` adds one. `sync_inputs` drops those whose input goes, and
    one whose value something other than typing replaced, such as a picked model suggestion: that is when the box's text
    no longer gives the draft its value.
  - `Editor::read_only` is false for an edited input. The row hint in `editor/rows.rs` asks the editor instead of
    `Field::read_only`, which stays the test for a loaded value.
  - `typed_text`, which already says what an input holds, returns the decoded text for an edited input. `typed`,
    `sync_inputs`' comparison, `choose_permissions` and the parsed flags under the Custom box all read it instead of the
    input. `shown` spells the value of an edited input instead of escaping it.
  - After an edit whose text holds a hidden character, `typed` replaces the box's text with its spelling at once. It
    respells the text in the box, not the draft's value: a half-typed quote in the flags has no value in the draft.
  - The wrapper prefix has the same case. While its text does not split into words, `shown` returns
    `Draft::wrapper_input` unescaped, and `Field::read_only` looks only at the last prefix that did split.
    `wrapper_input` then holds the decoded text, and `shown` spells it like any other edited value. Correct the comment
    there, which says that such text holds nothing an input cannot show.
  - Share `needs_escaping`, `spelled` and `unspell` with the launcher: move them to `components/`, and use the first in
    `Field::read_only` in place of its own copy of the test.
  - Update the comments that say a field with such characters is always read-only, in `templates/fields.rs`,
    `templates/editor.rs` and `templates/editor_tests.rs`; cite R-FFS9P instead of quoting its old words.
- Tests:
  - `components/tests/text_input.rs`: a Windows paste and a lone carriage return in a growing box; Undo takes the paste
    back in one step; a read-only box takes nothing; a carriage return that arrives without the hook is converted too,
    with the caret kept; the Rename field still keeps what it was given.
    `settings/tests.rs::a_stored_carriage_return_survives_an_edit` passes unchanged.
  - `launcher/view_tests.rs`: typing, then pasting `one\r\ntwo`, leaves an editable message that launches; a joined
    emoji shows its codes, stays editable, keeps the caret behind it, and the launch sends the raw characters; a first
    edit that pastes the text `<U+200B>` is read as the character; a template's message with a hidden character is
    read-only, also when it replaces an edited one. The existing
    `agent_launch_text_holding_invisible_characters_shows_escaped` stays as it is.
  - `templates/editor_tests.rs`: a hidden character pasted into the message, the flags, the wrapper prefix and the name
    shows as a code at once, the field stays editable, and Save sends the raw text; in the flags and in the wrapper
    prefix, the same with a quote still open: the code shows, Save is refused for the quote, and once the quote is
    closed Save sends the raw text; a session name holding one is still refused at save, and saves once the code is
    deleted; a stored message with the literal text `<U+200B>`, edited elsewhere, saves the character; a model
    suggestion with a hidden character, picked after typing, is locked. The existing tests of stored values stay as they
    are.
- Manifests: `components/CONTRACT.md` gains `R-GG4C8` in `implements_rules`, because the shared box can break that
  promise. `templates/CONTRACT.md` gains `crates/gui/farhelm-gui/src/launcher/launch` in `depends`, which `editor.rs`
  already uses.
- Rules: R-C4JRZ, R-FFS9P, R-5W6NH, R-YQCPT, R-3K9DF, R-MHSFN (changed below), R-GG4C8, R-07RYQ, R-GAE06, R-EGXWB,
  R-9C8NF, R-RBT5F, R-VR614, R-WZ9QD.
- Not built: a lock or a warning for text the user typed, an editable wrapper prefix in the launcher, and any change to
  which characters a save or a launch refuses.

### PR 5: a paste that comes too late

- In `crates/gui/farhelm-gui/src/direct_agent/view.rs`, `composer_pasted`, in the arm for text: return before
  `paste_via_kit` when `self.closed()` is some, and show the note.
- On Wayland a paste from another program waits twice: for the view's own read, and then for a second read that Kit
  makes after `paste_via_kit`. For the second:
  - When the surface closes, make the editor read-only (`set_read_only`), which Kit checks before it inserts, and
    editable again when the surface opens again. Turning it on ends Undo in the kept draft; that is accepted for a
    closed session.
  - Only a paste for which `cx.read_from_clipboard()` finds nothing at the hand-back leaves Kit waiting. Remember its
    `PasteTarget`, and show the note when the surface closes while that target still holds (same revision, selection and
    focus), judged before the editor becomes read-only. An edit, a moved caret, leaving the box, another paste or a
    submission ends it. So does the answer to a text read that the view starts together with Kit's, once Kit has had its
    turn: a read that failed or found nothing stays silent (R-3FK26).
- The note has a field of its own in the view, not a variant of `AttachmentRefusal`: a text paste must never replace an
  attachment refusal (R-1S9PD). Draw it as one more row in the same place and style, with words like "Your paste arrived
  too late and wasn't added." Clear it when the surface is open again.
- Files and images are refused by `offer` already.
- Tests, with the harness's foreign clipboard (`simulate_foreign_clipboard`): `Exited` before the first read answers,
  and `Exited` between the first and the second, both before a redraw. Each expects the draft unchanged and the sentence
  readable in the accessible tree. A refusal for too many files stays on screen beside the note. No note follows when
  the caret moved before the second read answered, or when that read found nothing, and `Exited` came later.
- Rules: R-5W6NH (changed below), R-1S9PD, R-F8PMQ, R-3FK26, R-0GZCQ, R-R6TZG.
- Not built: keeping the pasted text anywhere but on the clipboard, or a change to how a paste is read.
- Uncertain: if the case of the second read cannot be told to the user, that is agreed behavior left out, and so a
  block.
- The changelog fragment is of kind `none`: this happens only on Linux, where the desktop app is not supported.

## PR stack

| # | Bookmark                                            | Findings                                                                                                | Rough size                                     | Rule files edited                                                                                                                          |
| - | --------------------------------------------------- | ------------------------------------------------------------------------------------------------------- | ---------------------------------------------- | ------------------------------------------------------------------------------------------------------------------------------------------ |
| 1 | `plan/direct-composer-keys/01-keys-keep-hover`      | `trailing-direct-agent-scroller-missing-hover-modality.md`                                              | 50 lines, gate about 100                       | None                                                                                                                                       |
| 2 | `plan/direct-composer-keys/02-help-after-links`     | `transcript-help-gone-after-crossing-link.md`                                                           | 60 lines                                       | `crates/gui/farhelm-gui/src/layers/CONTRACT.md`                                                                                            |
| 3 | `plan/direct-composer-keys/03-copy-only-copies`     | `block-selection-with-empty-top-row-ignored.md`, `ctrl-insert-interrupts-direct-agent.md`               | 75 lines (40, gate about 100 for it alone; 35) | `enforced_by` lists only                                                                                                                   |
| 4 | `plan/direct-composer-keys/04-pasted-text-editable` | `pasted-line-endings-lock-prompt.md`, `trailing-template-editor-paste-leaves-hidden-chars-unescaped.md` | 270 lines                                      | `CONTRACT/session-creation.md`, `CONTRACT/templates.md`, `CONTRACT/terminal-links.md`, `crates/gui/farhelm-gui/src/components/CONTRACT.md` |
| 5 | `plan/direct-composer-keys/05-late-paste`           | `trailing-direct-agent-async-text-paste-closed.md`                                                      | 70 lines                                       | `CONTRACT/terminal-links.md`                                                                                                               |

## Dependencies

- `approvals-show-hidden-text` (already on main, so nothing to wait for): it changed which characters count as hidden,
  from a test of one character to one of the whole text, in the very functions PR 4 extends (`needs_escaping`,
  `spelled`, `unspell`, the template editor's read-only test), and it changed R-C4JRZ, R-FFS9P and R-MHSFN. Build on
  that code and text.
- `folders-stay-with-their-machine`: it makes more launcher fields editable with codes in `Input::spelling`, and words
  R-YQCPT and R-3K9DF for that. PR 4 extends both rules and the same function.

Shared text only, no need to wait: `permission-request-blocked-reason` relies on a showing tooltip keeping its words,
which stays so; the plans of `plans/chat-message-redesign` edit `components/text_input.rs` (a new Escape hook) and
`composer_pasted`. The executor keeps the other plan's words and adds only this plan's change.

`template-editor-refuses-bad-values` changes other parts of the template editor and other rules of
`CONTRACT/templates.md`; the two plans can land in either order.

The plans of `plans/chat-message-redesign` own the findings about the message queue, Escape and the slash menu, so none
of them is work for this plan.

## How to run this plan

### Checkout and working log

This plan runs in a checkout of the GitHub repository `scode/farhelm`: the nearest Git worktree or jj workspace that
contains the session's working directory (a `.git` file counts as well as a directory). Confirm that one of its remotes
points at that repository before anything else. When it does not, stop, write nothing, and say that the plan has to be
started from a checkout of the project. Every project path here is relative to that checkout's root.

The plan is picked, claimed, resumed, blocked, delivered and closed as `plans/.agents/executing.md`, "Executing one
plan", describes, and that file wins over this section where they differ. The working log is `log.md` in the record
`plan/direct-composer-keys`: after claiming the plan, find its directory with
`cargo xtask records path plan/direct-composer-keys`, then invoke the `agent-resumeable` skill with that file's absolute
path. If the log exists, read it and carry on from where it stops, checking it against GitHub and the version-control
state first. If it does not exist, this is a fresh start.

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
when it resumes, never on another plan's PRs. Bookmarks are `plan/direct-composer-keys/<nn>-<short-name>`. Never mark a
PR ready and never merge one. Correct a PR by rewriting it, also when an earlier run built it, never by stacking a
correction on top.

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
`farhelm-plan-direct-composer-keys-watchdog.json` in the parent directory of the executing checkout, never in the
record. Watch the checkout, the home directory, `/tmp`, the status file's directory, the session's scratch directory,
and any build directory on another filesystem, every 60 seconds, at the script's default alert levels. Run its `check`
before every new workload. Record the handles in the log, and stop the watchdog when the plan closes.

### Done

Every PR in the stack exists as a draft and has passed its review gate, every outcome listed above is settled in one of
them, and the latest `## Decisions` entry, if there is one, is satisfied. Delivering the report is the executor's
closing step, not part of the goal.

## Spec compliance

The review at execution (`plans/.agents/executing.md`, "Executing one plan", steps 8 and 11) checks the work against
these lists, and `.agents/spec-compliance-review.md`, "Repeating a review", decides when it runs again. A rule change
that is not listed here and needs the maintainer is a block.

### Must honor

- R-NFHM0, R-FV5SS (`direct_agent/INTERNALS.md`, `layers/CONTRACT.md`): when a transcript link is hovered, held back or
  explained above the approval cards.
- R-99F5K, R-7RPY1, R-5V0FF (`direct_agent/CONTRACT.md`, `CONTRACT/terminal-links.md`): a link's display counts only
  when presented, whole and uncovered at the press.
- R-Z6HX9, R-PW8TS (`CONTRACT/direct-agents.md`): links moved under the pointer by a fold or a table wait for the
  pointer to move.
- R-7H79X, R-V54WN (`layers/INTERNALS.md`): help is decided once per event, and tracked only while it waits or shows.
- R-Y35VV, R-REG31, R-X7RG1: how Escape and Ctrl+C are routed and guarded, and what Escape closes.
- R-1JGRX: a newer copy makes an older pending one stand down.
- R-1S9PD, R-F8PMQ (`direct_agent/INTERNALS.md`): only a later offer or a submission replaces an attachment refusal, and
  the kept draft holds only what the user put there.
- R-0HQSX (`CONTRACT/direct-agents.md`): the calm line of a closed session stays.
- R-3FK26, R-R6TZG: a failed clipboard read stays silent, and the new note reaches assistive technology.
- R-RBT5F: only the user's own edit changes the text being typed, and focus stays.
- R-9C8NF, R-EK891: flags and prefix text stay repairable, and raw words are kept.
- R-VR614, R-KY4QV, R-Y27QW, R-VKBN0, R-34SJ0: when the prompt draft survives, and that the raw message is sent, once,
  and counted against the size limit.
- R-VBXRE, R-DSP39, R-Y78T9, R-ESBSE: applying a template sets raw values and leaves Launch and focus alone.
- R-BKGDB, R-ZMCGP, R-W310D, R-VB8K5, R-E3M68: what blocks a template save, and what leaving and Save as template do.
- R-TA02J, R-VZAZZ: the post-clone command is stored as entered, and macOS and Linux have the same core capabilities.
- R-7WYCK, R-T3YQ8, R-42WBP, R-MJM9P, R-S87Y5 (`CONTRACT/desktop-chrome-and-ui.md`, `layers/CONTRACT.md`): the help
  delay, the innermost control's help, one tooltip, putting help away, and no cached view with help.
- R-6A4K7 (`crates/gui/farhelm-gui/INTERNALS.md`): no redraw request during prepaint.
- R-NJ651, R-V68XJ (`CONTRACT/templates-quick-launch.md`, `templates/INTERNALS.md`): the launcher's fields start a
  sequence only with nothing selected.
- R-DBDAA, R-ATSYP (`direct_agent/INTERNALS.md`, `CONTRACT/direct-agents.md`): what Ctrl+C clears or stops; ordinary
  copying is unchanged.
- R-RP3S2 (`focus/INTERNALS.md`): a matching key binding is dispatched before key listeners.
- R-KB6F9 (`components/CONTRACT.md`): every clipboard write is counted, and only a write.
- R-NZ6AQ: on a Mac, selected transcript rows copy from anywhere in the surface unless the editor has its own selection.
- R-0GZCQ (`CONTRACT/global.md`): a failed operation says so.
- R-07RYQ (`CONTRACT/security.md`): hidden characters in a loaded value are always spelled out.
- R-GG4C8 (`CONTRACT/checkouts.md`): the post-clone command keeps its spacing and newlines, stored carriage returns
  included. The planned paths do not route it; PR 4's manifest entry does from then on.
- R-CC888 (`crates/farhelm-proto/CONTRACT.md`): a recipe label pasted with a line break is refused, not joined.
- R-YC4WY, R-A70GF (`CONTRACT/direct-agents.md`, `direct_agent/CONTRACT.md`): a form's review shows exactly what is
  sent, and the notes about unsent prompts stay readable beside the new note.
- R-4YZ96 (`CONTRACT/terminal-links.md`): no paste blocks the window while a clipboard owner answers.
- R-FF25S (`layers/CONTRACT.md`): moving inside a control restarts its help's wait.
- R-17VXP (`focus/CONTRACT.md`): a held Ctrl+C is checked in the message box's own hook.
- R-VZFNF (`launcher/INTERNALS.md`), R-1RSBF, R-HBESS (`CONTRACT/templates.md`): a prefix that does not parse stays in
  its box and blocks, and what a template save judges.
- R-GAE06 (`CONTRACT/templates.md`): an older template with such characters still launches.
- R-EGXWB (`CONTRACT/session-creation.md`): the supervisor judges a typed title as given.
- R-56NCB, R-WZ9QD (`launcher/INTERNALS.md`): when a prefix or a prompt is loaded into the draft.
- R-ZXHK1, R-BN6N3 (`components/CONTRACT.md`): color tokens, and Kit used only in the component layer.

### Must change

- **R-KYSGE**, `crates/gui/farhelm-gui/src/layers/CONTRACT.md`, PR 2. Follows from the outcome.
  - Current summary: "A re-render refreshes a hovered control's help but never makes the view or changes a showing
    tooltip."
  - Proposed summary: "A re-render refreshes a hovered control's help but never makes the view or changes a showing
    tooltip, except that a control drawn without help loses it (detail)."
  - Current detail: "A re-render refreshes the help a hovered control keeps, builder and all, so a card shown later is
    built for what the latest render described; the re-render never makes the view, nor changes a tooltip already
    waiting or showing."
  - Proposed detail: "A re-render refreshes the help a hovered control keeps, builder and all, so a card shown later is
    built for what the latest render described; the re-render never makes the view, nor changes a tooltip already
    waiting or showing. The exception is a control that has no help for a while, such as a transcript line while a link
    in it is under the pointer: drawn without help, it loses the tooltip that waits or shows, and once drawn with help
    again under the pointer it shows it as if the pointer had just come onto it (R-7WYCK)."
- **R-5W6NH**, `CONTRACT/terminal-links.md`, PR 4 (line endings) and PR 5 (late paste). Follows from the outcomes.
  - Current summary: "On Wayland, keys typed during a paste fetch—Enter to submit included—may arrive before the pasted
    text, and a text-field paste is dropped if the field is edited, its cursor moved, submitted into read-only or closed
    state, or left first; of two text-field pastes still on their way only one lands, and it may be the earlier
    (accepted)."
  - Proposed summary after PR 5: "On Wayland, keys typed during a paste fetch—Enter to submit included—may arrive before
    the pasted text, and a text-field paste is dropped if the field is edited, its cursor moved, submitted into
    read-only or closed state, or left first; of two text-field pastes still on their way only one lands, and it may be
    the earlier (accepted). A form's growing text box takes pasted Windows line endings as plain line breaks (detail).
    Text pasted into a directly integrated agent's message box that has not arrived when its session closes is dropped
    too, and the app says so." PR 4 adds the sentence about line ends, PR 5 the last one.
  - Current detail, second paragraph: "A one-line text field leaves out the line end a value was copied with. Accepted
    gap: on Wayland, text copied in another program still arrives with a space in its place, which can make a pasted
    password or address wrong."
  - Proposed detail, second paragraph (PR 4): "A one-line text field leaves out the line end a value was copied with.
    Accepted gap: on Wayland, text copied in another program still arrives with a space in its place, which can make a
    pasted password or address wrong. A form's text box that grows with its text (a first message, a template's prompt,
    those in Settings and the feedback form) takes pasted Windows line endings, and lone carriage returns, as plain line
    breaks. Those in a value the box was loaded with stay (R-GG4C8), and on Wayland, text copied in another program
    keeps its own in a box that already holds one. Fields whose check must see a line break keep them (Rename, R-EGXWB;
    a recipe's label, R-CC888), and so do a directly integrated agent's message box and the text box of a form the agent
    asks the user to fill in (R-YC4WY)."
  - Proposed detail, new third paragraph (PR 5; no current text): "Text pasted into a directly integrated agent's
    message box that has not arrived when the agent ends, fails to start or loses its session does not go into the
    draft. A note beside the line that replaced the box says that it was not added, and never replaces an attachment
    refusal (R-1S9PD). A paste that was dropped while the session was still open, or whose clipboard read failed
    (R-3FK26), gets no note. The app does not change the clipboard for this."
- **R-C4JRZ**, `CONTRACT/session-creation.md`, PR 4. Follows from the outcome, which names the rule. Current is the text
  on `main`. The title becomes "Hidden characters in an initial prompt".
  - Current summary: "A template prompt holding a character that R-07RYQ spells out (so not the selector inside a real
    emoji) shows escaped and read-only until cleared; plain newlines and tabs stay editable." The detail has no prose.
  - Proposed summary: "A template prompt holding a character that R-07RYQ spells out (so not the selector inside a real
    emoji) shows escaped and read-only until cleared; a prompt the user has typed or pasted into stays editable, with
    each such character spelled out. Plain newlines and tabs stay editable in both."
  - Proposed detail: "Only text that was loaded and not yet edited is locked. Another template that replaces an edited
    prompt loads a new value, which is judged afresh. Pasted Windows line endings and lone carriage returns become plain
    line breaks (R-5W6NH), so they never lock the prompt. How an edit reads a spelled-out character back is R-YQCPT."
- **R-FFS9P**, `CONTRACT/templates.md`, PR 4. Follows from the outcome, which names the rule. Current is the text on
  `main`.
  - Current summary: "The editor's initial prompt is a growing multiline box when supported or unset; invisible
    formatting in editor text fields renders escaped and read-only while keeping its raw value across unrelated saves
    (R-MHSFN and custom-agent exceptions in detail)."
  - Proposed summary: "The editor's initial prompt is a growing multiline box when supported or unset; invisible
    formatting in editor text fields renders escaped, read-only in a value the user has not edited and editable in one
    they have, while keeping its raw value across saves (R-MHSFN and custom-agent exceptions in detail)."
  - Current detail: "The initial prompt box grows with its text up to a cap and then scrolls, and is offered on the
    agent tab. It explains that the message is sent on every launch from the template and can be edited in the launcher
    first; the list summary mentions it. Newline and tab remain editable. In every template editor text field (template
    name, session name, command, resume command, model, wrapper prefix, folder or repository, custom permission flags,
    and initial prompt), invisible formatting is shown escaped and read-only, retaining its raw value through unrelated
    saves (subject to R-MHSFN's save refusals for session names and commands, and to a custom agent's model grammar
    below); removing and adding a field—or choosing Replace name for the template name—replaces it with a fresh value.
    The characters R-07RYQ spells out beyond control and format characters, such as variation selectors, are shown the
    same way, but R-MHSFN doesn't refuse them. Custom permission flags belong to the Approvals field, so removing and
    adding Approvals replaces them. A custom agent's model and effort are each one word of lowercase letters, digits,
    hyphens and underscores, so saving refuses such characters there: the model box still shows them escaped, while the
    effort box does not escape them."
  - Proposed detail: "The initial prompt box grows with its text up to a cap and then scrolls, and is offered on the
    agent tab. It explains that the message is sent on every launch from the template and can be edited in the launcher
    first; the list summary mentions it. Newline and tab remain editable, and pasted Windows line endings become plain
    line breaks (R-5W6NH). In every template editor text field (template name, session name, command, resume command,
    model, wrapper prefix, folder or repository, custom permission flags, and initial prompt), invisible formatting in a
    value the user has not edited there is shown escaped and read-only, retaining its raw value through unrelated saves
    (subject to R-MHSFN's save refusals for session names and commands, and to a custom agent's model grammar below);
    removing and adding a field—or choosing Replace name for the template name—replaces it with a fresh value. A field
    the user has typed or pasted into stays editable: invisible formatting is spelled out as soon as it arrives, an edit
    reads spellings back as R-YQCPT says, and a save stores the raw text, subject to the same refusals. That lasts until
    something other than typing, such as a picked model suggestion, replaces the value; in a template opened again or
    duplicated, every value counts as one the user has not edited. The characters R-07RYQ spells out beyond control and
    format characters, such as variation selectors, are shown the same way, but R-MHSFN doesn't refuse them. Custom
    permission flags belong to the Approvals field, so removing and adding Approvals replaces them. A custom agent's
    model and effort are each one word of lowercase letters, digits, hyphens and underscores, so saving refuses such
    characters there: the model box still shows them escaped, while the effort box does not escape them."
- **R-MHSFN**, `CONTRACT/templates.md`, PR 4. Wording that follows from R-FFS9P; what a save refuses does not change.
  Current is the text on `main`.
  - Current detail, in part: "can be saved, and the editor shows them escaped and read-only (R-FFS9P)." and a paragraph
    of its own: "Why: the template editor's single-line fields can neither show nor keep them."
  - Proposed detail, in part: "can be saved, and the editor shows them escaped (R-FFS9P)." The "Why" paragraph goes,
    because PR 4 makes it untrue.
- **R-YQCPT**, `CONTRACT/session-creation.md`, PR 4. Settled by the maintainer's answer to `typed-code-in-message`.
  Current is what `folders-stay-with-their-machine` leaves.
  - Current summary: "In the launcher's editable command fields, its Custom permission flags and its folder, and in the
    session name of Clone and Replace with, a spelled-out invisible character such as `<U+200B>` stands for that
    character." The detail has no prose.
  - Proposed summary: "In the launcher's editable command fields, its Custom permission flags, its folder and an initial
    prompt the user has edited, in the session name of Clone and Replace with, and in a template editor text field the
    user has edited (R-FFS9P; not a custom agent's effort), a spelled-out invisible character such as `<U+200B>` stands
    for that character."
  - Proposed detail: "This includes a spelling the user typed or pasted as text, and one that stood as text in a loaded
    value, from the moment the user edits that field: a message that mentions `<U+200B>` then goes to the agent, or into
    the saved template, with the character itself. A value nobody edited keeps such text as it is."
- **R-3K9DF**, `crates/gui/farhelm-gui/src/components/CONTRACT.md`, PR 4. Settled by the same answer. Current is what
  `folders-stay-with-their-machine` leaves.
  - Current summary, second sentence: "A launcher field that R-YQCPT names shows hidden characters spelled out and reads
    each complete spelling back as its character, for as long as that rule says."
  - Proposed summary, second sentence: "A launcher or template editor field that R-YQCPT names shows hidden characters
    spelled out and reads each complete spelling back as its character, for as long as that rule says."
  - Current detail, third paragraph: "Second, a launcher field that R-YQCPT names shows each hidden character in its
    value spelled out, and an edit reads every complete spelling in the field back as its character, one the user typed
    by hand included. This lasts as long as R-YQCPT says for that field. The draft and the launch hold the raw text, and
    a value nobody edited is sent byte for byte."
  - Proposed detail, third paragraph: "Second, a launcher or template editor field that R-YQCPT names shows each hidden
    character in its value spelled out, and an edit reads every complete spelling in the field back as its character,
    one the user typed by hand, or one that stood as text in a loaded value, included. This lasts as long as R-YQCPT
    says for that field. The draft, the launch and a saved template hold the raw text, and a value nobody edited is sent
    or saved byte for byte."
- `enforced_by`: PR 1 adds its tests to R-NFHM0 and R-FV5SS, PR 2 its tooltip test to R-KYSGE, PR 3 as said there, PR 4
  its tests to R-C4JRZ, R-FFS9P, R-YQCPT and R-5W6NH, and PR 5 its tests to R-5W6NH.
- History: R-C4JRZ, R-FFS9P, R-MHSFN (with the reason that was removed), R-YQCPT and R-5W6NH in `spec-lore/HISTORY.md`;
  R-3K9DF and R-KYSGE in the `HISTORY.md` of their modules under `spec-lore/`. Each entry gives the date and the source:
  the outcome (for R-FFS9P both outcomes about hidden characters, and that they replace the read-only treatment
  confirmed on 2026-12-13), or the answer to `typed-code-in-message`.

### Concerns

- R-3BX7G: no. Nothing that a helm or supervisor sends or accepts changes; a first message can already hold these
  characters.
- R-6D400: no. Terminal and agent hosts are not touched.
- R-RDJKN: no. No request to an outside address changes.
- R-ZM4W8: no. No stored format changes, and a stored post-clone command keeps its carriage returns. A template can
  already store these characters.
- R-QMPWJ: no. No session or conversation path changes. An older template still loads and is locked as before.
- R-C5698: no. No installer, updater or release file changes.
- Wire message, protocol version, stored format, a field's meaning or default: no.
- What survives a restart, or what a running session needs after an update: no. A direct agent's draft is kept as today;
  a late paste is no longer added to it.
- Installer or updater layout, the Mac bundle, the release site: no.
- The command line agents are taught, or what an agent sees in its terminal: no.
- An outbound connection, a credential flow, a trust decision or a destructive action: no. The spelling of hidden
  characters guards against misleading text; it stays for every loaded value and is now also applied to edited text at
  once. PR 3 removes two ways to interrupt an agent by accident.
- A branch per harness or provider: no.

### Approved sentences in full

The entries above give these as edits. Once the named PR is in, the sentence reads as here, which is what the maintainer
approved. Where another plan has changed the same sentence on `main` first, keep its change and make only this plan's.

- **R-3K9DF**, PR 4: "Second sentence of the summary: A launcher or template editor field that R-YQCPT names shows
  hidden characters spelled out and reads each complete spelling back as its character, for as long as that rule says."
- **R-3K9DF**, PR 4: "Third paragraph of the detail: Second, a launcher or template editor field that R-YQCPT names
  shows each hidden character in its value spelled out, and an edit reads every complete spelling in the field back as
  its character, one the user typed by hand, or one that stood as text in a loaded value, included."
- **R-MHSFN**, PR 4: "can be saved, and the editor shows them escaped (R-FFS9P). (The paragraph that starts with "Why"
  is removed.)"
- **R-5W6NH**, PR 5: "Third paragraph of the detail: Text pasted into a directly integrated agent's message box that has
  not arrived when the agent ends, fails to start or loses its session does not go into the draft."

## Release note

No release note needed.

## Decisions

### 2026-12-25: answer to a blocked question

The question, as the executor put it:

> Blocked on 2026-12-25 (claim e1f9b1).
>
> ### What is done
>
> This plan is about typing, copying and pasting in Farhelm's text boxes, and about hover help and link addresses in
> sessions shown as Antigravity (Farhelm). Some keys and pastes there did something other than what they are for: Ctrl+C
> could clear your draft instead of copying, pasted Windows line endings locked a first message, and link addresses
> vanished while you typed. On 2026-12-24 you decided how five of the seven problems should be settled. The other two
> were recorded without asking you, because Farhelm's written rules already said what should happen. The plan follows
> all of that.
>
> All of it is built, in five draft pull requests: [#6301](https://github.com/scode/farhelm/pull/6301/changes),
> [#6316](https://github.com/scode/farhelm/pull/6316/changes),
> [#6320](https://github.com/scode/farhelm/pull/6320/changes),
> [#6325](https://github.com/scode/farhelm/pull/6325/changes) and
> [#6376](https://github.com/scode/farhelm/pull/6376/changes). The tests of the changed parts pass, and the code reviews
> and the spec-compliance review are finished. The delivery report is written, except for the result of the review
> below.
>
> ### What is missing
>
> Every plan that changes text a user sees gets one last review of that wording. The repository's rules allow only one
> reviewer for it, Gemini Neon through the Antigravity command line tool, and forbid a substitute. That tool is signed
> out on the machine this plan ran on, and signing in needs your account.
>
> This plan adds one sentence to the screen: "Your paste arrived too late and wasn't added." In practice you see it on
> Linux, where the desktop app is not supported: you paste text that another program holds into an Antigravity (Farhelm)
> session, and the agent's session closes before the text arrives. On a Mac it can appear only if you paste in the
> instant between the session closing and the message box going away. It stands beside the line that says that the
> session has closed, or beside the message box if you have restarted the agent by then. The plan itself suggested this
> sentence.
>
> ### The question
>
> How should the wording review of this one sentence be settled?
>
> 1. **Run the review on a machine where Antigravity is signed in, and give its findings in the answer** (recommended).
>    The range is `5868adf75031bfb1835dd1d49d2476d18756e3e4..a065011d791841b7a1d8de08428894ccb6ae0c91`. Earlier plans
>    that stopped for this reason were settled this way, on the machine of the agent that lands the plans. The next
>    agent to take this plan applies the findings and delivers. This needs nothing from you while that machine is signed
>    in, and one sign-in to Antigravity otherwise.
> 2. **Accept the sentence as it is, for this plan only.** The next agent delivers the plan without the review, and the
>    report says so. The risk is one clumsy sentence in a rare case, almost only on an unsupported platform, which can
>    be changed later.
>
> If no machine is signed in and that can't change soon, take the second: one sentence isn't worth holding back the
> other six fixes.

The maintainer's answer:

The landing monitor answered this block on the maintainer's behalf, under `plans/.agents/landing.md`, "Answering
blocks". If the maintainer later decides differently, that is a follow-up, not a reason to stop this plan.

**The answer is the first option. The wording review is done, so nobody has to sign in for this plan, and nothing is
waived.** The landing monitor's machine is signed in to Antigravity. The monitor ran the review there as
`.agents/user-facing-text-review.md` requires: on `gemini-4-neon` at `high` effort, over the whole stack as pushed
(`5868adf7..a065011d`, #6301, #6316, #6320, #6325 and #6376). Its findings follow in full. Treat them like the findings
of a review you ran yourself: take what is right, keep the meaning, and say in the report which ones you took and who
ran the review.

- Don't run the review again, unless you change user-visible wording beyond these findings. If you have to and
  Antigravity is signed out where you are, block again and name the changed sentences.
- There is one finding, on the sentence the block asks about. Before you take it, check that it is true wherever the
  line can show, also after a restart, and that "the prompt editor" is what the app calls that box where users read it.
- Where a rule, a test, a changelog draft or a reference picture quotes a sentence you change, change it too. The rules'
  meaning stays as it is.
- Then rerun the tests that quote the messages and deliver.

### Findings

1. **Location**: `crates/gui/farhelm-gui/src/direct_agent/view.rs:1295` — Antigravity (Farhelm) session -> warning row
   above the closed-session line (or above the prompt editor after a restart)

- **Before**: `Your paste arrived too late and wasn't added.`
- **After**: `The prompt editor closed before your paste finished, so the text wasn't added.`
- **Why**: AI/mechanism phrasing and surface accuracy — "arrived too late" leaks Wayland's async clipboard fetch and
  omits the cause (especially confusing when rendered above a reopened prompt editor after a restart, with no closed
  line on screen), whereas sibling warnings in `prompt_warnings()` state the cause plainly ("Connection dropped
  before…", "The agent ended before…", "The agent restarted, so…"); naming "the prompt editor" and "the text" keeps it
  accurate across all closed states (`Ended`, `Failed`, `Lost`) and after a restart without claiming the text is still
  on the clipboard (`R-5W6NH` does not quote the wording verbatim).
