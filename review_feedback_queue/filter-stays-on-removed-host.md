# Removing the host the list is filtered to leaves the list empty and names the host by a number

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

A user clicks a machine on the host rail, sees that it is no longer needed and removes it from the same icon's menu. The
rail now shows a pressed "?" that cannot be clicked, the filter chip reads "? Host 7 (removed)", and the list says "No
sessions on ? Host 7 (removed)." The user knows no Host 7. They have to work out that this is the machine they just
removed and that a filter on it still hides all their other sessions.

## Details

The choice is kept when the host leaves the registry. `unregistered`
(`crates/gui/farhelm-gui/src/session_list/host_rail.rs:317-319`) formats the registry id, because the name is gone. The
rail's placeholder (`host_rail.rs:681-700`), the chip (`crates/gui/farhelm-gui/src/session_list/filters.rs:631-642`) and
the empty sentence (`filters.rs:718-726`) all use it. In the expanded rail, where every other row has a label, the
placeholder row holds only the "?".

Verify by filtering to a host and removing it. The test `a_removed_chosen_host_keeps_a_pressed_inert_placeholder`
(`host_rail/tests.rs`) pins the current text.

A fix goes back to All when the user's own removal of the chosen host succeeds. For a host removed elsewhere, remember
its last name and say "devbox (removed)", also in the expanded rail.

Confidence: confirmed from source, not run. Suggested bucket: `other`; one click on All or on the link recovers it.

Possible cover: R-DCX45 (`CONTRACT/hosts-ui.md`) keeps a removed host selected until another host or All is chosen, and
R-57D90 (`CONTRACT/session-list.md`) keeps the placeholder in the chip. Neither gives a reason or asks for a number.
Going back to All changes R-DCX45.

This comes from the whole-product user-experience review. Two reviewers reported it.
