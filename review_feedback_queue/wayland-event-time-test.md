# Wayland’s late-press regression test bypasses the event time handoff it is meant to protect

Reviewed commit: fc57a6cd934b2d1896294a32087076ce9c11aa10

## TLDR

The timing tests can stay green if Linux starts counting clicks by delivery time again, missing a regression that could
close a second tab.

## Details

Line references are against 9fd2195358b3c2256cf3d5051a9393393a733b61.

Review pointer/l8 at `vendor/gpui_platform_linux/src/linux/wayland/client.rs:3297`.

CONTRACT/keyboard-focus.md:369 cites wayland_click_counts_a_late_second_press. In
vendor/gpui_platform_linux/src/linux/wayland/client.rs:3294-3302 both calls are immediate and supply handpicked numbers
to ClickState. Even the old elapsed-time decision would ordinarily count those immediate calls as two. The slow and wrap
cases at 3304-3338 check arithmetic, but all bypass the event handler at 2616-2621,2659-2684. Substituting receipt time
there, or delivering the wrong count to MouseDown, leaves every test input and result unchanged. The downstream test
named at CONTRACT/keyboard-focus.md:377 starts on the GPUI side of that conversion. The production handoff currently
looks correct. Test the conversion of timestamped button events into mouse input, with independent controlled delivery
intervals, checking counts on both edges. Keep the arithmetic tests.

Reviewer priority — other, test coverage only. No shipped extra tab close established. Confidence: confirmed by source,
no execution.
