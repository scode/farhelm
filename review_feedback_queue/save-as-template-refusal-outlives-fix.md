# Save as template keeps showing a refusal after the user has fixed its cause

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

A user saves the launcher's settings as a template named review and is told that the name exists. They change it to
review-2. The message about review stays, so the new name looks refused as well until they press Save again. The same
happens after unticking the field that a refusal complained about.

## Details

`SavePanel::new` (`crates/gui/farhelm-gui/src/templates/save_panel.rs:104-108`) listens to the name field only for
Enter. `toggle` (`save_panel.rs:256`) does not touch the error either. The error is cleared only when a save starts
(`save_panel.rs:220`).

To verify, read those three places. A fix clears the error when the name or a tick changes. The message does quote the
old name, which limits the confusion.

Possible cover: none found. `held-enter-shows-template-name-error.md` is about a held key that repeats the save in the
same panel.

Confidence: confirmed from source, not run. Suggested bucket: `other`; the user can recover and nothing is lost. This
came from the whole-product user-experience review at the reviewed commit. The problem is still in the source on main as
of 2026-12-24.
