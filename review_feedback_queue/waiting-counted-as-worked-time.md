# Hours of waiting for the user are shown as time the agent worked

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

You send a prompt in the evening and leave. The agent's first step needs your approval. In the morning you allow it, the
command takes ten seconds and the turn ends. The row now reads `Worked for 8h 00m`. You conclude that a command hung or
that the agent burned hours. The wait is shown on the approval's own line, if you look for it.

## Details

When a turn has exactly one group of work, `work()` gives that group the turn's whole time
(`crates/gui/farhelm-gui/src/direct_agent/transcript/work.rs:318-324`), and `label` words it as `Worked for` (89-92). An
answered request divides work into groups, so with work on both sides the neutral `Turn 8h 00m` appears. When the
request comes before any other work, or only the reply follows it, one group is left and the wait is called work. A form
the user takes long to answer has the same effect.

Fix: use the neutral wording when the turn contains an answered request or form, or subtract the waits, which are known.

Suggested bucket: `other`. The number is explained nearby. Confidence: confirmed from source.

Possible cover: R-3WY57 says the header "says how long the turn took, waits included, and never how long the agent
thought or its tools ran". That fixes the number, and `Worked for` says something else.

This came from the whole-product user-experience review of the reviewed commit. It rests on reading source and spec;
nothing was run. The code concerned is unchanged on main at `f3cacd97a`.
