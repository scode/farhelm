# The custom-command test cannot tell an ignored disabled No click from one that writes No

Reviewed commit: e9b79ca5e284d8880dfbdfe1931ed02140f3a76e

## TLDR

A regression that lets an unavailable choice overwrite the user's earlier answer could pass this test.

## Details

Review report launcher-2/l2 on bcef500963f99ad761abbab05e2b7a4071cb97bb

In crates/gui/farhelm-gui/src/launcher/launch_tests.rs:25-30 the fixture explicitly sets No.
view_tests.rs:7233,7251-7269 uses it twice, checks disabled metadata, clicks No and expects stored false and displayed
Yes. Even if the handler in view.rs:3677-3682 wrote false (draft.rs:1346-1348), Custom still supplies Yes and the later
switch back still shows No. Compare the expected state with that assignment by inspection. Keep the No case, check the
raw answer before the click, and add an explicit Yes or absent answer case that must survive the disabled click and
declaration change. The current component skips handlers at components/radio_group.rs:826-836. This is a test gap only.
Expanded the handler citation to include the assignment at line 3681. See also
crates/farhelm-proto/src/launcher.rs:1027-1033 for the forced Yes.

Suggested bucket: other, limited to test evidence.

Confidence: confirmed by source.

Possible cover: components/tests/radio_group.rs:353 tests the shared click mechanism independently, without the command
override.

Proposed drop: none
