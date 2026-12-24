# A click on a permission choice is lost if the red permission warning runs out during it

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

After an agent switch raises the red permission warning, the warning goes away by itself after about eight seconds. The
form below it jumps up at that moment. If the user is just then pressing a permission choice, the click does nothing and
has to be repeated.

## Details

Bucket: `other`. A rare lost click that the user can repeat at once.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer record `gui-components-5/l1`. Source and contract analysis only, unless the text says
otherwise.

Coverage check when recorded: The filters "Rare, self-correcting glitches" and "Races a person would have to win inside
a sub-second window" nearly fit the lost click alone. They were not used because a press just after the shift can land
on a different control, and because the same code has a separate focus defect to fix.

Location: `crates/gui/farhelm-gui/src/launcher/view/escalation.rs:291`

Details, cause 1 (identity): with_escalation_outline (launcher/view/escalation.rs:291-314) returns the permission
control in a plain div with no banner, and wrapped by outline_fade while one shows, under an id holding the banner's
generation. outline_fade ends in GPUI's with_animation (components/transition.rs:161-169), and AnimationElement has an
id of its own (vendor/gpui/src/elements/animation.rs, id()), which is on the element id stack while its descendants are
laid out and drawn. So the same permission options get a different global element id with and without a banner. GPUI
keeps a pending press in per-element state under that id (vendor/gpui/src/elements/div.rs, pending_mouse_down), and the
options take clicks through on_click (components/radio_group.rs, activate_on_click). When the deadline removes the
banner (start_escalation_count) between press and release, the release finds fresh state and no click fires.

Cause 2 (layout): DialogFrame puts the band in the card's own column, between the header and the body, as a
non-shrinking child (components/dialog.rs:697-716); it is not an overlay. The band has 12 px padding, a button row and a
3 px edge, so when it goes the body starts that much higher. In the wide launcher the card has a fixed height
(launcher/view.rs, fixed_height with 704 or 1000), so everything in the form moves up by the band's whole height. In the
narrow one the card also shrinks, unless it is at its height cap. The comment in with_escalation_outline says 'the
control does not move when it comes or goes'; that is true of the outline's own border only. So the release usually also
lands on something else than the pressed option.

The banner's hold covers only hovering the banner or focus on its Undo or Dismiss, so pressing the form does not stop
the count. A press that starts just after the shift acts on whatever has moved under the pointer; that is ordinary
layout shift and I found no launch or loss that follows from it.

Verify: by source; no test presses across the banner's end. Fix: keep the options' element path constant (always draw
the wrapper under the same id and change only its border, or draw the outline as a sibling), and keep the form still
when the banner ends, or hold the count while a press is down in the launcher.

Reviewer's bucket suggestion: other: a rare lost click, repeatable at once. Confidence: confirmed from source, not run.
Possible cover: none known.
