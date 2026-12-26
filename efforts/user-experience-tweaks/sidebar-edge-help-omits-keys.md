# The sidebar edge's help leaves out the keys that work

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

A keyboard user tabs to the edge of the sidebar. Its help says "Drag to resize the sidebar, or double-click to reset",
which they cannot do. The Left and Right keys do resize it, but nothing says so. The reset that the text offers has no
key, so they have to step back ten pixels at a time to a default width that is not shown anywhere. A screen reader reads
out the same text.

## Details

Suggested bucket: `other`. Confirmed from source.

Paths are under `crates/gui/farhelm-gui/src/` unless they say otherwise, with line numbers from the reviewed commit.

The help is one fixed text (`sidebar.rs:126`), shown on hover and on keyboard focus and used as the accessible
description. The edge handles Left and Right (`components/divider.rs:207-221`). The reset is a double-click on the grip
only (`:265-272`).

Possible cover: R-CG77E specifies the double-click and the arrow steps, and no reset by keyboard. It does not say that
the help leaves the arrows out on purpose.

Verify by reading the text. Fix: add the arrows to the help, for example "Drag, or press Left or Right, to resize", and
give the reset a key such as Enter that the help names.

On 2026-12-24 the maintainer answered the triage question "Should everything work with only the keyboard, and be read
out by a screen reader?" with "Fix them all" for 20 other recorded findings. This one was not among them.

This comes from the whole-product user-experience review at the reviewed commit. It was read from source and not run.
The defect was still on main on 2026-12-24.
