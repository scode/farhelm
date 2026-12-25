# Enter does nothing in the template editor's fields

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

A user renames a template and presses Enter, as they do when renaming a session or saving a template from the launcher.
Nothing happens and nothing says so, except that "Unsaved changes" is still there. To save from the keyboard they have
to tab past every field, the button that removes it, each suggested model and the buttons at the bottom.

## Details

Suggested bucket: `other`. It costs time, and nothing is lost. Confirmed from source.

Paths are under `crates/gui/farhelm-gui/src/` unless they say otherwise, with line numbers from the reviewed commit.

A one-line input reports Enter as an event of its own, documented as "the editor's main action"
(`components/text_input.rs:12` and `:217-220`). The template editor listens only for changed text
(`templates/editor.rs:1577-1605`). The dialog names no main action either, so Enter does nothing anywhere in it except
on a button. Save's help names no shortcut. With a Model field, every suggested model is a button on the way to Save.

Possible cover: none accepts it. R-THAAP says that Enter in the name field saves in the launcher's Save as template
panel. R-1RSBF says that saving is explicit, which Enter would be. R-JM7S7 is about Enter on the dialog itself.

Verify with a test that changes the name, presses Enter and looks for a save. Fix: treat Enter in the one-line fields as
Save, ignoring repeats of a held key and leaving line breaks to the prompt box. If that is too wide, do it at least for
Name.

On 2026-12-24 the maintainer answered the triage question "Should everything work with only the keyboard, and be read
out by a screen reader?" with "Fix them all" for 20 other recorded findings. This one was not among them.

This comes from the whole-product user-experience review at the reviewed commit. It was read from source and not run.
The defect was still on main on 2026-12-24.
