# Selecting text just after resizing a terminal with long scrollback can copy old lines instead

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

After you resize a terminal, Farhelm reloads its scrollback in pieces while the screen stays usable. If you select text
on the screen during that reload, the selection slides away into the scrollback as each piece arrives. Letting go then
copies old lines, or, if you were still dragging, everything from an old line down to the pointer.

## Details

Bucket: `other`. Wrong text reaches the clipboard, but only in a window that is usually short, and the highlight visibly
moves off the selected text. `high` is arguable, since a resize followed by a selection is ordinary use.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer records `grid-model-2/f9`, `grid-model-1/f15`. Source and contract analysis only, unless
the text says otherwise.

Coverage check when recorded: R-8P5PE and R-ARNEJ require the resend in pieces and say nothing about selections made
during it. R-N3K87 accepts only the cost of a resend after a palette change.

Location: `crates/gui/farhelm-grid-model/src/lib.rs:485`

Screen row 0 is numbered `screen_base()`, the line after the newest history received
(`crates/gui/farhelm-grid-model/src/lib.rs:485-487`). When history changes shape (a size-changing resize, an erasure, a
restored emulator, a redefined palette entry), the supervisor sends `history_reset` and then the whole history oldest
first, one bounded piece per live cycle: `HistoryCursor::read_within` restarts at the oldest line held
(`crates/farhelm-supervisor/src/grid_output.rs:720-795`), limited to `LIVE_HISTORY_LINES` = 1024 lines or
`LIVE_HISTORY_BYTES` = 256 KiB by a high estimate (`crates/farhelm-supervisor/src/service/grid_stream.rs:212-220`).
R-8P5PE says the resend 'goes out over many cycles with the screen current in each'. So after the first piece the base
is near the oldest line, and every later piece raises it by the size of that piece while the same screen stays shown.
`TerminalView::sync` (`crates/gui/farhelm-gui/src/terminal.rs:606-637`) clears the selection on the reset, but later
pieces are ordinary appends, which keep it. A selection made after the first piece on screen row y holds number base+y;
the next piece of more than y lines makes that a scrollback line. `end_selection`
(`crates/gui/farhelm-gui/src/terminal/attached.rs:4413-4424`) copies whatever the numbers name now, and
`extend_selection` (4290-4326) keeps the old anchor, so a further move selects from that scrollback line to the pointer.

How long: cycles are at least 8 ms apart (`MIN_CYCLE_INTERVAL`). A full 12,000-line scrollback needs at least 12 pieces,
so about 0.1 s at the very least. The byte limit makes it longer for styled text: the estimate charges 64 bytes per run
besides its text, so a 200-column row colored cell by cell counts for about 13 KB, some 20 rows per piece and hundreds
of cycles, which is several seconds before any network delay. These times are computed from the constants, not measured.
The reload starts about 250 ms after the resize settles.

The same thing happens without a reset when a burst of output leaves more history owed than one piece holds. While
pieces are arriving, the last scrollback line received also sits next to screen row 0 as if they were adjacent, so if it
soft-wraps, a copied logical line or a printed address can be joined across them.

The doc comment on `screen_base` covers only the attach: 'catch-up visibility prevents users anchoring to that
provisional numbering during attach'. Nothing hides or freezes the screen during a live resend.

Verify in the grid model: after a frame, apply `history_reset` and a history piece, take the text of a screen range,
apply the next piece, and take the text of the same range again.

Fix: let the client know the screen's true base during a resend (the sender has it as `HistoryBatch::end`), or keep
selection anchors on screen rows separate from history numbers until the resend is complete.

While lines are still owed, the live frames carry no shift: `scrolled` is 0 unless `batch.owed() == 0`
(`crates/farhelm-supervisor/src/service/grid_stream.rs:757-770`). So the screen's rows stay put while their numbers
move. The lines the selection then names are kept, so `trim_before` does not drop it.

By the module's own figures, 12,000 lines are 2.5 MB of typical output and up to 86 MB in true color, so a slow link
sets the duration. During an attach, the placeholder hides the problem.

Test gap: no test was found that holds a selection across appends without a matching shift.
`shifts_resize_and_coalesced_damage` (`crates/gui/farhelm-grid-model/tests/model.rs`) always pairs one appended line
with a shift of one.

Alternative fixes: have the wire carry the number of the screen's first line (or the history's end) with each frame or
reset, which also repairs the numbering after a cleared scrollback, or have the GUI drop or re-anchor a selection on the
screen when history grows without a shift.

Confidence: confirmed by source reading, not executed.

Possible cover: R-8P5PE and R-ARNEJ require the chunked resend but say nothing about selections made during it. R-N3K87
accepts only the cost of a resend after a palette change.
