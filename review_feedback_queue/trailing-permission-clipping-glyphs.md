# Custom permission clipping regression test uses fake glyph widths

Reviewed commit: e9b79ca5e284d8880dfbdfe1931ed02140f3a76e

## TLDR

The test can pass even when real fonts clip the permission warning.

## Details

Review report launcher-1/l4 on d1227130059e112a5fbcf4a09fa27a955bf14ce1

In crates/gui/farhelm-gui/src/launcher/recents_view_tests.rs:1574–1602 the GPUI test passes its default context straight
through new_in_tmp (555–565). Assertions at 1615, 1643, 1665–66 and 1677–78 depend on truncation and visible glyph
bounds (view_tests.rs:7761–75). R-VE9DD in crates/gui/farhelm-gui/INTERNALS.md:252–258 explicitly requires real metrics
here. Use #[test] with view_tests::with_real_text_system (7573) as in wake_tests.rs, retaining the wide and
minimum-width checks.

Suggested bucket: other, test coverage only. Confidence: confirmed by source only.

Possible cover: none

Proposed drop: none
