# The Restart and Replace footer clipping assertion uses fake glyph widths in all four cases

Reviewed commit: e9b79ca5e284d8880dfbdfe1931ed02140f3a76e

## TLDR

The new check can miss clipping of the sleeping-host warning in Farhelm's actual font.

## Details

Review report restart-1/l8 on e99b51821fe613d07a70307cc057bc5599290db1

crates/gui/farhelm-gui/src/launcher/wake_tests.rs:1700,1709-1711,1730-1733 builds a separate app per case before
checking painted bounds. view_tests.rs:7573-7592 supplies real metrics to the outer context alone. Cargo.toml:293
selects vendor/gpui/src/app/test_context.rs:252-254,147-151 where new_app rebuilds the default test platform with only
the dispatcher and function name. vendor/gpui/src/platform/test/platform.rs:145-151 selects NoopTextSystem. This
violates crates/gui/farhelm-gui/INTERNALS.md:252-258 (R-VE9DD). Trace the context reaching view_tests.rs:7761-7775. Call
with_real_text_system inside the loops and pass its context directly to source_launcher. This matters independently of
scrolling.

Discovery pass 2 revision: the caller comparison establishes separate fixes. The assertion helper measures the supplied
context. Changing it or fixing either adjacent caller alone would leave this test unchanged.

Suggested bucket: other, layout test coverage only.

Confidence: confirmed from source.

Possible cover: launcher-1/l4 (d1227130059e112a5fbcf4a09fa27a955bf14ce1, recents_view_tests.rs:1574,1602,1615) shares
paints_words_whole but starts with the default GPUI context. launcher-1/l5 (f7ebad1dcc7dd26ef82ceb82ce49c9b43569c944,
wake_tests.rs:1568-1575,1619,1625) separately calls new_app in check_closed_host_picker, uses selectable_host and checks
button geometry. This footer test calls neither of those helpers. Can fix alongside restart-1/l5.

Proposed drop: none
