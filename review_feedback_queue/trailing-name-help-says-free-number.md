# Name help says a free number was picked even when checkout numbering is exhausted

Reviewed commit: 6add9ae0fa3031f713300ec3e064f2615a818e5d

## TLDR

The launcher says the numbered folder is available while showing that the same folder is taken.

## Details

Review launch-2/l9 at 6add9ae0fa3031f713300ec3e064f2615a818e5d (expanded attribution after checking history. The tooltip
predates a777b2c19c28519e8946516a8b61c99cfb1be247, which enables this path for a template base matching typed text.)

crates/farhelm-proto/src/github_checkout.rs:83-98 leaves the suffix at 50 when advancement fails. Under
crates/gui/farhelm-gui/src, templates/checkout_name.rs:37-41 and launcher/view.rs:3726-3734 supply the note solely on a
nonzero suffix. Its tooltip says Farhelm picked the next available number. Follow launcher/checkout_tests.rs:2039-2055
at the failed final preview, before the next edit. The required conflict (R-M7QSN) renders alongside this incorrect
help. Describe trying numbered names without claiming success until a preview confirms it.

Suggested bucket: other, contradictory diagnostic with launch still blocked. Confidence: confirmed by source.

Possible coverage: none
