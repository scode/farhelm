# An Effort choice shown for one Codex model can apply to a different model

Reviewed commit: 4b02c4be41330d8b0a7826b3688bebac1d284fa6

## TLDR

An Effort choice shown for one Codex model can apply to a different model

## Details

Line references are against 9fd2195358b3c2256cf3d5051a9393393a733b61.

Review model/l4 at `crates/gui/farhelm-gui/src/direct_agent/view/settings_menu.rs:866–883`.

crates/gui/farhelm-gui/src/direct_agent/view/settings_menu.rs:866–883 While idle, pick model B then open Effort before
the host reply. The heading still names A. Enter can submit before the reply returns. Lines 229–238 and 624–674 allow
another pick and send just the option/value (direct_agent/slash.rs:986–988). The host selects B immediately and resolves
effort against B, accepting a shared ID (crates/farhelm-supervisor/src/direct_agent/codex/settings.rs:599–647). Even a
reply reaching the GUI mid-gesture does not invalidate equal lists (settings_menu.rs:284–294,568–573 and
slash.rs:1497–1523). Compare R-DT3YT and R-QHC43 with the Effort heading and the host’s effort_model. Bind the displayed
destination to the action and reject mismatches, or hold back dependent choices until the model is settled and
invalidate on destination change. Revision: Ordering is explicit at
crates/farhelm-supervisor/src/direct_agent/CONTRACT.md:2814–2816 and
crates/farhelm-helm-client/src/terminal.rs:367–370,1093–1112. The permission POST blocks commands only during its own
wait (crates/gui/farhelm-gui/src/direct_agent/view.rs:7370–7372). It does not serialize model and effort picks. The host
validates effort against its next model per R-A6JEC at supervisor direct_agent/CONTRACT.md:1845–1850.

Reviewer priority — other, narrow timing window and a reversible setting Confidence: confirmed for ordered model and
effort inputs with shared effort IDs (source inspection only). Revision: Codex routing confirmed at
crates/farhelm-supervisor/src/direct_agent/codex.rs:1284–1294 and codex/settings.rs:469–474. The displayed model and
eventual model can differ even if the old menu has been visible for more than a second while a reply is pending.

Possible overlap — CONTRACT/helm-connection.md R-XRNS6 and R-NX2GG permit some background updates and trivially undone
results. This involves a preceding user command and a potentially already queued next turn, which may start before
correction. R-5NHH8 does not cover a prolonged wait.
