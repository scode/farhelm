# Mark unread and Mark read change nothing visible on a running or waiting session

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

A user wants to come back to a running session and picks Mark unread, described as "Mark as having unread output". The
dot stays the same pulsing green, and nothing else changes. The reverse also happens: a running session offers "Clear
the unread indicator" although its row shows none. Someone who clicks the dot meaning to open the session gets no
visible response at all. The choice is stored, and it shows only once the session goes idle, but nothing says so.

## Details

This came from the whole-product user-experience review. It rests on reading the source; nothing was run.

`offered` (`crates/gui/farhelm-gui/src/session_list/seen.rs:101`) returns a toggle for every row with a live status.
`live` (`crates/gui/farhelm-gui/src/session_list/status.rs:315-331`) asks whether the session is unseen only when it is
idle, so running and waiting rows draw the same dot and the same word either way. The dot is a control of its own that
does not pass the press on to the row (seen.rs, `dot`), so a click that changes nothing visible also does not open the
session. The only trace is that the menu item and the dot's hover now offer the opposite action.

To verify, toggle the seen state of a running row in the tests and compare what is drawn.

Fix: show the unread state on running and waiting rows too, for instance as a small badge with words in the hover, or
offer the toggle only on rows where it shows.

Confidence: confirmed from source.

Suggested bucket: `other`. Nothing is lost.

Possible cover: R-X848T offers the toggle on a live row, and R-HNZ2V fixes the dot's four colours with a reason for
waiting being red. Neither accepts a toggle whose effect cannot be seen. A fix that adds an unread look to running or
waiting rows would change R-HNZ2V.
