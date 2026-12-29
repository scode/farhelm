# Credential editor Save reads the live name and secret without verifying the presented draft

Reviewed commit: 5c68c1c4386801657504080c65bb3b5eb13c1119

## TLDR

Saving a credential can submit a name or value that hasn't appeared on screen yet.

## Details

Review settings-4/f1 at 5c68c1c4386801657504080c65bb3b5eb13c1119 pre-existing in the flow reviewed at
15cb208d8d0a210010c1269da05a4d7abaabf75d.

Narrowed after synthesis. misc-7 l2 now covers the recipe footer separately, and misc-1 l3 concerns dismissal after a
failed checkout Save. Under crates/gui/farhelm-gui/src, settings.rs:2349-2359,2376-2381 installs the credential footer
directly. settings/credentials/editor.rs:437-449 captures the editor alone. Lines 210-234 read its current name and
secret, so an edit between presentation and activation can change the write. components/button.rs:1592-95 and
components/mod.rs:559-570 do not check the version. No held mouse assumption needed. Compare settings/editing.rs:285-330
and the test a_footer_drawn_but_not_yet_shown_takes_no_press. Capture the editor identity and edit_revision
(credentials/editor.rs:205-207) and require a matching presented snapshot before dispatch. Check an edit followed by
Save before presentation.

Suggested bucket: other, narrow timing and no established loss. Confidence: confirmed missing guard by source alone.

Possible coverage: R-5NHH8 generally allows early input but R-YT23K preserves explicit guards. R-2JC9M requires
presented draft versions, R-2743Q includes credential footer actions. R-DT3YT applies to direct writes.
