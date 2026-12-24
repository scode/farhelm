# A confirmed Delete, Stop, Replace, Restart or Rename is dropped silently when a drag ends under its dialog

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

If the user holds a dragged session, opens a question about it by keyboard and then lets go, the drop sends a move
behind the question. Confirming before that move is answered closes the question, but the session is not deleted,
stopped, replaced or restarted, and nothing says so. Save in the Rename dialog also does nothing in the same situation.

## Details

Bucket: `other`. It needs a drag held while a question is opened by keyboard. Nothing is destroyed, the row stays listed
and a second try works.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer records `gui-list-actions-3/f3`, `gui-list-actions-1/f6`, `gui-list-actions-3/l2`. Source
and contract analysis only, unless the text says otherwise.

Coverage check when recorded: Not filtered: the question closes as though the action had worked, and the filter for rare
glitches excludes success reported for an operation that failed.

Location: `crates/gui/farhelm-gui/src/session_list/delete.rs:398`

This is about Delete first; the environment Delete has its own copy of the path (`environment_delete.rs:236`). Stop,
Replace, Restart and Rename follow below.

confirming() (`delete.rs`) hands the frozen answer to `send_delete` or `environment_delete::send`. Both start the
request through `super::start_request` and, on `NotStarted::Busy`, only write a debug log line (`delete.rs:398`,
`environment_delete.rs:236`). The prompt has already closed. The question carries no availability check of its own
(question(), `delete.rs:165-203`), so its Confirm stays live while the session is busy. R-08Z5Q
(`session_list/CONTRACT.md`) covers this exactly: 'Once a question is open, keep its own guards and show a refusal if
the operation cannot proceed (R-0GZCQ, R-M9ES0). Silently dropping the answer ... would look like success.' R-0GZCQ: 'a
dialog never closes as though a failed operation succeeded'. The comment on `send_delete` cites R-DEXZZ, which justifies
refusing, not staying silent. Hosts' Remove, the checkout trash, bulk actions and Settings all show
`NotStarted::BUSY_REASON` after a lead-in.

Route: hold the grip of the open session's movable row and move past the lift threshold; press the Delete shortcut
(`main_view.rs` refuses it only for an open focus layer or composing text, and `menu::refused`, `menu.rs:825-831`, does
not include a live drag), which opens the header's question; release over a valid drop. The drag's window-wide capture
listeners still see the release (`pin_drag.rs` watch), nothing ends a drag when a layer opens
(`session_list::cancel_drag` is called only from the voice Escape paths, `actions.rs:801` and 820), and `send_drop`
starts the move on the session's key. Confirming before the move is answered is dropped.

Stop, Replace, Restart and Suspend log the same refusal at debug level (`stop.rs:272`, `replace.rs:402`,
`restart.rs:496`, `environment.rs:808`).

Verify: as in the route, with the move's reply withheld: one move request, no DELETE, no prompt and no session-outcome
line after confirming.

Fix: on Busy, note 'not started, ' plus `BUSY_REASON` on the session's key once it is free, or keep the question open
with the reason; and end a live drag when a modal layer opens.

Reviewer's suggested bucket: other. The window is one round trip of a move the helm handles itself, the row stays
listed, and nothing is destroyed.

Confidence: confirmed from source; not executed.

Possible cover: none known.

**Stop, Replace and Restart.** `stop::send` (`stop.rs:261-268`), `replace::send_as` (`replace.rs:386-402`) and
`restart::send` (`restart.rs:488-498`) all get `NotStarted::Busy` from the operation store and only write
`tracing::debug!`, after the prompt has closed. The same route reaches them. `pin_drag_frame` and `resample_pin_drag`
end a drag for a busy, unlisted or re-filed row or an inactive window, not for an opened layer. With the primary button
held on a row's grip past the lift threshold, keyboard focus still moves: Tab to that row's menu button or the open
session's header, press Enter, and choose Replace (or Stop with a tab open). Releasing over a valid drop reaches the
window-wide capture listener (`pin_drag.rs` watch) and sends the move on the session's key (`send_drop`,
`send_crossing`). A marked drop into a group holds every marked row until its turn (`groups.rs` `move_marked`), which
lengthens the window. An anchored question closes on an outside press, not on a release. Rename, New terminal and the
other shortcuts are kept out by the open layer.

**Rename.** The Rename shortcut is taken wherever focus is (`main_view.rs`, `on_action` RenameSession).
`open_for_selected` in `rename.rs` refuses only when a focus layer is already open, and `open_returning` checks
`menu::refused`, which does not include a live drag. A Save pressed before the move is answered gets NotStarted busy:
the save in `drafts.rs` (173-198) returns before touching the draft, and `rename.rs:489` only logs it, so there is no
refusal line and no busy look. `NotStarted::BUSY_REASON` (`operations.rs` 942-964) exists to be shown after a lead-in
such as 'Not saved:'. R-1Q5TH (`CONTRACT/keyboard-focus.md`) also says 'The page behind a modal dialog cannot receive
focus or clicks', while here the list behind it completes a move. The module docs and `rename/tests.rs`
`a_rename_is_refused_while_a_delete_of_that_session_is_in_flight` know of the refused Save, but neither says the user is
told; that test starts its second Delete straight in the store. The draft is kept and a later Save works. To verify:
press the grip of the open session's movable row, move past the lift threshold, press the Rename shortcut, release over
a valid drop with the move's reply withheld, then Save. There is one move request, no rename request and no text in the
dialog. Fix: draw NotStarted's reason in the dialog as for a refused save.

Other ways to make a session busy while a modal dialog is open were looked for and not found: pointer controls sit
behind the veil; the Delete, New tab and Close tab shortcuts refuse while the keyboard is held elsewhere; bulk queues,
activity reads, launcher wakes and the Replace question are covered by `menu::refused` before the editor opens; template
and quick launches use a fresh launch key; approval cards do not use the session key.

Ending a live drag when a modal layer opens removes the route for all of these. R-7PYY6 and R-1S0AG do not mention that
case.
