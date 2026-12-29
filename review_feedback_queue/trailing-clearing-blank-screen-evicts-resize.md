# Clearing a blank screen evicts resize surplus and leaves attached viewers with stale history

Reviewed commit: f0c7ecf1261887b75740b6c32cb18d5cde54932f

## TLDR

After shrinking a full terminal onto a blank last row, a program clearing the already blank screen can permanently
discard older output. Reconnecting can make lines disappear.

## Details

Review terminal-5/l5 at f0c7ecf1261887b75740b6c32cb18d5cde54932f

R-KXZG3 retains surplus until output actually scrolls. Height shrink moves rows above the cursor into history without
charging them (grid/resize.rs:103–109,45–54). On primary ClearMode::All (term/mod.rs:2284–2290), grid/mod.rs:508–520
stops at line -1 on a blank screen with history and passes zero to scroll_up. Lines 449–456 and 479–481 still enforce
the normal limit via account_history (310–327), removing oldest rows without incrementing the counter. Once resize has
settled and viewer caught up, grid_output.rs:760–767 has unchanged end and next, and batch_messages at 1049–1063 sends
no empty append on service/grid_stream.rs:849–850. R-1Q9ZE requires matching retained prefixes. Skip accounting when
positions is zero and check a settled full history after height shrink and blank viewport clear, including reattach.

Suggested bucket: highest because retained terminal output can be lost beyond the specified eviction policy. No files or
running processes are lost. Confidence: confirmed by source only

Possible coverage: none
