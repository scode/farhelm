# Picking the already-open session in the switcher can clear filters but leave its row offscreen

Reviewed commit: e9b79ca5e284d8880dfbdfe1931ed02140f3a76e

## TLDR

Picking the current session to find it again in a long list does not reveal it, even when the pick resets the filters.

## Details

Review report sessions-1/l4 on 046a95f1f7691d5d6b9c0a2be14875d100ee8eb6

Under crates/gui/farhelm-gui/src, session_list/quick_switcher.rs:1107-1110 accepts the pick,
session_list/selection.rs:457-473,550-553 focuses the terminal but local_state.rs:46-49 returns early.
session_list/filters.rs:402-415 still widens the query. session_list.rs:543-549 only schedules a reveal for a different
key, so the reset at 810-811 leaves a low-ranked open row below the viewport. Compare R-4F4BY, R-N0X7F and R-F5QE5.
Schedule reveal explicitly for accepted switcher picks including a repeated key, respecting the hold and other
exceptions. The repeat-click test picks a different key.

Suggested bucket: other, navigation inconvenience. Confidence: likely, source establishes the behavior, intent depends
on whether reselecting via the switcher counts as opening.

Possible cover: R-F5QE5 specifies once per opening, explicitly exempts resets and row activation but does not address a
repeated switcher pick.

Proposed drop: none
