# Farhelm discards the agent's report of how full its context is

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

You work in one conversation with Antigravity for hours. As its context fills up, answers can get worse and earlier
instructions can be forgotten. Nothing on screen suggests `/clear` beforehand, and you can't look up how much room is
left. The agent tells Farhelm after every step, and Farhelm throws the figure away.

## Details

`on_update` accepts a `usage_update` and does nothing with it
(`crates/farhelm-supervisor/src/direct_agent/acp.rs:4531-4537`); the comment says Farhelm "doesn't display usage". The
protocol's message carries the tokens used and the size of the window (the test at `acp/tests.rs` sends `used` and
`size`). The `TODO.md` entry "Show an Antigravity (ACP) turn held only by background commands as idle" records from a
live probe of `agy acp` 1.5.30 that the update arrives at the end of every step.

Fix: keep the last reported figure with the session and show it near the model and effort, at least once it is high.

Suggested bucket: `other`. A missing aid, not a malfunction. Confidence: the discard and the arrival of the updates are
established. Not verified: that Antigravity fills in both figures.

Possible cover: R-GB1W8 calls these "routine updates Farhelm has no use for" and has them consumed without a notice.
That is why no notice appears; it doesn't say why the user shouldn't see the figure.

This came from the whole-product user-experience review of the reviewed commit. It rests on reading source and spec;
nothing was run. The code concerned is unchanged on main at `f3cacd97a`.
