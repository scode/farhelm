# Manual uninstall says to delete the preview path even if the selected Mac app moved before confirmation

Reviewed commit: 4e7c87a805b8ca730db9cc391e94d59c40fd9bb2

## TLDR

If another folder now occupies the selected app's old location, the new instructions tell the user to delete that folder
after restarting.

## Details

Review misc-6/f1 at 4e7c87a805b8ca730db9cc391e94d59c40fd9bb2

crates/farhelm/src/uninstall.rs:447–475 passes the preview's app.root when taking the Applications lock before opening
and comparing the app folder. On a volume without locking support, uninstall/locks.rs:186,208–219 gives an unconditional
“Then delete” instruction naming that location. The real removal path rechecks ownership under lock, but this branch
returns before that check. A moved app's old name can already refer to a different folder during confirmation or after
the required reboot. The direct message test at :519–533 actually requires unconditional wording. Identify it as the
preview location and tell the user to verify it still holds the same app and no other work before removing it, otherwise
leave it alone. Compare CONTRACT/install-local.md R-CW4MZ and R-E9EEE. Additional validation: uninstall.rs:179–213 waits
for confirmation, :498–503 would normally reject a changed plan. The existing test at :1277–1289 and
CONTRACT/install-local.md R-4MCFN explicitly cover an app swapped at the same path. This is the earlier advice branch
only. The unsupported lock is local, with no SSH exit status dependency (hosts-7).

Suggested bucket: highest, following explicit deletion advice could discard unrelated files. Confidence: likely,
requires path replacement and manual compliance on an unsupported volume. No automatic deletion or runtime observation.

Possible coverage: hosts-16 stale advice during cleanup may cover the same wording. R-6W247 requires manual steps,
without accepting stale targets.
