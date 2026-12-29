# Restart with can enable Restart on an untouched wrapper while showing no edited field

Reviewed commit: 322cd4b40a424c0ba5f16ab2ff94c99934914579

## TLDR

Restart with can offer to stop and restart an agent before the user changes anything.

## Details

Review lifecycle-1/l3 at 322cd4b40a424c0ba5f16ab2ff94c99934914579 exposes a pre-existing comparison discrepancy in its
new marker and test.

crates/gui/farhelm-gui/src/launcher/draft.rs:138–143,811,2181 keeps the original vector in the baseline but joins it for
editing. The commit's stored ["nice -n", "5"] is admitted by crates/farhelm-proto/src/launch.rs:1350–1364. With a
resumable session and otherwise valid settings, request.rs:604–605,797 splits it into three words. The comparison at
:476 therefore fails to disable Restart, while :629 suppresses the mark. CONTRACT/sessions-lifecycle.md:85–88 R-RXD4A
requires inactivity until an edit or conversation. Check the new spaced-word test's button and payload as well. Preserve
the original vector for untouched text when comparing and submitting.

Suggested bucket: other, inconsistent action availability, no evidence of a different shell command or an automatic
stop. Confidence: confirmed by source.

Possible coverage: none.
