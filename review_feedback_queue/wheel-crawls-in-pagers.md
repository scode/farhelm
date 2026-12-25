# The mouse wheel moves less, man and git log by one line per notch, however fast it turns

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

The user runs `man git` or `git log` in a shell tab and turns the wheel. Each notch moves the text by a single line, and
turning faster barely helps. On a trackpad, about three rows' worth of finger travel moves one line. The same notch
moves Farhelm's own history by about three lines, and many other terminals move pagers by about three as well. Getting
through a long page takes so many turns that scrolling seems broken.

## Details

`crates/gui/farhelm-gui/src/terminal/attached.rs:1500-1530` (`wheel`) computes how many lines the event covers, uses the
number only to decide whether to send anything, and sends one wheel message. `WheelAccumulator::consume`
(`crates/gui/farhelm-input-mapping/src/pointer.rs:158-193`) documents that any amount other than zero means one report,
and multiplies pixel movements under 50 by 0.3. The supervisor turns the message into one Up or Down key when a
full-screen program does not use the mouse (`crates/farhelm-supervisor/src/grid_input.rs:705-710`). GPUI on Linux
delivers a notch as three lines (`vendor/gpui_platform_linux/src/linux/platform.rs:46`), and that count is dropped.

Fix: on the alternate screen without mouse reporting, send as many arrow keys as the event covers lines, with a sensible
cap, and drop the 0.3 factor there. Programs that report the mouse can keep one report per event. The message format
documents one message per event (`crates/farhelm-proto/src/grid.rs:1545-1548`), so either send several messages or
extend it.

Plan this with `smooth-scroll-sends-full-steps.md`, which changes the same accumulator so that fractions of a line add
up, and with `wheel-notch-scrolls-history-threefold.md`, which settles how many lines a Linux notch is worth.

Confidence: confirmed from source for what is sent. The comparison with other terminals is general knowledge.

Suggested bucket: `other`. It is common and tiresome, but the paging keys work.

Possible cover: none. R-CAP7W asks for what works over plain SSH, and the wheel is not in R-PT2FR's list, which it calls
"the whole set of accepted divergences".

From the whole-product user-experience review at `a81241ccde7526f6b3020e5624c9e9c6accffef9`. The conclusions come from
reading source and specs; nothing was run. The code named here is unchanged on the main the finding was recorded
against.
