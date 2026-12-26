# The Changed marker moves controls under a click in Restart with…

Reviewed commit: ca52fce61a389d03d6dd0e6e7a7bf5eb61419f71

## TLDR

Type a different model and click Effort, Permissions or Restart. The row under the pointer can move between press and
release, so the click misses.

## Details

In `crates/gui/farhelm-gui/src/launcher/view/model_field.rs`, `shown_at_press` holds the model error steady but
`changed_marker` uses the live value. Apply the typed model on press as usual and hold the marker’s layout through
release too. Try changing back to the original model so the marker disappears as well as making it appear.
