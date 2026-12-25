# Saving a filled-in form as a template closes the launcher and discards the launch being set up

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

A user fills in New for real work, thinks they will want the same setup again, and presses Save as template. When the
save succeeds, the launcher closes and the Templates dialog opens. Everything that was not ticked, such as the folder,
the session name or a message meant for this session only, is gone. To start the session they have to close Templates,
open New, apply the template and fill in the rest again.

## Details

`template_saved` (`crates/gui/farhelm-gui/src/launcher/view/save.rs:117-135`) closes the launcher's layer and opens the
Templates editor on the new template, unless the user moved on, in which case the launcher just disappears. Its comment
says that the draft is discarded. Cancel and a refused save keep the draft.

Nothing on screen warns about this. Save's hover help says "Save the checked fields and open the new template"
(`crates/gui/farhelm-gui/src/templates/save_panel.rs:474`), and Enter in the name field never shows it. A press of
Launch while the panel is open says "Finish or cancel saving the template before launching."
(`crates/gui/farhelm-gui/src/launcher/view.rs:164`), which suggests that launching comes after saving.

To verify, save any template from New. A fix keeps the launcher and its draft, closes only the panel and says that the
template was saved, with a link to edit it. At least the panel should say beforehand that the launcher will close.
Either way the rules named below need an edit or a stated reason.

Possible cover: R-THAAP ("Successful saving closes the launcher and opens the new template in the Templates editor") and
R-QYKWR specify this. Neither gives a reason or says that losing the form is accepted.

Confidence: confirmed from source, not run. Suggested bucket: `other`; the user can recover and nothing is lost. This
came from the whole-product user-experience review at the reviewed commit. The problem is still in the source on main as
of 2026-12-24.
