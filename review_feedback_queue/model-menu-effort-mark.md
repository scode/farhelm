# The Model menu loses the next-turn or checking mark on an effort-only switch

Reviewed commit: 4b02c4be41330d8b0a7826b3688bebac1d284fa6

## TLDR

The Model menu loses the next-turn or checking mark on an effort-only switch

## Details

Line references are against 9fd2195358b3c2256cf3d5051a9393393a733b61.

Review model/l9 at `crates/gui/farhelm-gui/src/direct_agent/view/settings_menu.rs:726–747`.

crates/gui/farhelm-gui/src/direct_agent/view/settings_menu.rs:726–747 Codex publishes both halves of the pending pair
even for effort alone (crates/farhelm-supervisor/src/direct_agent/codex/settings.rs:620–639,866–890). On an unchanged
model the row is both active and selected (direct_agent/slash.rs:429–455). The strip menu chooses Current alone,
including for the accessible name, because separate_current only applies to Effort (settings_menu.rs:892). Compare
slash.rs:2774–2779 which keeps both, as required by R-QHC43. Preserve independent current and selection indicators in
both visual and spoken labels. Check the model row during an effort-only switch.

Reviewer priority — other, incomplete status disclosure in one menu Confidence: confirmed (source inspection only).
