# An edit is put up for approval without saying where in the file it goes

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

The agent asks to edit a 600-line file. The approval shows the path, one red line `return value` and one green line
`return None`. The file has many such lines, and nothing says which function this one is in. To judge the change you
have to open the file elsewhere and guess, or allow it blind. The conversation has the same gap afterwards.

## Details

`body_lines` (`crates/gui/farhelm-gui/src/direct_agent/transcript.rs:2591-2620`) lists the path, then the removed lines,
then the added ones, and `detail_rows` (2638-2652) uses it for the approval. `body_row` (2654-2664) adds only a plus or
minus sign. For a diff in the conversation the app does find where the change starts (`changed_region`, 2546), and
doesn't show it. A request's diff arrives without the identical lines around the change (`diff_as_drawn`,
`crates/farhelm-proto/src/direct_agent.rs`), so its position is already lost. The only hint is a path with a line number
when the agent itself sends one.

Fix: send the number of the first changed line with the reduced diff, or keep a few lines of context on both sides.
Either changes the stream and needs a protocol bump.

Suggested bucket: `high`, since it affects what the user consents to on every edit. `other` can be argued, as the path
and the change are shown and are correct. Confidence: confirmed from source. Not verified: whether Antigravity sends a
line number with its edits, which would soften this.

Possible cover: R-BGGMT says "Drawing more of a diff (context, line numbers) would make the ask bar show less than the
agent asked about". That explains why the app can't add it alone; it doesn't say that an edit without its place is
acceptable. `distant-edits-drawn-as-rewrite` from the same review is about unchanged lines drawn as changed, and one new
diff format could settle both.

This came from the whole-product user-experience review of the reviewed commit. It rests on reading source and spec;
nothing was run. The code concerned is unchanged on main at `f3cacd97a`.
