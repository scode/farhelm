# Interrupting an agent leaves its approval card up, and the card blocks the corrected request

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

An agent asks to start a session with the wrong folder. The user sees the mistake, interrupts the agent in its terminal
and tells it to ask again correctly. The first card stays up and looks like any other. The corrected request does not
appear, because Farhelm lets a session have only one change waiting. If the user now presses Allow, thinking that it is
the corrected request, the wrong session starts, and no command is left to report it. If they do nothing, the session's
changes are refused until the nine minutes are over. Stopping the session does not withdraw the card either.

## Details

Bucket: `other`. The card shows exactly what it would do, and Deny clears it at once.

The wait in `crates/farhelm-helm/src/approvals.rs:561-578` ends on an answer, the deadline, or the loss of the asking
host's connection. Nothing watches the asking command. `deny_session` (`approvals.rs:276`), which withdraws a session's
cards, is called only when the session is deleted or replaced. The supervisor keeps the asking session's change lock
until the helm answers, and refuses the next change after about half a minute with "an earlier change requested by this
session is still in progress or waiting for the user's approval in Farhelm"
(`crates/farhelm-supervisor/src/service/handlers.rs:3671-3688`).

A fix withdraws the card when the asking command goes away or its session is stopped, or marks it as asked by a command
that has ended. Withdrawing changes what `R-HFCDH` promises to agents whose own tool time limit ended the command, so
marking the card may be the better choice.

Confidence: confirmed from source. That interrupting an agent ends its running command is ordinary agent behavior and
was not checked.

Coverage: `R-HFCDH` specifies that an approval after the command was killed still acts, and `R-3C414` that the session's
next change is refused meanwhile. Neither gives a reason or accepts that the user is not told. `R-S3KVR` covers Delete
only.

From the whole-product user-experience review at the commit above. Source and contract reading only; nothing was built
or run. Line numbers are at that commit. Main at `f3cacd97a` still has the problem.
