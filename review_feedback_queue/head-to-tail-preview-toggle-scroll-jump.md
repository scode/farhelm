# Head-to-tail preview switch jumps chat scroll by up to 11 lines

Reviewed commit: ef4d681eb9f80b57e9011af7a9cb1ecfc6faa285

## TLDR

When a completed command with 13 to 24 lines of output is shown in its 12-line collapsed preview and the agent amends it
to failed or cancelled, the chat transcript can jump upward by up to 11 lines instead of holding the reader's row or
following content in place.

## Details

In `crates/gui/farhelm-gui/src/direct_agent/transcript.rs:569-616`, `ItemRows::body_survivor` computes
`old = top.max(first)`, `line = self.earlier + (old - first)`, `from = old + new.earlier.saturating_sub(line)`, and
`to = next + line.saturating_sub(new.earlier)`, then accepts `Survivor::kept(from, to)` whenever
`from < self.rows.end && to < end` (lines `584-592`). Because `self.rows` includes the trailing head toggle at
`self.rows.end - 1` (`crates/gui/farhelm-gui/src/direct_agent/transcript.rs:2566`), `from == self.rows.end - 1` passes
`from < self.rows.end` even though that row is the `… N more lines` control rather than output line 13:

1. When `top` is that head toggle (`self.toggle == Some(top)`, `old - first == 12`) on a 13–24 line command switching
   from `Preview::Head` (`!self.tail()`) to `Preview::Tail` (`new.tail()`, `new.earlier` in `1..=12`),
   `from == self.rows.end - 1` and `to = new.rows.start + 2 + (12 - new.earlier) < end`, returning
   `Survivor::kept(self.rows.start + 13, to)` (up to 11 rows higher in the new layout). That anchors the bottom of the
   command to a middle/top line of the tail preview, jumping the viewport upward by up to 11 lines and pushing the
   following reply down instead of letting the next item hold the place (`R-Q76YA`,
   `crates/gui/farhelm-gui/src/direct_agent/INTERNALS.md:438-441`).
2. On a 24-line command (`new.earlier == 12`) switching from collapsed `Preview::Head` (`out 1..12` + toggle at
   `start + 13`) to collapsed `Preview::Tail` (`toggle` + `out 13..24`), the two previews are disjoint, yet for any
   `top` in `start + 1..=start + 13`, `from = old + (12 - (old - first)) == start + 13 < self.rows.end` and
   `to == new.rows.start + 2`, returning `Survivor::kept(start + 13, new.rows.start + 2)` instead of falling through to
   the disjoint stand-in (`Survivor::stand_in(old, next + (old - first))`), jumping the viewport upward by 11 lines.

Shipped trigger route: confirmed in `crates/farhelm-supervisor/src/direct_agent/acp.rs:5493-5541`
(`AcpDriver::update_tool` matches already-ended calls and can emit a second `ToolCallFinished` amending `Completed` to
`Failed`; Codex ignores post-completion updates).

To verify: in a `transcript.rs` unit test (with the work group open at row 0 so the command header is at `start = 1`,
`out 1..=12` at rows `2..=13`, `… N more lines` at row `14`, and a following item at row `15`), build a 20-line and a
24-line completed command in collapsed head preview followed by another item, amend the outcome to
`ToolOutcome::Failed`, and check `completed.positions.survivor(&failed.positions, top)`: for the 20-line command with
`top = 14`, it returns `Some(Survivor::kept(14, 7))` instead of `Some(Survivor::kept(15, 15))`; for the 24-line command
with `top = 2`, it returns `Some(Survivor::kept(14, 3))` instead of `Some(Survivor::stand_in(2, 3))`.

Fix: compute `let old_end = self.rows.end - usize::from(self.toggle.is_some() && !self.tail());` and gate the body-line
match on `from < old_end && to < end`, handling the head-toggle expansion case
(`self.toggle == Some(top) && !self.tail() && !new.tail()`) explicitly so a trailing head toggle only maps to body line
`DRAWER_LINES` when staying in head layout.

- **Suggested bucket**: `other` (narrow scroll-anchoring jump when an ACP agent amends a 13–24 line collapsed command
  from completed to failed/cancelled; no data loss or security impact).
- **Confidence**: confirmed (source inspection at `714c95a7238ddf6eb66c5f2e0f8ae7cdb13da44b`).
- **Possible cover**: none (`R-Q76YA` explicitly forbids holding a body toggle that moves to the other end of the body).
- **Provenance**: trailing code review (`9fd21953..714c95a7`, `direct-agent-gui/f1`).
