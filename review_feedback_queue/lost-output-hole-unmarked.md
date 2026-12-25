# Where terminal output was lost, the text on both sides reads as continuous

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

The background service that keeps sessions was down while a build or an agent printed a great deal, and Farhelm could
not keep all of it. The user reopens the session and scrolls back. Text from before the loss runs straight into text
from much later, with no line between them, so a build step seems never to have run or an error seems to follow an
unrelated command. The one notice, "Some earlier output could not be recovered", is above the very oldest line. There it
reads as if only older output were missing.

## Details

Confidence: confirmed from source, not run. Suggested bucket: `other`. The loss is rare (more than 32 MiB unread, or a
very high output rate) and accepted; the harm is misreading what remains.

The host reports the exact range of a gap. `on_gap` (`crates/farhelm-supervisor/src/hosts/terminal.rs:4031-4048`) turns
it into one flag, `history_gap`, and feeds the later output into the kept emulator. It writes nothing into the history.
The flag becomes `history_trimmed` in the terminal's state, and the window draws the notice one row before the oldest
retained line (`crates/gui/farhelm-grid-model/src/viewport.rs:62-77` and `:101-105`; words at
`crates/gui/farhelm-gui/src/terminal.rs:336`). While a full-screen program runs, the notice cannot be reached at all.

Two details make it worse. The flag is never cleared while that terminal runtime lives, so the notice stays long after
the hole has scrolled out of the history. And a snapshot cannot carry the flag (R-KWAS6), so after the next supervisor
restart or update the notice can be gone while the hole is still there.

The top is the right place for the other cause of the same notice, an oversized checkpoint that left out the oldest
lines (R-VFYDK).

`crates/gui/farhelm-gui/src/terminal/tests.rs::trimmed_history_shows_its_notice_above_the_oldest_line` pins the
placement.

Fix: write a marker line into the history where the gap is applied. It then sits in the right place, is saved with the
history, and scrolls away with it. Keep the notice at the top for trimmed oldest history.

Possible cover: R-RVW58 specifies that the notice shows above the scrollback, without saying that the unmarked hole is
accepted. R-32BEC accepts losing the lines. R-GXSPT calls the notice vanishing after a re-adoption a known gap and gives
no reason. If triage reads those as covering the placement, the unmarked join is what remains.

This came from the whole-product user-experience review, by source reading only.
