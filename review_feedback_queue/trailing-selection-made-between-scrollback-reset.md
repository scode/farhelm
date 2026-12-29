# A selection made between the scrollback reset and empty history messages can copy the wrong row

Reviewed commit: 737db4c7423f020d22576ebd6d8e7aea8310609c

## TLDR

Clearing scrollback can still move a new selection to different text if the connection pauses between two updates. No
further scrolling is required.

## Details

Review terminal-1/l7 at 737db4c7423f020d22576ebd6d8e7aea8310609c

Static analysis confirms this remaining case of R-ARNEJ. crates/farhelm-supervisor/src/grid_output.rs:1043–1057 emits
reset then numbering separately. crates/farhelm-supervisor/src/service/grid_stream.rs:869–870,902 can pause between
sends. crates/gui/farhelm-gui/src/terminal/attached.rs:1137–1153 applies available events then yields.
crates/gui/farhelm-grid-model/src/lib.rs:404–408,498 temporarily makes the screen base zero. A selection at row 3 then
names line 3 (crates/gui/farhelm-gui/src/terminal.rs:677–682). If one line had scrolled off before erasure, the empty
history sets base 1 (:377 of the model), with unchanged screen. terminal.rs:636–644 trims only before line 1, leaving
line 3 selected at row 2. Larger bases can discard the selection. terminal/tests.rs:1026 applies both messages together,
excluding this split. Carry the next base atomically in reset or rebase intervening selections and gestures when the
first numbering arrives. Check split delivery with unchanged screen and nonzero base.

Suggested bucket: other, narrow timing and copy error, no established loss of work. Confidence: confirmed by source, no
runtime verification.

Possible coverage: none

### Related report from terminal-5/f3

A selection made while scrollback clearing is being delivered can copy a different row from the same unchanged screen.

Review terminal-5/f3 at 737db4c7423f020d22576ebd6d8e7aea8310609c

grid_output.rs:1043–1057 sends reset and numbering separately. service/grid_stream.rs:869–870,902 can pause between
sends and terminal/attached.rs:1137–1153 drains only available events. farhelm-grid-model/src/lib.rs:404–408,498 makes
the base zero. terminal.rs:677–682 then assigns line 3 to screen row 3. A following empty history at first=1 changes the
base at lib.rs:377 without moving screen contents. terminal.rs:636–644,669–673 trims only before 1, retaining 3 which
now resolves to row 2. This is an already applied partial update, independent of any early key delivery exception.
Include the new base in reset or rebase intervening selections and gestures. Check a selection between the two messages
with a nonzero base. terminal/tests.rs:1036 applies both together.

Suggested bucket: other, wrong copy under split delivery with no established loss of work. Confidence: confirmed by
source only

Possible coverage: terminal-1 l7, same issue. R-ARNEJ

### Related report from navigation-1/l6

A held double-click can copy text from another row when switching tabs after scrollback clears.

Review navigation-1/l6 at 737db4c7423f020d22576ebd6d8e7aea8310609c (terminal-1 l7, not introduced by 556450086)

crates/farhelm-supervisor/src/grid_output.rs:740-766,1043-1055 emits reset then separate empty history with nonzero
first after erasure (vendor/alacritty_terminal/src/grid/mod.rs:576-589). service/grid_stream.rs:850,869-871 sends
individually. crates/gui/farhelm-gui/src/terminal/attached.rs:1137-1146,1177-1184 drains only currently queued events up
to BATCH, so no pair atomicity is guaranteed. In the gap screen_base is zero
(crates/gui/farhelm-grid-model/src/lib.rs:404-408,497-508). A double-click below the new first line number survives
terminal.rs:634-643 trimming as the base rises, but now names a different row. On hiding the tab,
attached.rs:2022,2058-2069 compares the same numbers and 5033-5039 copies the text at the old columns in the newly
mapped row. Verify by tracing any positive base smaller than the clicked row index. Invalidate selections or rebase when
establishing post-reset numbering. Existing reset and hover tests do not interleave selection here.

Suggested bucket: other, rare wrong clipboard contents. Confidence: confirmed by source, no execution.

Possible coverage: terminal-1 l7, consolidate there
