# Repeated redraws during resizing can make the desktop silently clip history the live host still holds

Reviewed commit: f0c7ecf1261887b75740b6c32cb18d5cde54932f

## TLDR

After enough width changes with in-place redraws, the oldest retained output can be missing even on a fresh attachment.

## Details

Review terminal-5/l7 at f0c7ecf1261887b75740b6c32cb18d5cde54932f

service/grid_stream.rs:200–206 assumes only one viewport can enter history beyond the normal limit. As in l6,
grid/resize.rs:25–54,365–424 pushes rows into history on narrowing, and in-place erase below from home
(term/mod.rs:2261–2282) leaves no soft wraps on screen for widening to rejoin. With 1000 rows of 1000 cells narrowed to
200 and widened again, each cycle can retain another 800 independent full lines without scrolling. With 12,000
previously retained short lines, 16 cycles give 24,800 rows. service/grid_stream.rs:488–500,515–544 advertises 4 million
and forwards all. grid.rs:448–451 limits width 1000 to 24,004. farhelm-grid-model/src/lib.rs:377–400 removes 796 rows
even when oldest has not moved. Compare sender and viewer oldest after settled reattachment, without restoring any
checkpoint. Reconcile live accumulation and viewer bounds under R-KXZG3 and R-1Q9ZE, including repeated redraws.

Suggested bucket: other, exceptional geometry and repeated redraws, host still holds the output. Confidence: confirmed
by source only

Possible coverage: l6 shares a faulty single-viewport assumption but concerns permanent restore loss
