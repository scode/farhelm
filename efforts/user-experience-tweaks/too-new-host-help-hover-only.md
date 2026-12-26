# What "Too new" means on a connected host appears only on mouse hover

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

A user runs Farhelm on a laptop and a desktop and updates the desktop first, which updates a host that both share. On
the laptop, Hosts then shows that host as "Too new" although it is connected. With the mouse on the words, a card says
that this machine's Farhelm should be updated. Working by keyboard, the user never gets to those words. The host's
details show its version without a comment, and its menu offers no update. They see a warning with no meaning and no
remedy.

## Details

Suggested bucket: `other`. It needs a difference in versions and keyboard use, and nothing is blocked. Confirmed from
source. Screen readers do get the words as a description.

Paths are under `crates/gui/farhelm-gui/src/` unless they say otherwise, with line numbers from the reviewed commit.

The status mark has help but no focus handle, so the help shows on hover only (`components/status_mark.rs:125`). The
explanation and the remedy exist only there (`hosts/identity/phase.rs:207-242`, drawn at `hosts.rs:1407-1420`). The
host's detail lines have no remedy for a connected host (`hosts/identity/phase.rs:280-318`). A host whose version is
refused is better off: its details state both versions and what to do.

The marks for suspended sessions and sessions being deleted in the session list (`session_list/row_marks.rs:527-556`)
and the status in the session's details bar also keep their explanation in a hover. They matter less.

Possible cover: R-15A3P (`CONTRACT/hosts-ui.md`) says that the hover names both versions, and does not say that nothing
else needs to. R-7WYCK says that hover text also appears when keyboard focus reaches a control or icon.
`trailing-too-new-host-hover-drops-protocol-version.md` in this queue is about what the hover says.

Verify by tabbing through such a host's row with its details open. Fix: give a connected host that is too new a line
with the remedy in its details, or show the sentence in the row, which helps mouse users as well.

On 2026-12-24 the maintainer answered the triage question "Should everything work with only the keyboard, and be read
out by a screen reader?" with "Fix them all" for 20 other recorded findings. This one was not among them.

This comes from the whole-product user-experience review at the reviewed commit. It was read from source and not run.
The defect was still on main on 2026-12-24.
