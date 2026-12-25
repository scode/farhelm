# The permission mode can't be changed in an open chat session

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

You are asked to approve edit after edit in an Antigravity (Farhelm) session and would like the agent to accept edits by
itself, or you want it only to plan first. The strip above the prompt shows Permissions beside Model and Effort.
`/model` and `/effort` open lists, so you try `/mode`, which no command matches, and Enter sends it to the agent as an
ordinary message. Clicking the strip does nothing. The way that exists, Restart with, stops the agent and offers only
Guarded and YOLO. Nothing on screen mentions it.

## Details

Farhelm's commands are `/clear`, `/model` and `/effort` (`crates/gui/farhelm-gui/src/direct_agent/slash.rs:226`). The
host already takes a mode change and checks it against the modes the agent offers
(`crates/farhelm-supervisor/src/direct_agent/acp.rs:5314-5333`), and a search found nothing in the desktop app that
sends one. The adapter's comments name the documented modes `default`, `auto`, `accept-edits` and `plan`
(`crates/farhelm-supervisor/src/direct_agent/antigravity.rs:4-6`).

A fix is a command that lists the modes the agent offers, with a clear warning on those that stop asking. Decide with it
what `/clear` and Restart do, since both now put a Guarded session back into an asking mode, which would turn a session
that only plans into one that acts. A smaller fix is to say on the strip or in the menu that permissions change through
Restart with.

Confidence: confirmed from source that the app has no control. Which modes the installed agent lists wasn't checked. An
agent could also advertise a mode command of its own, which the menu would then list.

Suggested bucket: `other`, a missing capability with a slower way round.

Possible cover: `R-QHC43` in `CONTRACT/direct-agents.md` names only `/model` and `/effort` and says "The strip only
shows". It gives no reason for having no way to change the mode.

This came from the whole-product user-experience review at the commit above. It is source analysis only: nothing was
built or run. Line numbers are at that commit.
