# Restart/Replace vanishes without a reason when one marked session is still running

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

One of a user's hosts reboots. The user marks the whole list to bring the ended sessions back, and one session on
another host is still running. The marked bar shows Stop and Delete but no Restart/Replace. The right-click menu doesn't
have it either.

Nothing says that the running session is the reason, or which session it is. Someone who used the button last month
thinks it has been removed, and restarts the sessions one by one.

## Details

`project` in `crates/gui/farhelm-gui/src/session_list/marking.rs:409-415` offers the action only when every marked
session, apart from retired ones, can be started. The bar (about line 960) and the marked menu (about line 1408) draw it
only then. The test `restart_replace_is_offered_only_while_every_marked_session_has_ended`
(`crates/gui/farhelm-gui/src/session_list/bulk_start_tests.rs:299`) pins the condition.

The same bar treats comparable cases differently. Stop and Delete stay visible and disabled with a reason, and Suspend
and Resume are offered as soon as one session qualifies. Restart/Replace itself already has a disabled state with a
reason, for sessions whose host isn't ready.

How to verify: mark one ended and one running session. The button isn't drawn.

Fix: draw the button disabled, with help such as "1 marked session is still running. Unmark it to restart the others."
Another way is to act on the ended sessions and leave a neutral line on the running ones.

Possible cover: R-3V5KZ says that the action is offered only while every such session has ended, and gives no reason.
The test's comment gives one: a press must never mix restarting what ended with replacing what runs. That explains not
acting on the running session. It does not explain staying silent about it.

Suggested bucket: other. Unmarking the running session brings the button back, once the user works that out. Confidence:
confirmed from source and the test.

From the whole-product user-experience review at the reviewed commit. Everything here comes from reading the source, the
tests and the rules. Nothing was built or run. The behavior is the same on `main` at `f3cacd97a`.
