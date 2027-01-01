# Host typeahead summary omits the requirement to include unavailable hosts

Reviewed commit: e9b79ca5e284d8880dfbdfe1931ed02140f3a76e

## TLDR

A reader following the summary could skip disconnected hosts when searching by name, making them harder to select.

## Details

Review report menus-1/f2 on a13308fc7a0988d0df44904a6786e03eeee5252b

crates/gui/farhelm-gui/src/launcher/INTERNALS.md:291–294 requires unavailable hosts to participate. Lines 74–75 only
describe the prefix, pause and repetition. R-DB88V explicitly leaves eligibility up to each caller. Applying the
ordinary dropdown filter would still find connected names but skip a disconnected host or cycle past it. Compare
launcher/view/host_picker.rs:291–304 and launcher/view_tests.rs:6915–6923 under the same src directory. Add “including
unavailable hosts” to R-VEBV5's summary. R-YYJ0Y requires listing them, while R-D5KC3 does not state search eligibility.

Suggested bucket: other, summary contract gap with working implementation. Confidence: confirmed by source.

Possible cover: R-YYJ0Y, R-D5KC3

Proposed drop: none
