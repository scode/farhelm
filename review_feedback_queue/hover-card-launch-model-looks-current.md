# The hover card states the launch model, effort and mode as if they were current

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

A user starts Claude with a small model and later switches to a stronger one with the agent's own command. With several
sessions open, they point at rows to find the one on the strong model. The hover card says "Model:" and the small one,
because that is what the session was started with. Nothing on the card says so. The user picks the wrong session or
switches the model again.

## Details

This came from the whole-product user-experience review. It rests on reading the source; nothing was run.

`agent_line` (`crates/gui/farhelm-gui/src/session_list/summary.rs:257-291`) writes the agent's name, its permission
choice and the explicit launch choices, such as "Model: …" and "Effort: …", from the stored launch. The permission
shield's own hover on the same row does label its content with "Launched with" and, for directly integrated agents, with
what was requested at launch.

Farhelm does not read the current model of an agent that runs in a terminal, so the card cannot show it. The wording can
be honest about that.

To verify, read the function and compare it with the shield's text in
`crates/gui/farhelm-gui/src/session_list/row_marks.rs`.

Fix: introduce the line with words such as "Started with".

Confidence: confirmed from source.

Suggested bucket: `other`. It is a matter of wording, and the agent's own screen shows the truth.

Possible cover: R-XJB4D says that the card's agent line keeps the stored launch facts, and R-X68AF says that a later
model or effort choice never shows in the permission hovers. Both decide what is shown. Neither accepts that it reads as
current.
