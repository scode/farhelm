# Leftover sandboxes and containers have no name for screen readers

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

Settings lists the sandboxes and containers that this helm no longer tracks, each with a Delete button. A person using a
screen reader who goes through the list hears "running, Created …", "Delete", "suspended, Created …", "Delete", and no
names. For containers they hear only "Delete" each time. They have to press a Delete to learn from the question which
one it is about, cancel, and try the next.

## Details

Suggested bucket: `other`. The question that follows names the sandbox or container and starts on Cancel, so deleting
the wrong one is unlikely. Confirmed from source. No screen reader was run.

Paths are under `crates/gui/farhelm-gui/src/` unless they say otherwise, with line numbers from the reviewed commit.

Both rows draw the name with a helper that has no role or label (`host_text.rs:262`), used at
`settings/tensorlake_sandboxes.rs:446-530` and `settings/containers.rs:433-464`. The rows themselves have no role or
name. The Delete button gets no separate accessible name, so its name is the visible word
(`components/button.rs:506-509`), the same in every row.

The recipe rows on the neighbouring page do this right: their button is named after the recipe and the host.

Possible cover: none found. R-R6TZG is about consent, warning and status text.

Verify by reading the accessibility tree with two leftovers in a list. Fix: name each button after its item, for example
"Delete sandbox" and the name, and "Retry cleanup of" and the name, and make each row a list item labelled with the name
and the state.

On 2026-12-24 the maintainer answered the triage question "Should everything work with only the keyboard, and be read
out by a screen reader?" with "Fix them all" for 20 other recorded findings. This one was not among them.

This comes from the whole-product user-experience review at the reviewed commit. It was read from source and not run.
The defect was still on main on 2026-12-24.
