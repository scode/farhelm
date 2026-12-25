# A failed Unpin, Unmute or Remove from group is reported under the opposite action's name

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

A user chooses Unpin, Unmute or Remove from group and the change is refused or gets no answer. The session's row then
reads "Pin:", "Mute:" or "Move to group:" followed by the reason. They did not pin or mute anything, so the message
seems to be about something else, or says that the app tried the opposite.

## Details

`prefix` (`crates/gui/farhelm-gui/src/session_list/outcome.rs:73-91`) maps each kind of work to one name. `pin_command`
(`crates/gui/farhelm-gui/src/session_list/pins.rs`, about 389) uses `Work::Pin` for both directions, `command` in
`crates/gui/farhelm-gui/src/session_list/mute.rs` uses `Work::Mute` for both, and `groups::membership` uses
`Work::SessionGroup` also for leaving a group. Mark read and Mark unread already carry their direction
(`Work::Seen { read }`) and get names of their own.

The test `a_pending_pin_request_refuses_the_items_and_a_refusal_shows_on_the_row` in `pins_tests.rs` pins "Pin: " for a
refused Unpin and has to change.

A fix carries the direction in the work kind, as `Work::Seen` does.

Confidence: confirmed from source. Suggested bucket: `other`; a wrong label on an uncommon failure.

Possible cover: none found. The filter "Rare, self-correcting glitches and imprecise diagnostics" does not clearly
match, because the trigger is any refusal of these commands and not a timing window or a crash.

This comes from the whole-product user-experience review.
