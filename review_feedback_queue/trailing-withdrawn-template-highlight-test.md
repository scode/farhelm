# The withdrawn-template test checks the default highlight instead of establishing an explicit arrow choice

Reviewed commit: e9b79ca5e284d8880dfbdfe1931ed02140f3a76e

## TLDR

The test can blame a missing warning on how Farhelm handles a removed template when the keyboard never picked it
explicitly.

## Details

Review report launcher-2/l3 on bcef500963f99ad761abbab05e2b7a4071cb97bb

In crates/gui/farhelm-gui/src/launcher/search_view_tests.rs:2068-2084, tl:partial offers one matching template. The
assertion after Down checks only selected_state. view/search.rs:368-384 documents and implements the same highlight for
the default result. Once the row disappears, Enter needs typed_choice at view/search.rs:485-490 to issue the warning. If
Down stopped recording a sole match, the fixture assertion would still pass and the test would fail at the later
warning. This is a missing premise check under the supplied checklist, not a claim that the final assertion silently
passes in that case. Check has_explicit_search_choice() before withdrawing on the typed branch as
search_view_tests.rs:105 does. The empty-pane branch already starts without a selection.

Suggested bucket: other, test diagnostics only.

Confidence: confirmed by source.

Possible cover: none.

Proposed drop: none
