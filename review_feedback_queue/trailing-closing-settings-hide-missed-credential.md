# Closing Settings can hide missed credential deliveries when the editor saves before its turn

Reviewed commit: ee8ef7294a6638d7905fca7dd27083d0d0bb45c9

## TLDR

A credential can be saved but fail to reach hosts while Settings closes without showing the warning.

## Details

Review settings-4/l3 at ee8ef7294a6638d7905fca7dd27083d0d0bb45c9 Reviewed commit:
15cb208d8d0a210010c1269da05a4d7abaabf75d (reviewed change to R-MBG7X and finish_loop, incomplete coverage of a
pre-existing bookkeeping gap).

Relative to crates/gui/farhelm-gui/src, settings/editing.rs:760-780 orders File types, Notifications, then Credentials.
While the first save is outstanding, the visible credential editor still allows its own Save (settings.rs:2349-2359,
settings/credentials/editor.rs:437-449,210-237) on a separate credential key. That request can precede the Notifications
write even on an ordered channel (crates/farhelm-proto/src/ui_channel.rs:12-16). Move to search while waiting. A
successful replacement with missed hosts increments delivery_generation and removes the editor
(settings/credentials/editor.rs:240-247, settings/credentials.rs:483-490). Once Notifications succeeds the loop skips
the missing editor at settings/editing.rs:1007-1013. Only a credential dispatched or joined by the loop sets the warning
flag at 1037,1067-72. Lines 1087-1129 and 1622-1640 then close over the hidden report contrary to R-MBG7X. Compare the
delivery count across the whole closing sequence as the waiting close already does at 1827,1905. Verify by tracing those
ordered replies and checking the moved-on branch retains search with the delivery notice. Revision after source history
check. #5104 introduced the per-dispatch delivery count. #7042 still relies on that count for the new report.

Suggested bucket: other, uncommon overlap hides actionable information but the credential is stored. Confidence:
confirmed by source only.

Possible coverage: R-MBG7X, R-JTP60 require the report, no acceptance found.
