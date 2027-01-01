# Retrying model suggestions can move the Effort highlight from Low to Medium without user input

Reviewed commit: e9b79ca5e284d8880dfbdfe1931ed02140f3a76e

## TLDR

If the model catalog arrives while someone is choosing effort, the same keyboard highlight can silently switch to
another effort. Enter then edits the template with that different choice.

## Details

Review report templates-1/l3 on 499df4934fc0026e5072775f61c1bfa14cb43b62 (adds the Retry route to an existing indexed
picker defect also possible on first load)

Under crates/gui/farhelm-gui/src, templates/dialog.rs:1144–62 installs the successful retry and redraws while the other
controls remain usable. templates/fields.rs:447–470 prepends Default to all efforts while waiting
(crates/farhelm-proto/src/launcher.rs:95–130), then uses the agent's list. For Muse without a model,
crates/farhelm-helm/src/launches.rs:40–47 drops Off and Ultra. Both sets exceed five options. In
templates/editor/rows.rs:505,524–552 Low's key 3 becomes Medium. components/select.rs:437–443 replaces open choices and
783–812 reuses focus handles and element IDs by that key. With Default initially chosen, a highlight on Low therefore
stays at 3, and 843–864 delivers Medium. Compare R-SAMRN. Verify by tracing the two option vectors across a successful
retry with the menu open. Key by stable serialized effort and refuse a vanished choice.

Suggested bucket: other, narrow timing and an editable choice before Save. Confidence: confirmed by source.

Possible cover: R-SAMRN, R-ZQ9X6, R-QH32R

Proposed drop: none
