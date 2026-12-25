# Restart/Replace deletes marked sessions that can't resume, without asking or saying which

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

After a reboot a user marks ten interrupted sessions to bring them back and clicks Restart/Replace. Seven resume. The
other three can't: a shell, a custom command, and an agent whose conversation Farhelm never captured. Farhelm deletes
those three and starts empty sessions with the same titles.

Unless one of the sessions to be replaced has an open terminal tab, nothing asks first, and the button's only
explanation is "Restart when possible, Replace when not". Nothing says which sessions were replaced, before or after.
The output the user could still scroll through in those sessions is gone, along with files attached to them. When the
user replaces one such session from its own menu, Farhelm asks first and says that the conversation is discarded.

## Details

`How::of` (`crates/gui/farhelm-gui/src/session_list/bulk.rs:478-500`) picks Restart when the session offers it, and
otherwise Replace when nothing in the session may still be running. `bulk_start` (lines 1384-1455) sends the batch at
the press. The helm creates the replacement, copies the group, pin and mute, and deletes the old session
(`finish_replacement`, `crates/farhelm-helm/src/sessions.rs:5275-5378`). A successful Replace leaves no message. The
test `each_session_restarts_when_it_can_and_is_replaced_only_when_nothing_runs`
(`crates/gui/farhelm-gui/src/session_list/bulk_start_tests.rs:362`) covers the choice.

The single Replace goes through `replace::begin` (`crates/gui/farhelm-gui/src/session_list/replace.rs:298-315`), which
asks for every Replace unless Skip session confirmations is on and the session has no open terminal tab, also when the
session has ended. Its question says "replacing discards the conversation" (`replaced_program`, line 80).

How to verify: read `How::of` and `bulk_start` beside `replace::begin`.

Fix: ask whenever any marked session would be replaced. The question exists: since the plan
`always-ask-before-hidden-loss` the press asks once, listing every session and whether it restarts or is replaced, when
a session to be replaced has an open tab. `StartTarget.asks` decides that. Skip session confirmations can turn the
question off. The least that helps is to put both counts in the button's help and to leave a line on each replaced
session.

Possible cover: R-4B1FS says that it runs on the click with no question unless a session it would replace shows an open
terminal tab, R-CH7N8 fixes the help text, and R-9H18Q allows the unasked Replace when nothing may still be running.
They specify the behavior, and none says that losing the old session unannounced is accepted or why. A code comment
calls the help text the maintainer's words, so the wording is deliberate. The plan `always-ask-before-hidden-loss` left
the press unasked when no session to be replaced has an open tab, but it was deciding only about open tabs.

Suggested bucket: highest, because it is a judgement whether the loss crosses that line. What goes is the old session's
terminal output, its attachments (R-AR0S4) and its entry. No conversation that Farhelm knew how to resume is lost, and
the button does name Replace. If that output does not count as the user's work, this is high. Confidence: confirmed from
source.

From the whole-product user-experience review at the reviewed commit. Everything here comes from reading the source, the
tests and the rules. Nothing was built or run. The behavior is the same on `main` at `f3cacd97a`.
