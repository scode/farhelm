# Save as template refuses with advice that only works in the Templates editor

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

On the Command tab a user turns on Resume, leaves its command blank for now and presses Save as template. The checklist
shows "Resume command:" ticked with nothing after it. Save answers "Enter a resume command, or remove this field". The
panel has no box to enter it in and nothing to remove. Unticking the row works, but the message doesn't say so. A folder
cleared by hand gives the same kind of message.

## Details

`SavePanel::refusal` (`crates/gui/farhelm-gui/src/templates/save_panel.rs:146-166`) passes the ticked fields to the
Templates editor's `Draft::refusal`, whose words are made for the editor
(`crates/gui/farhelm-gui/src/templates/fields.rs:551-553`, and "Remove it to save." and "Change or remove it." at
`:304`, `:314` and `:328`). `snapshot` gives an empty resume command when Resume is on and its text is blank, and
`Candidate::from_draft` offers and ticks it.

Filling in the resume command in the form above does not help either, because the panel keeps the values from when it
opened (`save-as-template-ignores-later-edits.md`).

To verify, read those places; nothing was run. A fix words the reasons for the panel, for example "Untick Resume
command, or cancel and fill it in.", or leaves blank values out of the checklist.

Possible cover: none found. R-E3M68 says that the panel validates like the editor, which covers the checks and not the
words.

Confidence: confirmed from source, not run. Suggested bucket: `other`; the user can recover and nothing is lost. This
came from the whole-product user-experience review at the reviewed commit. The problem is still in the source on main as
of 2026-12-24.
