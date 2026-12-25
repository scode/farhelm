# The YOLO shield stays amber after the agent is switched back, and its hover does not say that it will

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

In a session started with checks on, the user turns on the agent's always-approve mode for one step and then switches
back. The agent's own screen shows the checked mode again, but Farhelm's list keeps the amber shield. Hovering says that
YOLO was observed on the agent's status line. The user concludes that the switch back failed, or that Farhelm is wrong,
and tries again. The shield stays on purpose until the session is restarted, and the hover does not say so.

## Details

This came from the whole-product user-experience review. It rests on reading the source; nothing was run.

Farhelm keeps the first sighting of a no-checks mode for the rest of the agent's run and ignores later readings of a
safer mode (`observe_permission`, `crates/farhelm-supervisor/src/service/ticker.rs:503`). The hover paragraphs are at
`crates/gui/farhelm-gui/src/session_list/row_marks.rs:182-199`. For a mode read from the screen they say "YOLO observed
on the agent's status line", the mode, and "Best effort; allow rules, hooks and managed policy are not visible." That
last sentence is hard to follow, since it does not say what is best effort or to whom those things are not visible. The
hover card adds ", YOLO observed" with no explanation either.

To verify, read those paragraphs.

Fix: keep the shield as it is and say what it means, for example "Farhelm saw this agent in always-approve mode during
this run. The warning stays until the session restarts, even if you switched back."

Confidence: confirmed from source.

Suggested bucket: `other`. The shield errs on the safe side; only its explanation is missing.

Possible cover: R-P951M accepts the shield staying amber, with a reason, and this item does not question that. The rule
does not mention what the hover says about it.
