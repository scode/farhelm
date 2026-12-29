# A former symlink hides recent setups for the real directory now at its path

Reviewed commit: b606f043e1311adf09c1ecbb4aeaa7dfddcc10b2

## TLDR

After a symlink is replaced by a directory and the user launches there, New can still offer the old folder's setups
while hiding the new one.

## Details

Review launch-1/l1 at b606f043e1311adf09c1ecbb4aeaa7dfddcc10b2

Updated after tracing the writer and reply. crates/farhelm-helm/src/sessions.rs:2539–2546 supplies requested and
resolved paths, store.rs:12069–12070 records ordinary folders, store.rs:12410–12413 reads newest first, and
sessions.rs:597–606 returns both rows unchanged. crates/farhelm-helm/src/store.rs:169–185 stores by canonical path,
retaining two rows for the same spelling when its destination changes. A former link /work to /old followed by a launch
in a real /work gives two proven rows. crates/gui/farhelm-gui/src/launcher/recents.rs:101–116 skips the newer /work →
/work even when proven and takes /work → /old before consulting launches. Lines 206–215 therefore exclude the newer
resolved launch. Previously the first matching saved spelling won. Extend aliases_group_by_canonical_folder with both
proven rows. Respect a proven self-mapping and only skip unresolved self-mappings.

Suggested bucket: other, incorrect suggestions for a changed folder layout. Confidence: confirmed by source.

Possible coverage: none
