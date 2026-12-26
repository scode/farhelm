# An approval card covers the terminal or an open dialog and cannot be set aside

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

An agent asks to delete a session. The user wants to read what the agent was doing before they decide. The card lies
over the upper part of the terminal, where that output is, and it lies there in every session they open. It has answers
and no way to fold, move or postpone it. The user can answer without looking, deny to get their view back, or wait nine
minutes until it expires.

The same card interrupts work that has nothing to do with it. If the user is filling in New session or typing in the
quick switcher, a request from any agent is drawn over the dialog and can hide the field they are typing in.

## Details

Bucket: `high`. It happens on ordinary agent requests, blocks unrelated work, and pushes the user to approve without
looking.

`Region` always draws one expanded request, since `model::selected` falls back to the first. It places the card under
the open session's tabs with up to 75% of the pane (`CAP_SHARE`, `crates/gui/farhelm-gui/src/approvals/region.rs:61`),
up to 660 pixels wide. The card's only controls are its answers and Copy ID, and the headers of other requests only swap
which one is open. `overlay` in `crates/gui/farhelm-gui/src/layers.rs:2733-2739` draws the region above ordinary
dialogs.

To verify, look for any collapsed state in `region.rs` and `approvals/card.rs`, or open New session at the default
window size and let an agent ask for something. A fix adds a control that folds the card to the one-line header that
waiting requests already use, with the count still visible. Showing a new request folded while a dialog is open is an
option. A folded card must still be noticed, because it expires (`agent-request-expires-without-trace`).

Confidence: confirmed from source that nothing folds or moves the card and that it is drawn over dialogs. How much is
covered was computed from layout constants and depends on the window and the card.

Coverage: `R-PMH0P`, `R-J2DEK` and `R-8H1WV` specify the place, the size and the expanded card. `R-WSGMQ` says that the
rest of the app stays usable while cards wait. None of them accepts, or gives a reason for, having no way to set the
card aside.

From the whole-product user-experience review at the commit above. Source and contract reading only; nothing was built
or run. Line numbers are at that commit. Main at `f3cacd97a` still has the problem.
