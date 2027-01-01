# Wait labels above the viewport move the reader inside a long queue

Reviewed commit: e2c74cb5a8012de460df0bde3741bde9638853b7

## TLDR

While reading a later waiting prompt in a short pane, the text moves down as earlier prompts acquire wait labels.

## Details

Confirmed the missing anchor at the end of the geometry index. Relative to crates/gui/farhelm-gui/src/direct_agent/,
CONTRACT.md:883-893 (R-F20D9) and INTERNALS.md:522-525 (R-Q76YA) require preserving the reader’s place.
view.rs:13869-13896,13902-13943 adds labels after three seconds. :14984,15029-15051 places local rows after the measured
rows in the same scroller. When scrolled up entirely within waiting prompts as tests/reach.rs:857-884 demonstrates,
geometry.rs:517-522 returns one past the last measured row. With unchanged transcript positions view.rs:14529-14546
calls geometry.top on that index, yielding None (geometry.rs:506-509). The correction at view.rs:15144-15168 is skipped.
A new label above the visible prompt therefore increases its top with no offset compensation. tests/waits.rs:474 checks
a reply after a sent prompt instead. Track the first visible local prompt by ID and compare its top between frames for
the same scroll adjustment. Source analysis only.

Suggested bucket: other, temporary loss of reading position in a long queue. Confidence: confirmed.

Possible cover: none

Introduced in 6ded7d91cbb569d51e213fc00649b588702678db.

Trailing review waiting/l5.
