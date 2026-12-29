# A checkbox release can change the Save as template checklist after Enter submitted it

Reviewed commit: 893154384e0827ed49b20e3ce023ceb929e12e35

## TLDR

During a save the disabled Approvals checkbox can show a choice different from the template being saved.

## Details

Review launch-2/l11 at 893154384e0827ed49b20e3ce023ceb929e12e35 (existing checklist handler on the Approvals row changed
by #6927)

Under crates/gui/farhelm-gui/src, trace a macOS press on Approvals while Template name has focus.
launcher/view.rs:254-256, focus.rs:2439-2445 and components/checkbox.rs:371-388 leave the field focused. Enter in
templates/save_panel.rs:112-121 submits the checked fields at :220-279, marking saving. Release before redraw uses the
enabled callback from :343-346 via vendor/gpui/src/window.rs:7174-7176 and elements/div.rs:3274-3309. toggle at :308-315
mutates the checklist while the write is out. R-0ZDVS concerns the submitted fields, which remain fixed. The visible
discrepancy violates the short operation hold. Guard toggle and the analogous name-kind handler at :380-387 against
saving.

Suggested bucket: other, brief misleading feedback in a narrow input ordering. Confidence: confirmed by source.
components/mod.rs:559-570 ignores keyboard clicks and prevented releases only. vendor/gpui/src/window.rs:7174-7208
dispatches mouse release through the previous frame, and focus.rs:585-589 records release without suppressing the click.
This settles the shared filter premise.

Possible coverage: none
