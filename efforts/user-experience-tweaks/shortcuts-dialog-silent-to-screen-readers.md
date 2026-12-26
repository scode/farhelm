# The Keyboard shortcuts dialog is nearly empty to screen readers

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

A person using a screen reader opens the list of keyboard shortcuts from the Help menu. They hear the title, Close and
the headings Sessions, Launching and Terminal, with nothing under them except rows that name one of their templates. The
actions and their keys are on screen only. This list matters most to people who do not use a mouse.

## Details

Suggested bucket: `other`. The documentation website lists the shortcuts too. Confirmed from source. No screen reader
was run.

Paths are under `crates/gui/farhelm-gui/src/` unless they say otherwise, with line numbers from the reviewed commit.

A row draws the action as a plain string and its keys as key caps (`shortcuts.rs:412-457`, `components/key_chip.rs`).
Neither has an id, a role or a label, and a plain string gets no accessibility node
(`vendor/gpui/src/elements/text.rs:171-193`). Only the headings have a role and a label. The rows for templates are
exposed because the component for host text labels itself. The scrolling body is one tab stop named "Keyboard
shortcuts", which says nothing about its contents.

Possible cover: none found. R-8SP9C says which rows the dialog has. R-R6TZG is about consent, warning and status text.

Verify by reading the accessibility tree of the dialog. Fix: give each row a list item role and a label with the action
and its keys spelled out, such as "Quick switcher, Command K".

On 2026-12-24 the maintainer answered the triage question "Should everything work with only the keyboard, and be read
out by a screen reader?" with "Fix them all" for 20 other recorded findings. This one was not among them.

This comes from the whole-product user-experience review at the reviewed commit. It was read from source and not run.
The defect was still on main on 2026-12-24.
