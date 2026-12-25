# Close in Settings does nothing visible while a save or test is still out

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

Press Test on the Tensorlake key or replace a token, move to another Settings page, and press Close. Nothing happens.
The button looks the same and no text says that Settings is waiting. If the user clicks or presses a key to see whether
the window is stuck, that cancels the close, again without a word, and Settings stays open. If they wait, it closes by
itself some seconds later.

## Details

`ask_to_close` calls `wait_to_close` and stays open when work is out
(`crates/gui/farhelm-gui/src/settings/editing.rs:1224-1227`, `1302-1316`). The waiting state, `close_waiting`
(`crates/gui/farhelm-gui/src/settings.rs:861`), is read by no drawing code, and the footer's Close is drawn with no busy
state (`crates/gui/farhelm-gui/src/settings.rs:2135-2143`). When the work ends, `close_settled` returns without doing
anything if the user has given any input since (`crates/gui/farhelm-gui/src/settings/editing.rs:1382-1384`).

The longest waits are a Tensorlake key Test and a credential replacement, both bounded at 20 seconds (`R-Z2Z2D`,
`R-VGMBW`), and ntfy's Send test at 5 seconds (`crates/farhelm-helm/src/ntfy.rs:42`). Ordered commands run one at a
time, so a switch's save sent behind one of these holds the close as well. The page that owns the work shows its own
busy state, but only while it is the page on screen.

A fix draws Close as busy while a close waits, says in the footer what it waits for, and says so when input cancels the
close.

Confidence: confirmed from source.

Suggested bucket: `other`. It costs seconds of confusion and loses nothing.

Possible cover: `R-NR1D5` specifies that the close waits and that input cancels it, and gives no reason for doing so
silently. `R-32JTB` accepts making someone wait for the helm's round trip, "not a defect"; the missing explanation is a
different matter, and these waits are on a remote service or host.

This came from the whole-product user-experience review. It was read in source, not run.
