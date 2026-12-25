# Claude's transcript view left open keeps a finished session at Running

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

A user presses Ctrl+O in Claude to follow a long task in detail, then switches to another session with that view still
open. Claude finishes, but its row goes on pulsing as Running, for hours if nobody looks. No unread mark appears and the
finished sound does not play. The user waits for work that is long done.

## Details

From the whole-product user-experience review at `a81241ccde7526f6b3020e5624c9e9c6accffef9`. Source and contract
analysis only; nothing was run.

Suggested bucket: `high`. The view is Claude's own way to watch a task, knowing when an agent is done is what the list
is for, and the wrong status lasts without limit. One reviewer suggested `other`, since the view must be left open.

`ClaudeReader::read` returns "no information" for a screen whose footer says "showing detailed transcript"
(`crates/farhelm-supervisor/src/agent_kind/screen_reader.rs:947`). `observe_screen`
(`crates/farhelm-supervisor/src/service/ticker.rs`, about 593-645) then keeps the previous reading. Nothing times it
out, although the screen has stopped changing. That is right for a view opened over an idle session, which is the only
case the live check covers, and wrong for one opened during a turn. The model pickers of Claude, Codex and Muse take the
same path.

While the row reads Running, its age grows, it stays under the Running filter, and Restart asks as if it would interrupt
work.

Verify with a sampler test: a working sample, then repeated unchanged transcript screens.

Fix: while such a view is open over a session last seen working, let change counting decide, so that a view that no
longer changes settles to Idle. A quiet tool run seen through the view would then read Idle early. If that is worse,
show the status as unknown after a while.

Confidence: likely. The kept status is confirmed from source. The unverified premise is that Claude leaves the view open
when a turn ends. Whether an approval request closes the view is not known either; if not, a question would be hidden in
the same way. Possible cover: R-9PXZ6 (`CONTRACT/agent-integration.md`) specifies that such a screen "leaves the
previous status in place" and does not accept this result. R-HSP22 accepts wrong status in general. The cost for a
sandbox that is never suspended meanwhile is accepted by R-0AT2H and is not part of this item.
