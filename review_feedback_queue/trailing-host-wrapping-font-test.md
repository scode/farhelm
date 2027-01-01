# New and Clone host wrapping tests discard the real font context

Reviewed commit: e9b79ca5e284d8880dfbdfe1931ed02140f3a76e

## TLDR

The tests can miss a clipped host state in the fonts users actually see.

## Details

Review report launcher-1/l5 on f7ebad1dcc7dd26ef82ceb82ce49c9b43569c944

Resolved by checking the vendored dependency (Cargo.toml:293). In
crates/gui/farhelm-gui/src/launcher/wake_tests.rs:1565–1613, used at 1619 and 1625, the context with real fonts from
view_tests.rs:7573–7591 is replaced by new_app. vendor/gpui/src/app/test_context.rs:252–254 calls build, which
constructs the default test platform at 147–151, losing the supplied text system. R-VE9DD in
crates/gui/farhelm-gui/INTERNALS.md:252–258 requires real metrics. Pass cx directly as at wake_tests.rs:1523. Check the
painted phase as well as button height and accessible name since a taller button alone need not expose every glyph.

Suggested bucket: other, test coverage. Confidence: confirmed from source.

Possible cover: none

Proposed drop: none
