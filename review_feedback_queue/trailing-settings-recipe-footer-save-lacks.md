# Settings recipe footer Save lacks the required presented-draft guard (pre-existing)

Reviewed commit: cee227c9ed22478ae59aa550e13386db591b5ecf

## TLDR

Save in Settings can write recipe values that have not yet appeared on screen.

## Details

Review misc-7/l2 at cee227c9ed22478ae59aa550e13386db591b5ecf introduced the live draft read. Reviewed
f2a010120c22efe71f3290db85f5e2f4c8cbdc7c retains it in the changed handler.

Narrowed after comparing confirmation and held-press rules. In crates/gui/farhelm-gui/src/, settings.rs:2349-2354
installs settings/recipes/editor.rs:859-881 directly. The callback captures only the editor. components/mod.rs:559-570
filters keyboard releases and prevented mouse releases but does not guard presentation. An edit to a valid tunnel port
delivered before clicking the old Save can change what is sent. At settings/recipes/editor.rs:600-601,617-649 the
callback takes the current draft (:451-473) and builds the request. Compare hosts/settings/tunnels.rs:260-279 and
prompt.rs:1490-1494. Capture the displayed draft, require presentation and equality on activation, and check a stale
click before redraw and a drawn but unpresented frame against the pattern in
settings/tests.rs::a_footer_drawn_but_not_yet_shown_takes_no_press. No need to assume a held button retargets an
unrelated object. This finding is limited to the Settings footer. The earlier version overstated the separate leave
question case.

Suggested bucket: other, narrow timing with no established loss of work. Confidence: confirmed from source, no runtime
observation.

Possible coverage: CONTRACT/helm-connection.md R-5NHH8 generally allows early input but R-YT23K preserves named guards.
settings/INTERNALS.md R-2JC9M explicitly says “act only on the page and the draft versions they were drawn offering,
once the window has presented them”. R-2743Q includes recipe editor actions.

## Review through e9b79ca5 (settings-1/l8)

Reviewed commit: e9b79ca5e284d8880dfbdfe1931ed02140f3a76e

On macOS, holding Save while editing a recipe can commit the later package list. This also affects creating a recipe in
Add host.

Reports settings-1/l8 and credentials-1/l5 on 10e444ef500d7d959812222e241d0f9490316fc1. Both reviewers confirmed the
input path from source and suggested highest for the separate credential overwrite. The recipe case stays in other. No
loss of the only stored credential is involved here.

Under crates/gui/farhelm-gui/src, focus.rs:1704–1724,2727–2733 leaves the field focused.
vendor/gpui_platform_macos/src/window.rs:3116–3183 handles key events between mouse down and up.
vendor/gpui/src/elements/div.rs:3142–3168,3292–3319 preserves the press through redraw and invokes the current listener.
settings/recipes/editor.rs:454–476,603–607,623–655,866–888 sends the current fields. See settings.rs:2616–2622 and
hosts/add.rs:1738 for the shared footer. crates/farhelm-helm/src/environment/recipes.rs:1232 updates the existing
recipe.

R-5NHH8 permits early input. Here the press can span several presented frames. Compare R-2JC9M and R-DT3YT. Bind the
press to the editor identity and draft revision and refuse a changed draft on release. No runtime observation. See
[the credential case](trailing-credential-editor-save-reads-live.md) for the shared input evidence.
