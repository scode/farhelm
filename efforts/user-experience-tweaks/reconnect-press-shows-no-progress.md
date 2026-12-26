# After pressing Reconnect, the old screen looks connected while typing is dropped

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

A terminal has stopped with a red notice and a Reconnect button, for example because the app hung while the agent
printed heavily. The user presses Reconnect. The notice disappears at once and the old screen stays, so it looks
connected. In fact the whole history is still being loaded, which can take seconds on a remote host. Whatever the user
types or pastes in that time is dropped without a word.

## Details

Confidence: confirmed from source and tests; how long it lasts was not measured. Suggested bucket: `other`. It loses a
few seconds of typing after an uncommon state.

`reconnect` (`crates/gui/farhelm-gui/src/terminal/attached.rs:950-971`) asks the stream to attach again, or opens a
fresh stream after repeated unreadable data. The stream then reports `Attaching`. `status_line` returns nothing for
`Attaching` and `Attached` (`crates/gui/farhelm-gui/src/terminal/chrome.rs:161`). `stream_changed` ends any recovery on
that `Attaching` (`crates/gui/farhelm-gui/src/terminal/attached.rs:1293-1300`), so the reconnect card does not show
either. The "Connecting" placeholder is drawn only when no screen was ever shown
(`crates/gui/farhelm-gui/src/terminal/attached.rs:2309-2324`). Input is dropped until the replay completes
(`crates/gui/farhelm-gui/src/terminal/attached.rs:1418-1445`). The only sign is a cursor drawn as an outline.

Ordinary drops do not take this path. They recover by themselves with the card up. This one is reached from the states
that wait for the user: a view that fell behind, a shell tab that was unavailable after being shown, and repeated
unreadable data.

`attached/tests.rs::reconnect_after_the_stream_error_attaches_a_fresh_stream` asserts that no band is drawn after the
press.

Fix: from the press until the terminal is live, show the reconnect card or a "Reconnecting…" line in the band's place.

Possible cover: none. R-X2Z4P says that the recovery phase shows in the terminal, and R-H9Y9G that "typing goes nowhere"
is detected and reported. Both point the other way.

This came from the whole-product user-experience review, by source reading only.
