# On macOS a held Save can commit subsequent typing in Templates and Rename

Reviewed commit: e9b79ca5e284d8880dfbdfe1931ed02140f3a76e

## TLDR

While a click on Save is held down, typing still edits the field. Releasing the mouse can overwrite a stored template
with the later draft or save a different title than the one the user pressed Save on.

## Details

Review report templates-2/l5 on 3816a07e90b17a243ecc8e0f837905cc530f80d9

Confirmed the new focus route. Under crates/gui/farhelm-gui/src/, templates/dialog.rs:418 and session_list/rename.rs:304
switched the parent from taking focus to keeping it (CONTRACT/keyboard-focus.md:843-848 R-K8WN2, layers.rs:1257-1263,
focus.rs:1704-1724,2727-2733). A Mac button press therefore leaves the field editable. Trace a dirty command edited
again without changing layout while holding enabled Save. templates/editor.rs:664-696 updates the draft. The same Save
remains enabled at 1625-1655 and checks editor identity only. components/mod.rs:578-595 and
vendor/gpui/src/elements/div.rs:3142-3167,3292-3320 retain the pointer press through redraw and invoke current listeners
at release. templates/dialog.rs:639-648 and templates/editor.rs:1060-1097 send the later draft.
session_list/rename.rs:943-956,601-624 similarly samples the title and revision only on activation. Additional checks
establish the change of command as well as the content. With Name focused in an already dirty template, a valid unused
name typed during the press turns an in-place save into an atomic rename that moves shortcuts
(CONTRACT/templates.md:705-716 R-TSDZ2, templates/CONTRACT.md:161-166 R-Y3VFW). Rename's live title is updated via
session_list/rename.rs:516-523,703-710 and drafts.rs:285-294,381-388. Compare CONTRACT/helm-connection.md:329-338
R-G9KB0 and prompt/CONTRACT.md:209-213,251-256 R-DT3YT and R-2TZ5M. Verified native input delivery separately at
vendor/gpui_platform_macos/src/window.rs:120-134,3121-3149,3161-3183,3928-3946. Mouse-down and mouse-up are independent
callbacks and text reaches the retained input. focus.rs:155 and components/button.rs:1595-1626 route the button via the
Mac click policy. templates/editor.rs:1721-1726 applies typed names. vendor/gpui/src/elements/div.rs:2355-2362,2710-2718
clears on drag or missing listeners, neither needed here. Capture the presented editor and draft version at press and
refuse a changed version on release, retaining the new focus policy and normal keyboard activation.

Suggested bucket: other, uncommon interaction in an editable form. No irreversible loss of unique work established.
Confidence: confirmed by source, no execution.

Possible cover: Same mechanism as settings-1/l8 and credentials-1/l5 but distinct controls and change. R-665XY
(components/CONTRACT.md:688-693) only ends the press on an unavailable frame, which need never occur. R-NX2GG concerns a
stale control still on screen and does not prevent acceptance of a valid changed name. R-5NHH8 concerns early input,
whereas the press can span multiple presented frames. R-TSDZ2 concerns concurrent agent and CLI edits, not local typing.

Proposed drop: none.
