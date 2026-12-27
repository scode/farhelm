# A link exposed by opening a drawer can stay inert after the pointer leaves and returns to the same pixel

Reviewed commit: 34ec0856988587e8970d6cb69a357847edb2abb0

## TLDR

Moving away and returning to the same spot can leave a newly revealed address ignoring clicks until another movement
inside the row.

## Details

The independent check found that retrying at the same pointer position still fails. Moving the pointer before another
click is a separate recovery step.

### Evidence at the reviewed revision

The independent check found that retrying at the same pointer position still fails. Moving the pointer before another
click is a separate recovery step.

### Evidence at the reviewed revision

Source and contract review through `a0074f6bfa0191327f5153bc9e35a56e26375e58`. Check the location there as well as at
the cited change. The line numbers can differ.

Reviewer record `composer-1/l12` at `crates/gui/farhelm-gui/src/direct_agent/links.rs:1033`.

Commit `34ec0856988587e8970d6cb69a357847edb2abb0` (extends the existing fold hold to drawer openings)

CONTRACT/direct-agents.md:701-707 and direct_agent/INTERNALS.md:1397-1406 require the hold only until movement. Under
crates/gui/farhelm-gui/src/direct_agent/, view.rs:7400 and links.rs:992-998 arm it. tests/bottom.rs:425-470 puts a
printed address under the original click, then checks only movement within that row. Trace a move sampled directly
outside the transcript, then directly back at the original coordinate without an intermediate move over another row.
links.rs:1091-1115 leaves folded_at intact, 1123-1132 skips repaints while outside, 1033-1040 returns at the original
coordinate, 1054-1059 does not clear it and 1147-1159 renews it. Lines 1282-1289 still reject the press.
vendor/gpui/src/window.rs:7169-7201 dispatches to the current hit, without interpolating intervening positions.
Additional validation: vendor/gpui/src/elements/div.rs:3344-3354 and view.rs:9880-9886 route the leave and return to
left and entered. The window-wide move follower in links.rs:1329-1338,1372 only clears a pending press, leaving
folded_at unchanged. Clear the hold on actual pointer departure from its point, including a move off the transcript,
keeping it for a stationary pointer covered by a layer.

Suggested bucket: other, rare missed click.

Confidence: confirmed from source for the stated sampled positions, no execution.

Possible cover: none

Proposed drop: none
