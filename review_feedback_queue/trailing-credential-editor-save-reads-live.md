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

## Review through e9b79ca5 (settings-1/l8)

Reviewed commit: e9b79ca5e284d8880dfbdfe1931ed02140f3a76e

The credential overwrite puts this in highest because the stored token may be the only copy. The
[recipe case](trailing-settings-recipe-footer-save-lacks.md) stays separate.

A press begun on Save can commit edits made while the mouse button is down. For a credential replacement this can
overwrite the saved token with an unintended value.

Review report settings-1/l8 on 10e444ef500d7d959812222e241d0f9490316fc1 (changed both handlers to gate the save loop,
retained pre-existing live draft reads)

Under crates/gui/farhelm-gui/src, settings/credentials/editor.rs:473-494 checks only busy and blank, then lines 237-252
read the current name and token. settings/recipes/editor.rs:882-887,603-607,623-655 likewise serialize the current
recipe. Neither binds the press to the draft. On Mac the field can keep keyboard focus during a button press
(settings.rs:319, focus.rs:155,1704-1724,2727-2733, CONTRACT/keyboard-focus.md R-K8WN2). A nonblank edit while held
keeps the click listener through redraw (components/mod.rs:578-595). Synthesis confirms the Mac input route in
vendor/gpui_platform_macos/src/window.rs:120-133,2927-2930,3116-3148,3161-3181,3928-3946. Mouse down returns
independently of up. Key events reach the focused input and insert text without waiting for release.
vendor/gpui/src/elements/div.rs:2711-2717,3142-3166,3292-3319 retains the pending press and uses current listeners on
release. crates/farhelm-helm/src/credentials.rs:188 replaces by name. Additional draft evidence:
components/text_input.rs:799-814 masks ordinary typing. settings/credentials/editor.rs:110-133 and
drafts.rs:285-294,381-388 copy changes to the draft and advance its revision. The write-only token is updated in place
at credentials.rs:160-192. settings/recipes/editor.rs:223-242,454-469,786-801 shares the handler with Add host (creation
only). hosts/add.rs:394 keeps focus there too. settings/recipes/draft.rs:203 and settings/recipes/editor.rs:146-160 put
current packages into the outgoing create or update. Settings can also update a saved recipe under its fixed name, e.g.
with changed packages, via crates/farhelm-helm/src/environment/recipes.rs:1232. The issue concerns draft contents, not a
switch of existing row. Compare prompt.rs:1568-1575 and settings/editing.rs:1000-1047 and the custom agent footer. Use a
shown action frame with editor identity and revision, checking again on activation. Verify by tracing a held press
across a nonblank edit with the same Save still enabled. settings/credential_tests.rs:1236-1278 checks a later edit
during a closing Save, not a press held on an enabled direct Save.

Suggested bucket: highest because replacing an existing token can lose its only stored copy. Confidence: confirmed from
source, no execution.

Possible cover: Same credential defect as credentials-1/l5 (00104d8af4791ca51f74f5d0ce43a6bf62ebfd05, #7530), retained
in #7535. Merge that portion once and preserve recipe scope here. templates-2/l4 concerns an Enter availability mismatch
in a separate editor. R-5NHH8 accepts sub-second early input. A held press can span multiple presented frames and
R-2JC9M explicitly guards draft versions. R-DT3YT applies to requests.

Proposed drop: none

### credentials-1/l5

Save can overwrite a write-only token with text entered after pressing the button and send the replacement to hosts. A
recipe can likewise be saved with later edits.

Review report credentials-1/l5 on 00104d8af4791ca51f74f5d0ce43a6bf62ebfd05 (#7530 credential blank guard), also
10e444ef500d7d959812222e241d0f9490316fc1 (both save-loop guards, settings-1/l8). Both retained the pre-existing live
read.

Synthesis extends credentials-1/l5 and settings-1/l8.
vendor/gpui_platform_macos/src/window.rs:120-133,2927-2930,3116-3148,3166-3181,3928-3946 handles down and up separately,
accepts keyboard input between them and passes ordinary text to the input handler without testing the mouse button.
Under crates/gui/farhelm-gui/src/, focus.rs:1704-1724,2727-2733 keeps field focus on Mac.
settings/credentials/editor.rs:111-128,162-166 uses a focused masked field for replacement.
components/text_input.rs:1655-1689 and drafts.rs:284-295 mirror a change to the draft. A valid nonblank edit leaves Save
enabled at editor.rs:473-494. vendor/gpui/src/elements/div.rs:3142-3168,3284-3323 keeps the press through redraw and
components/mod.rs:583-595 passes the release through. settings.rs:1123-1127 checks the loop and dialog.
editor.rs:233-252 reads the current name and token. crates/farhelm-helm/src/credentials.rs:161-193 updates the stored
value by name, incrementing its revision. Recipe Save likewise uses the live draft
(settings/recipes/editor.rs:603-607,623-655,866-888) in Settings and Add host (new recipes only there,
hosts/add/tensorlake.rs:333-344). Additional source confirmation for deduplication:
vendor/gpui/src/platform.rs:2374-2381 forwards the native text to the focused handler. The pinned gpui-base 1.1.0
src/input/base/element.rs:5107 and state.rs:5752-5763,6002,1870-1880 register the handler and emit Change for ordinary
editable input. drafts.rs:381-389 replaces the draft value and bumps its revision before Save starts.
settings/credentials.rs:97-106 puts that value into the replacement. settings.rs:2616-2622 and hosts/add.rs:1738 use the
same recipe footer via settings/recipes/editor.rs:787-789 for Add host. The recipe draft reads the live text fields at
:454-476. Compare settings/editing.rs:978-1041. Bind the press to the presented editor identity and draft revision
without retaining secret bytes. Verify that a valid edit between press and release on an enabled Save requires a new
press.

Suggested bucket: highest because replacement loses the prior stored credential. Confidence: confirmed by source for the
app's handling of interleaved native events. No runtime observation.

Possible cover: Deduplicate with settings-1/l8 retaining both commits and both editor scopes. templates-2/l4 concerns
Enter while a preference write is pending, a distinct availability discrepancy. R-5NHH8 does not excuse a press spanning
presented frames. R-2JC9M, R-DT3YT and R-YT23K protect shown versions. R-665XY drops only an unavailable press.

Proposed drop: none
