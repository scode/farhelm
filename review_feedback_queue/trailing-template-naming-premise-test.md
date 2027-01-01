# The pre-listing naming tests pass if quick launch uses the session key as the title

Reviewed commit: e9b79ca5e284d8880dfbdfe1931ed02140f3a76e

## TLDR

The tests could miss a regression that replaces a new session’s title with its internal identifier before the session
appears in the list.

## Details

Review report templates-1/f1 on 20f6bdcd736fa7a292037432c631dc8896beef9d (extracts the existing fixture and adds a
second consumer)

Under crates/gui/farhelm-gui/src, session_list/tests.rs:117–121 defaults the fixture title to the key.
templates/naming_tests.rs:301–304 replies with that default while the row is absent. The field check at 316 (corrected
against the numbered source) and rename body at 380–388 both succeed if templates.rs:310 passes the key for both
arguments to open_naming. Give the reply a distinct title via session_list/tests.rs:178, expect that title before the
push and that title plus 2 in the body, retaining n in the path.

Suggested bucket: other, coverage gap only. Confidence: confirmed by source.

Possible cover: R-GSGD4, R-PRE6K

Proposed drop: none
