# Escape during a Shift drag cancels the sweep but leaves the keyboard on the approval card

Reviewed commit: e534f39ac5d74f08ca438145ba6a9daa364e93b5

## TLDR

While dragging across sessions with Shift held, use the approval shortcut, release the modifiers while keeping the mouse
down, then press Escape. The old marks return but the keyboard stays on the card until another Escape.

## Details

Review agent-3/l9 at e534f39ac5d74f08ca438145ba6a9daa364e93b5 (new shortcut and Escape return interacting with existing
sweep capture)

Under crates/gui/farhelm-gui/src, session_list/row.rs:526-534 and session_list/pin_drag.rs:1153-1178 start the sweep.
main_view.rs:492-497 allows the shortcut during it. The card is not a focus-taking layer (layers/CONTRACT.md R-0FVHQ).
main_view.rs:458 and root.rs:51-57 put the overlay inside the root with the sweep capture listener.
session_list/pin_drag.rs:1033-1059,1458-1471 cancels the sweep, guards held keys only and stops propagation before
layers.rs:3904-3910 can call focus.rs:2852-2856. See vendor/gpui/src/window.rs:7799-7835 for dispatch order. R-AE8SZ
requires restoring marks and R-P1QYF requires returning from the card. Preserve both by letting plain Escape on a
focused card continue to its handler after cancelling the sweep. Check the restored selection, return focus and
second-tap guard together in a main-window test.

Suggested bucket: other, an extra Escape in an uncommon gesture combination. Confidence: confirmed by source only.

Possible coverage: R-P1QYF prioritizes active dictation. R-AE8SZ specifies cancellation but does not require leaving
focus on the card.
