# Terminal tests accept a focusable busy New terminal as fully disabled

Reviewed commit: 2c4f969d8fc7ef03dab6c61699235cd612f5fb1c

## TLDR

The new test can miss a keyboard stop on New terminal while it should be disabled.

## Details

Review misc-3/l2 at 2c4f969d8fc7ef03dab6c61699235cd612f5fb1c

crates/gui/farhelm-gui/src/terminal/set/tests.rs:3641-3648,6784 checks !(focusable && click), true if either flag is
absent. A busy control retains focus, drops its click and reports disabled (components/button.rs:1222-1229,1253),
satisfying both this test and the subsequent no-request check. vendor/gpui/src/elements/div.rs:2431,2443 records these
independently. Require both flags false when disabled and both true otherwise. The predicate predates the commit but the
new assertion and coverage claim rely on it.

Suggested bucket: other, test gap only. Confidence: confirmed by source.

Possible coverage: none
