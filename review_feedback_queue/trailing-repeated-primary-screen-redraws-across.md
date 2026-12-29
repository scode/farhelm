# Repeated primary-screen redraws across width changes can leave more history than a full checkpoint restores

Reviewed commit: f0c7ecf1261887b75740b6c32cb18d5cde54932f

## TLDR

Older output kept during resizing can disappear on supervisor restart even when the entire checkpoint fits and no output
scrolled.

## Details

Review terminal-5/l6 at f0c7ecf1261887b75740b6c32cb18d5cde54932f

Correction to the initial lead, width alone suffices. vendor/alacritty_terminal/src/grid/resize.rs:25–54,365–424 keeps
every overflow row, enforcing no ceiling during resize. At 1000 columns and 1000 rows, 1000 independent full rows become
5000 rows at width 200, adding 800 full logical lines to history. An in-place erase from home to bottom
(term/mod.rs:2261–2282) clears only the visible continuation flags and never scrolls. Widening rejoins the 800
historical lines but the 1000 cleared screen rows stay independent (resize.rs:141–152). Cursor-addressed redraws can
fill them without scrolling. Repeated cycles therefore add 800,000 cells each time to an already full history. Two such
cycles over a 2.4 million cell history leave 4000 full rows, within snapshot/mod.rs:686–692 and within 16 MiB for plain
text. Yet snapshot/v1/mod.rs:536–549 installs a fixed 1 million surplus via emulator.rs:134–139.
grid/mod.rs:292–299,310–327 drops 600 rows on restore. R-KXZG3 keeps surplus until output scrolls. Verify by comparing
pre-checkpoint history with a full restored snapshot after repeated redraws. Preserve legitimately accumulated surplus
under the documented restore bounds, coordinating the sender and viewer limits.

Suggested bucket: highest, retained output can be irreversibly lost on recovery, though this needs repeated resizes and
redraws. Confidence: confirmed by source only

Possible coverage: R-VFYDK covers oversized checkpoints, not a full checkpoint here
