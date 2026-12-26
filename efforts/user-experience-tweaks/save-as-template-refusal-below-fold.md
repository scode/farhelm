# In the default window, a refused Save as template looks as if nothing happened

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

In a window of the default size, the user presses Save as template and types a name with a space, such as "my project",
or one that is taken. They press Enter and nothing seems to happen. The dialog has scrolled only far enough to show the
name field, and the refusal appears under the whole checklist, out of view. A refusal from the server and the Saving
label are in the same place. Pressing Enter again changes nothing.

## Details

`SavePanel::render` (`crates/gui/farhelm-gui/src/templates/save_panel.rs`) draws the name field, the heading, every
choice, the note about an omitted host, then the error (`save_panel.rs:455-466`) and then the buttons. `save` and
`settled` set the error and redraw (`save_panel.rs:181-187`, `:240-250`). The panel is the last part of the launcher's
scrolling body (`crates/gui/farhelm-gui/src/launcher/view.rs:3094`). No code was found that scrolls the alert into view.

New template names may not contain whitespace (`check_new_template_name`, `crates/farhelm-proto/src/launcher.rs:583`),
so this is an easy mistake.

`opening_the_panel_brings_its_name_field_into_view` (`crates/gui/farhelm-gui/src/templates/save_tests.rs:1243`) pins
that at 1100 by 760, the default size (`crates/gui/farhelm-gui/src/bootstrap.rs:69`), the panel opens below the visible
part and the body scrolls to the field. The refusal tests use a much taller window, which hides the problem.

To verify, repeat the taken-name test at 1100 by 760 and check that the alert lies above the footer. The layout and the
missing scroll are confirmed from source; nothing was run. A fix draws the reason directly under the name field, or
scrolls it into view when it is set.

The bucket is `high` because an easy mistake in the default window gets no visible answer. Triage may prefer `other`,
since scrolling down shows the reason and nothing is lost. The filter about explanations out of view does not match,
because the default window is not unusually small.

Possible cover: R-169ME keeps the panel "inline in the scrolling body". It does not say that a refusal may be out of
view. `held-enter-shows-template-name-error.md` is about a held key.

Confidence: confirmed from source, not run. Suggested bucket: `high`. This came from the whole-product user-experience
review at the reviewed commit. The problem is still in the source on main as of 2026-12-24.
