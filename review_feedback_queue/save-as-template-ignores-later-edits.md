# Save as template ignores changes made to the launcher after it opened, even ones it asks for

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

The user sets up a new sandbox without a recipe and presses Save as template. The panel says to choose a recipe to save
the sandbox in the template. They choose one in the form above, and the panel still says the same. Another user notices
a wrong model while the panel is open and corrects it above. Save stores the old model, and the launcher with the
correction closes. Nothing says that the panel holds the values from when it opened.

## Details

`Candidate` (`crates/gui/farhelm-gui/src/templates/save.rs:36-51`) is documented as "fixed when the panel opens".
`open_save_panel` builds it once (`crates/gui/farhelm-gui/src/launcher/view/save.rs:62`), and `SavePanel::template`
saves from it (`crates/gui/farhelm-gui/src/templates/save_panel.rs:138`). The launcher stays editable: while the panel
is open only Launch and template picks are held. The instruction comes from `without_recipe` (`save.rs:56-59`) and is
part of the same snapshot. The user has to guess that cancelling and reopening the panel is the way on.

The checklist does show the old value, though it is usually scrolled away from the control being edited, and the
Templates editor opens on the saved template afterwards, where the mistake can be corrected. That is why this is
`other`.

To verify, open the panel with no recipe chosen and then choose one. This was read from source and not run. A fix
rebuilds the candidate when the draft changes, keeping the user's ticks, or holds the form's fields while the panel is
open and words the recipe line to match.

Possible cover: R-0ZDVS requires an explanation for the missing environment and doesn't accept advice that has no
effect. The plan `launch-answers-tell-the-truth` makes the panel wait for a template that is still loading, which is a
different case.

Confidence: confirmed from source, not run. Suggested bucket: `other`. This came from the whole-product user-experience
review at the reviewed commit. The problem is still in the source on main as of 2026-12-24.

## Further evidence through 6551db14

A user can keep editing the initial prompt while the template saves. A successful reply closes the launcher and discards
those changes.

Review launch-2/l13 at 4c759e1d5381c5944b4443eca07b0ba690631f9f (existing handoff in #6592's launcher save path)

Under crates/gui/farhelm-gui/src, launcher/view/save.rs:71-99 captures the candidate on panel open.
templates/save_panel.rs:220-278 sends that snapshot and protects the template name. launcher/view.rs:3566-3568 holds
fields for Restart setup only. Lines 3142-3157,4078-4082 leave an ordinary initial prompt beside the panel, and
:1379-1382 accepts edits. Trace typing into this field after submission. launcher/view/save.rs:146-153 closes regardless
of later input. R-QYKWR requires closing on success but does not require allowing those edits. Hold the draft during
this short write, including before redraw, without losing text on refusal.

Suggested bucket: high, loss of potentially lengthy unsent form edits during delayed replies. No submitted work lost.
Confidence: confirmed from source.

Possible coverage: R-PQZPJ fixes the candidate and R-QYKWR governs success. Neither accepts dropping later edits with
rationale.
