# Update refusal test stopped checking that the destination is visibly drawn

Reviewed commit: bd8bf55c6f438431e7bb9b332b0e6becac0b2f66

## TLDR

The test could pass if a failed host update still named its destination to a screen reader but stopped showing it to
sighted users.

## Details

Review agent-2/f2 at bd8bf55c6f438431e7bb9b332b0e6becac0b2f66

The test at crates/gui/farhelm-gui/src/hosts/update/tests.rs:218-246 promises the destination and previously checked
painted.contains("dev@build-box"). The change replaces that assertion with label alone. hosts/remove/tests.rs:159-160
reads the spoken name, independently of painted text at 164-172. hosts/refusal.rs:255 currently supplies both through
HostSentence. Check the diff and the two helpers. Keep the spoken check and separately compare the painted destination
using the helper that accounts for host text formatting. No visible regression observed or claimed.

Suggested bucket: other, lost test coverage. Confidence: confirmed by source.

Possible coverage: none
