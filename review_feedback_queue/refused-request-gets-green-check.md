# A refused or unanswered permission request is kept with a green check mark

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

You reject the agent's request to delete a directory and go on. An hour later you scroll back to see what you allowed.
Every answer has the same green check mark in front, the rejected one too. It differs only in the dim words of the
button you chose, which the agent wrote. A request that went away because the turn ended reads "withdrawn", also behind
a green check mark, without saying why.

## Details

The line for an answered request always gets `Mark::Answered`
(`crates/gui/farhelm-gui/src/direct_agent/transcript.rs:2366-2380`), a check mark that the view colors like added lines
(`view.rs:7098`). The model knows better: the item stores whether the answer refused (`transcript.rs:1205-1260`).
Withdrawals come from the host when a turn ends, is cancelled, or output was lost (`withdraw_permissions`,
`crates/farhelm-supervisor/src/direct_agent/acp.rs:3562`).

Verify by reading that arm, which ignores its `refused` field. Fix: use the check mark only when an option that allows
was chosen, a cross or neutral mark for a rejection, and "not answered" with a neutral mark for a withdrawal.

Suggested bucket: `other`. The words are right, but the mark says the opposite. Confidence: confirmed from source.

Possible cover: R-F20D9 wants one line recording the answer and does not name the mark.
`refused-action-row-hides-refusal` from the same review is about the action's own row.

This came from the whole-product user-experience review of the reviewed commit. It rests on reading source and spec;
nothing was run. The code concerned is unchanged on main at `f3cacd97a`.
