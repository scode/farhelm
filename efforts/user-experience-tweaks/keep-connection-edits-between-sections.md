# Host settings loses an unsaved SSH address or alias on a section switch

Reviewed commit: ca52fce61a389d03d6dd0e6e7a7bf5eb61419f71

## TLDR

Type an address or alias, look at Tunnels, then return to Connection. The old value is back without a discard question.

## Details

See `review_feedback_queue/section-switch-drops-typed-destination.md` and
`switching_away_cancels_an_idle_connection_field` in `crates/gui/farhelm-gui/src/hosts/settings/tests.rs`. Keep a typed
draft, mark Connection with the unsaved dot and include it in the discard question on close. Escape on another section
must leave the hidden field alone. Revisit the exception in R-48RSY before changing the behavior. An untouched field can
still close.
