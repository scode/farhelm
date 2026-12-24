# Unpinning a session while the pointer rests on the list disables reordering of every pin below it

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

Pinned sessions can be reordered by a grip or by Move up and Move down. If the user unpins the top one, or moves it to a
group, while the pointer rests over the list, the pins below it lose both ways to reorder. They come back when the
pointer leaves the list or stays still for 5 seconds.

## Details

Bucket: `other`. Temporary: the grips return when the pointer leaves the list. Nothing is lost.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer record `gui-list-nav-2/f3`. Source and contract analysis only, unless the text says
otherwise.

Coverage check when recorded: These rules take the grip and Move actions only from newly pinned rows during a hold, not
from original pins below a row that left. R-KDPKV is about the separator. A code comment describes the behavior, but no
rule accepts it. (CONTRACT/session-list.md R-GDDGH and R-BBVS2)

Location: `crates/gui/farhelm-gui/src/session_list/pins.rs:128`

During the order hold the changed row keeps its slot (R-4M6RN). neighbors() (`pins.rs:128-149`) collects movable pins
with `take_while` over the displayed band, so the first row that is no longer a pin of that band ends the run. Every
original pin after it gets no entry. `Frame::add_rows` (`groups.rs`) builds both the Move targets and the pin band's
draggable items from that map, so those rows also get no grip and are no drop target; `has_visible_pins` stays true, so
the area offers no empty-area target either. A drag already under way on one of those pins ends with nothing sent
(`pin_drag_frame`, `area_of`). The hold itself still treats them as movable: display() in `hold.rs` reorders all
original pins still in their band, across the gap. The function's doc comment describes the behavior ('a pin below a gap
... offers no Move items'), but the spec names only newly pinned rows as losing the actions during a hold (R-GDDGH,
R-BBVS2).

Route: with the pointer over the rows and moved within the last 5 seconds, open the top pin's menu and choose Unpin or
Move to group from the keyboard. The hold stays on when the menu closes, because the pointer never left. Choosing the
item with the mouse usually ends the hold instead, since the menu opens beside the sidebar; in a window narrow enough
for the menu to cover the rows, it stays on.

Verify: in a window test with a, b, c pinned and the pointer over the rows, push a as unpinned; b's and c's grips and
Move items should remain.

Fix: skip rows that left the band instead of stopping at the first one, keeping the original-pins check.

Reviewer's suggested bucket: other. Temporary, and nothing is lost.

Confidence: confirmed by source; not observed in execution.

Possible cover: weak. `CONTRACT/session-list.md` R-1VJTC says an 'eligible row' reveals a grip without defining
eligible. R-KDPKV says unpinning a row inside the run 'shortens it at once', but it is about the separator.
