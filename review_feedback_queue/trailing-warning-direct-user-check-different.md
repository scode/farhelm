# A warning can direct the user to check a different live shell after fallback numbers shift

Reviewed commit: da3e4a1eefde9c39fb4fd1bea6f16fa0f0953e42

## TLDR

After an earlier shell closes, the warning can name another open shell instead of the one where input may be missing.

## Details

Review terminal-8/l5 at da3e4a1eefde9c39fb4fd1bea6f16fa0f0953e42

Resolved from source. CONTRACT/terminal-tabs.md:162-165 allows tabs from an older build without stored numbers. For
three such tabs A, B, C, a report on B stores Terminal 2. A's exit leaves B at 1 and C at 2 under
crates/farhelm-proto/src/lib.rs:2666-2695. crates/gui/farhelm-gui/src/terminal/set.rs:2067-2076,2109-2152 updates the
surviving streams. crates/gui/farhelm-gui/src/session_pane/input_warning.rs:40-56,100-107,146-151 still displays B's old
number. B and C can even both have warnings reading Terminal 2. R-48MNQ requires identifying the affected terminal.
Resolve the saved tab ID against the displayed roster when drawing, retaining a historical label for a departed tab.
Preserve dismissal identity across updates.

Suggested bucket: other, a misleading check instruction for legacy tabs. No wrong-target write is established.
Confidence: confirmed by source.

Possible coverage: R-PEVNX accepts a new tab taking a departed tab’s number while a notice remains. Here B never
departed and C was already present. R-ATZEG addresses Stop notices derived from differing lists or versions, not this
same-window warning.
