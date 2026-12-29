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
