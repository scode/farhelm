# Delete in a row's menu or on marked sessions removes resumable sessions without asking

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

A server reboots and ten sessions show as interrupted. The user marks all ten to start them again and presses Delete
instead of Restart/Replace, which is on the same bar. All ten are deleted at once, with no question and no undo. The
same happens to a single session when the user picks Delete in its row menu.

Each of these sessions could have been resumed. After the Delete, its place in the list, its scrollback, its attachments
and Farhelm's link to its conversation are gone. The user has reason to expect a question: Delete in the open session's
top bar asks for the very same session, and Replace on the same row asks and says that it discards the conversation.

## Details

Bucket: `highest`, uncertain. One slip loses several sessions at once, after an event as ordinary as a reboot. Attached
files, scrollback and a valid offer to resume are removed for good, and the menu's "Remove this session" does not say
so. The argument for `high` is that the agent's own conversation file should stay on the host: R-5JTFV says Farhelm
never writes to the agent's record directories. That was taken from the rule and not traced through every step of a
Delete, and that file brings back neither attachments nor scrollback.

`asks_row` (`crates/gui/farhelm-gui/src/session_list/delete.rs:284`) asks only when the row shows something alive, or
when its caller sets `ask_when_nothing_alive`. The row menu passes false (`delete.rs:227`), and so does the bulk Delete
(`crates/gui/farhelm-gui/src/session_list/bulk.rs:1004`). The header passes true. `shows_nothing_alive` (`delete.rs:79`)
looks only at processes, so it is true for an interrupted session without terminal tabs. The menu's help is "Remove this
session" (`session_list/menu.rs:1043`). For comparison, Replace of an interrupted session says that "replacing still
discards the conversation" (`session_list/replace.rs:103`).

The user is also not told on this path that a managed checkout moves to the trash.

Rules: R-08Z5Q and R-5939G (`crates/gui/farhelm-gui/src/session_list/CONTRACT.md`) and R-BTHWQ
(`CONTRACT/destructive-consent.md`) specify which Deletes ask, and give no reason for the difference. R-PAD9D
(`CONTRACT/sessions-delete.md`) gives as its reason that "Delete's confirmation policy does not differ by entry point",
and R-KJ5VF (`CONTRACT/global.md`) says that the same operation on the same target behaves the same. This behavior
contradicts both. The menu test for exited, interrupted and failed agents pins the unasked Delete.

Fix: ask from the row menu and the marked bar when a session can still be resumed, or for every session as the header
does. Skip session confirmations remains the way out for people who do not want to be asked. An undo would serve too.

Verify: in the GUI tests, mark two interrupted sessions without tabs, press Delete, and check that nothing is sent
before an answer.

Confidence: confirmed from source; nothing was run. Found in the whole-product user-experience review.

The review of bulk actions also suggested `highest`, because sessions that could be resumed are lost on an ordinary
route, together with their attached files. It called this a judgement, since the user has to press a button that says
Delete and the agent's own conversation files stay on the host.

The marked sessions that still wait their turn cannot be called back. The button's help, "Delete the marked sessions
currently shown", does not say that it acts at once. A test in `bulk_start_tests.rs` (line 299) pins that
Restart/Replace and Delete stand side by side. For the marked bar, asking before any Delete of more than one session,
with the question that already lists them, is the simplest fix. The plan `always-ask-before-hidden-loss` covers other
cases.
