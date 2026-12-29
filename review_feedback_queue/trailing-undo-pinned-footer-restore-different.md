# Undo in the pinned footer can restore a different deleted template from the one shown

Reviewed commit: fc13f98ee712fdac7e98593281bb939eaadc2097

## TLDR

If a second deletion completes before the screen updates, Undo can bring back the second template while the first is
still named.

## Details

Review launch-6/l3 at fc13f98ee712fdac7e98593281bb939eaadc2097

The changed footer in crates/gui/farhelm-gui/src/templates/dialog.rs:1627-1674 renders the name from undo.template but
its enabled callback carries only the dialog. Synthesis confirms a second restorable deletion at :498-511 bypasses the
permanent-delete question, so no modal transition necessarily retires the footer. Serialization prevents concurrent
writes, but does not bind a completed write to the frame. A second deletion replaces the slot at :623-627. If the busy
frame has not intervened before that reply, the prior enabled callback can still run. restore at :840-848 checks only
current writing state then takes the live template. The free-name check and save at :854-884 concern the wrong deletion.
Bind the rendered deletion identity to the callback and reject it on replacement, including same-name re-deletion. Check
with delayed rendering around two successful deletes. This pre-existing callback was moved intact into the new pinned
control.

Suggested bucket: other, wrong template restored, no established overwrite. Confidence: confirmed conditional route by
source. Discovery 2 checked templates/editor.rs:1042-1085. The operations task enters the window, settles and notifies
without waiting for a busy frame. vendor/gpui/src/window.rs:6966-6972,7174-7208 dispatches mouse input to rendered
listeners without drawing first. A second delete reply and Undo click before redraw suffice. No observed timing or
frequency claim.

Possible coverage: R-5NHH8 and R-NX2GG may cover early input but R-DT3YT specifically requires drawn command state.
