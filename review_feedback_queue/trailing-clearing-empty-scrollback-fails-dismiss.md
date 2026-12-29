# Clearing empty scrollback fails to dismiss a checkpoint loss notice

Reviewed commit: f0c7ecf1261887b75740b6c32cb18d5cde54932f

## TLDR

An explicit scrollback clear can leave a recovery warning above fresh output.

## Details

Review terminal-5/f1 at f0c7ecf1261887b75740b6c32cb18d5cde54932f

Correction to the earlier example: a full 2.4 million cell history of ordinary long lines cannot fit on one 1000×1000
screen. The established case is a checkpoint that drops all history under R-AHE63 (snapshot/mod.rs:654–670 sets a
positive countdown even with no survivors). Restore installs the countdown (snapshot/v1/mod.rs:524–549). Primary
ClearMode::Saved checks history_size() > 0 and otherwise explicitly does nothing (term/mod.rs:2301–2310), so
grid/mod.rs:576–584 never advances history_clears. Under the new content policy emulator.rs:381–397 then keeps the last
tick even beyond the row countdown until an eviction, contrary to R-H5R7V. The guard predates the change but the new
policy prolongs the stale warning. Honor explicit primary history erasure even with zero rows. Check trim_remaining
immediately after clearing a restored zero-survivor checkpoint.

Suggested bucket: other because the warning is stale. Confidence: confirmed by source only

Possible coverage: none
