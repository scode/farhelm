# Links, files and text in an agent's transcript can be used only with a mouse

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

An agent that Farhelm shows directly replies with the address of a pull request and a command to run. A keyboard user
can move to the transcript and scroll it, but no key moves to the address, opens it, selects the command or copies the
reply. The copy shortcut does nothing, because a selection can only be made by dragging.

## Details

Suggested bucket: `other`. Reading works, and terminals have the same limit. Confirmed from source.

Paths are under `crates/gui/farhelm-gui/src/` unless they say otherwise, with line numbers from the reviewed commit.

A link starts from a mouse press and opens on its release (`direct_agent/links.rs:1233` and `:1364`). A selection starts
only from the left mouse button (`direct_agent/view.rs:7336-7362`), and copying does nothing without a selection
(`:6118`). The transcript's own tab stop only scrolls. Tables alone have a control that copies them.

Possible cover: R-7Q1B1 (`direct_agent/INTERNALS.md`) makes folds, long-output controls and the lines that a link label
opens click-only, because a tab stop for each "could put hundreds of stops between the editor and the rest of the
window". It does not mention following a link, saving a file or copying a reply.

Folded work has the same limit and is recorded separately, since that rule speaks about it. A keyboard mode in the
transcript could solve both.

Verify by reading the callers of those functions. Fix: within the transcript's one tab stop, let keys step through the
replies and the links in them, with one key to open or save and one to copy the current reply. That adds no tab stops.

On 2026-12-24 the maintainer answered the triage question "Should everything work with only the keyboard, and be read
out by a screen reader?" with "Fix them all" for 20 other recorded findings. This one was not among them.

This comes from the whole-product user-experience review at the reviewed commit. It was read from source and not run.
The defect was still on main on 2026-12-24.
