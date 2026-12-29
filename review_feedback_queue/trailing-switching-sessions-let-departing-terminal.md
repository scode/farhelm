# Switching sessions can let a departing terminal finish a copy before the next redraw

Reviewed commit: b2c4993933d92909af9b4c2f8bf3204fd8d9b16d

## TLDR

Switch away from a normal terminal just as its file copy completes and the clipboard can still change after the switch,
without a cancellation notice.

## Details

Review hosts-9/l5 at b2c4993933d92909af9b4c2f8bf3204fd8d9b16d (ties cancellation to owner release and adds R-NY7J3).

Source only. Under crates/gui/farhelm-gui/src, session_pane.rs:730-737,915-929 hides and discards a normal terminal set
but explicitly notes last-frame retention. session_pane/header.rs:556 calls terminal/set.rs:2371-2376,2474-2489 where
the button captures a strong clone of the set holding the terminal. vendor/gpui/src/window.rs:7185-7208 retains mouse
listeners after dispatch until the next draw swaps and clears the frame (:4351-4354,1176).
terminal/attached.rs:2312-2314 and terminal/files/download.rs:289-313 handle old status on departure, leaving the read
for the release hook (attached.rs:661). If the queued read completes after selection changes but before redraw,
terminal/files/copy.rs:273-280,303-345 writes without checking ownership beyond clipboard order and takes the copy
before release can report it. R-NY7J3 explicitly includes opening another session. Compare
terminal/set/tests.rs:2196-2211 which settles the window before checking cancellation. Check completion between
departure and redraw. Cancel immediately when the pane decides to discard the set, preserving explicitly parked owners.

Suggested bucket: other, short timing window for an unexpected clipboard write. Confidence: confirmed by source
conditional on completion before redraw. No execution.

Possible coverage: R-CZFGC permits retained chats, this needs only an ordinary terminal. Unlike l3 no close command,
stale roster or cache failure is necessary.
