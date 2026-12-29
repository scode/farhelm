# Recovery-card test never checks the retained attachment after Enter

Reviewed commit: bb561490364455e250e9e4638272cbcdebe9d0de

## TLDR

The test could pass even if dismissing the warning dropped the file from the unsent prompt.

## Details

Review agent-7/f1 at bb561490364455e250e9e4638272cbcdebe9d0de

Paths relative to crates/gui/farhelm-gui/src/. session_pane/card_tests.rs:1233–1263 seeds notes, checks no request and
then checks that deliberate Replace sends immediately. Both command expectations are identical with an empty draft
because session_list/replace.rs:350–364 and drafts.rs:1099–1105 exempt files alone from asking. The test does detect
returning to an active Replace, but cannot prove attachment preservation. Assert drafts::prompt("a", cx) at
drafts.rs:843 still has the original attachment immediately after Enter, before clicking Replace.

Suggested bucket: other, test coverage only. Confidence: confirmed by source inspection only.

Possible coverage: none
