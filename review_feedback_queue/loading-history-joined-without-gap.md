# While a terminal's history is still loading, its oldest lines sit directly above the current screen

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

A user works in a remote session over a slow connection, enlarges the text or widens the window, and scrolls up to
reread the last answer. Directly above the current screen they find output from hours ago, and the answer is gone. It
looks as if Farhelm lost it, and text copied across the join was never adjacent. The missing lines come back when the
history has finished loading, but nothing says that it is loading. If the first opening of a session is cut off instead,
the hole stays until they press Reconnect.

## Details

Confidence: confirmed from source; the durations are arithmetic, not measurements. Suggested bucket: `other`. The resize
case cures itself, the cut-off case is cured by Reconnect, and a local session is too fast to show it.

The grid model numbers the screen directly after the newest history line it has received (`screen_base`,
`crates/gui/farhelm-grid-model/src/lib.rs:485-487`), and history arrives oldest first. Any partly received history
therefore touches the screen. Routes:

- After a resize or a text size step, a live cycle sends a history reset and then at most 1,024 lines or about 256 KiB
  per cycle (`crates/farhelm-supervisor/src/service/grid_stream.rs:208-220` and `:773-780`). The model clears its
  history on the reset (`lib.rs:392-397`) and shows each part as it lands. The module docs put a full history at about
  2.5 MB of ordinary output and 60 to 86 MB when every cell is colored.
- A first load that is cut off by a detach which waits for the user keeps what arrived. The comment in `stream_changed`
  (`crates/gui/farhelm-gui/src/terminal/attached.rs:1234-1249`) says so: "with nothing marking the newer lines that
  never came".
- A replay that goes quiet for five seconds is revealed as it is (`ReplayIdle`,
  `crates/farhelm-helm-client/src/terminal.rs:927-938`), also with part of its history missing until the rest arrives.

The notice for lost output does not help here. It reports loss on the host and sits above the oldest line.

Fix: while the history is known to be incomplete, draw a line at the join, such as "Loading earlier output", or "The
rest of this history has not loaded" after a cut. Sending the newest history first would also make the join honest.

Possible cover: R-1Q9ZE, R-N3K87 and R-8P5PE specify the resend and its spreading over cycles and do not mention this.
R-QT6HH covers keeping a stalled viewer's last screen. R-N4AZ5 promises "never a silent gap", which points the other
way.

This came from the whole-product user-experience review, by source reading only.
