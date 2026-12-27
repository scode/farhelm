# Ordinary hover help can cover an open menu

Reviewed commit: de3e6e37b5f536e8241459c145839a2741a4f17a

## TLDR

With a menu or a select's list open, resting the pointer on a control next to it can draw that control's help on top of
the open choices. The help goes away when the pointer moves off the control.

## Details

Bucket: `other`. A temporary visual obstruction; moving onto the menu takes the help down.

Found while planning the triage outcomes and recorded at the maintainer's request on 2026-12-24. Source and contract
reading only; not reproduced.

Coverage check when recorded: partly mentioned, not covered.

- `sidebar-help-covers-open-menu.md` is about help beside the sidebar. Its details mention that ordinary help "has the
  same omission", but its outcome asks only for sidebar help.
- PR 3 of its plan, `plans/queue/menus-and-help-stay-clear.md`, fixes sidebar help only and says that ordinary help "can
  still cover an open menu". Once that PR removes the feedback file, nothing else records this part.
- No TODO.md or BUGS.md entry covers it.

Location: `crates/gui/farhelm-gui/src/layers.rs:2786` (`vertical_panels`)

`vertical_panels` returns the open popovers only when the help asks for `HelpPlacement::Below`, and an empty list for
`HelpPlacement::Ordinary`, the default. `PlacedBeside::vertical` (`layers/beside.rs:527`) checks the card against that
list, so for ordinary help it accepts the first place, above the control or below it. This holds for the pointer and for
keyboard focus. Help is drawn above every menu, and nothing checks for open menus before showing it. Opening a menu only
puts away help that is already up (`layers.rs:1407`).

Two layouts where they should overlap:

- A control just below an open select's list. Its help goes 6 pixels above it, onto the list.
- A select near the window's bottom, whose list opens upward. Resting on the select again puts its own help above it,
  onto the list. Selects take ordinary help by default (`components/select.rs:514`).

What the rules say: R-3Q60E (`crates/gui/farhelm-gui/src/layers/INTERNALS.md`): "An open popover keeps its space. If the
preferred card would cover it, try above, and hide the card for that frame if the popover still needs the space." It
names no exception for ordinary help.

Verify: open a select whose list opens upward, rest the pointer on the select past the hover delay, and compare the
bounds of `tooltip-card` with the list's. `the_open_sort_menu_keeps_its_space_when_its_toggle_is_hovered`
(`session_list/order/tests.rs:120`) does this for help that asks to be below.

Fix: pass the open popovers for ordinary help too. `vertical` already lets help for a control inside a panel use that
panel's space. It tries only above after the preferred place; ordinary help prefers above, so where above is taken it
would hide rather than go below. Decide whether it should try below first, as list help does. Best done after PR 3 of
the plan, which edits R-3Q60E. The docs of `PlacedBeside::panels` say that only below-first help pays for the lookup.

Confidence: confirmed from source and geometry; not seen on a screen.

Possible cover: none. R-3Q60E requires the opposite.

## Follow-up

Apply the placement check to keyboard-focus help too. Try the other vertical side before hiding. A control inside a
popup may use its own panel's space. Check ordinary help against the sidebar behavior in `layers/beside.rs`.
