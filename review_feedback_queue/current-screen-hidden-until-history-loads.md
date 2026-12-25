# Opening a remote session hides its current screen, and drops typing, until the whole history has loaded

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

A user clicks a remote session to see what its agent asks and to answer. The pane shows only "Connecting — catching up
on this terminal's history…". Farhelm already has the current screen, because the host sends it first, but it stays
hidden until the whole scrollback has arrived. On a slow connection with a long history that takes seconds, with no
progress. If the user starts typing, those keys vanish, and the answer appears with its beginning missing. Clicking away
and back costs the same wait again.

## Details

Confidence: confirmed from source for the order, the hiding, the dropped keys and the repeated download. The durations
are arithmetic, and how much history common agents leave in the scrollback was not checked. Suggested bucket: `high`,
because opening a session is the most common action and typing is lost. `other` is defensible: a local host or a short
history shows only a moment of it.

The host sends the whole visible screen, then the history oldest first, then the end marker
(`crates/farhelm-supervisor/src/service/grid_stream.rs:25-28`, R-6F2BJ). The window puts all of it into a view that is
not shown (`crates/gui/farhelm-gui/src/terminal/attached.rs:1140-1145`) and shows that view only at the marker
(`replay_complete`, `crates/gui/farhelm-gui/src/terminal/attached.rs:1189-1206`). Until then a first open draws
`CONNECTING_TEXT` (`crates/gui/farhelm-gui/src/terminal/attached.rs:317`, `:2309-2324`), and a reconnect keeps its card.

Input goes out only while the terminal is live (`send` and `send_user`,
`crates/gui/farhelm-gui/src/terminal/attached.rs:1418-1445`). The module docs say that keys typed before that "are
dropped, not kept for later".

The history holds up to 12,000 lines (`crates/farhelm-supervisor/src/hosts/terminal.rs:338`). The sender's docs put it
at about 2.5 MB of ordinary output for 200 columns and 60 to 86 MB when every cell is colored. By arithmetic, 2.5 MB
takes about 2 seconds at 10 Mbit/s and 10 seconds at 2 Mbit/s.

Leaving a session drops its terminals, except those of a directly integrated agent with submitted work
(`crates/gui/farhelm-gui/src/session_pane.rs:544-571`), so every return downloads everything again.

The live path already avoids this. After a resize it sends history in small steps so that "a large history transfer
never holds back the visible screen" (`crates/farhelm-supervisor/src/service/grid_stream.rs:208-212`).

Fix: show the screen and take input once the first whole screen is in, and fill the history in above it with a note that
it is loading (see `loading-history-joined-without-gap.md` for the join). Keeping the last few terminals attached would
remove the repeat. At the least, hold the keys typed during the first load.

Possible cover: R-6F2BJ fixes what is sent and in what order, not when it is shown. R-2N1JJ (`CONTRACT/global.md`)
accepts that a slow host is slow, which covers the transfer time and not the hidden screen. R-5NHH8 accepts early input
only within a sub-second window.

This came from the whole-product user-experience review, by source reading only.
