# The Tensorlake warning about running costs is not exposed to screen readers

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

A person using a screen reader opens the Tensorlake page in Settings to save an API key. The large red warning at the
top is announced as "Tensorlake support is experimental". The rest is not available to them, including "You are
responsible for making sure sandboxes are not running and billing you when you don't want them to".

## Details

Suggested bucket: `other`. The warning is about money, but the user is not blocked. Confirmed from source for the
missing text. No screen reader was run.

Paths are under `crates/gui/farhelm-gui/src/` unless they say otherwise, with line numbers from the reviewed commit.

The note has the label "Tensorlake support is experimental" and draws the whole warning as a plain string
(`settings/tensorlake.rs:217-236`). A plain string has no accessibility node
(`vendor/gpui/src/elements/text.rs:171-193`), so only the label is there.

The storage warning on the Credentials page does it right by putting its whole text in the label
(`settings/credentials.rs:777-787`).

Possible cover: none. R-R6TZG (`CONTRACT/keyboard-focus.md`) requires warning text to be exposed, and its known gap is
for approval text only. `settings-help-text-silent.md` covers the ordinary help paragraphs, on this page too. The
warning is not drawn with that helper, and the file does not mention it.

Verify by reading the accessibility tree of the page. Fix: put the full warning in the note's label or value.

On 2026-12-24 the maintainer answered the triage question "Should everything work with only the keyboard, and be read
out by a screen reader?" with "Fix them all" for 20 other recorded findings. This one was not among them.

This comes from the whole-product user-experience review at the reviewed commit. It was read from source and not run.
The defect was still on main on 2026-12-24.
