# The quick switcher's New row calls the name a title

Reviewed commit: dec019413019b07ae7dc5b7ba799df62b8dffc2f

## TLDR

Hover "New session named …" in the quick switcher and the help says "Open the session launcher with this title (won't
start yet)". The row itself and the session launcher call the same value a name.

## Details

Bucket: `other`. Wrong word only.

This file first recorded that the switcher's empty field said "type a name to start one…", although Enter starts
nothing. `launcher-lists-stay-steady` (PR 4) changed those words together with the hint below them, and the file is
narrowed to the point the whole-product user-experience review at a81241ccde7526f6b3020e5624c9e9c6accffef9 added.

Location: `NEW_ROW_HELP` in `crates/gui/farhelm-gui/src/session_list/quick_switcher.rs`

Use "Open the session launcher with this name (won't start yet)" for the ordinary New row. The tests use the constant,
so none pins the word. The separate case where a waiting failed launch takes precedence over the typed name stays in
[`switcher-new-row-drops-typed-name.md`](../../review_feedback_queue/switcher-new-row-drops-typed-name.md).

The maintainer adopted the wording recommendation in the
[launcher list review](../../product-council/decisions/2026-12-25-launcher-lists-stay-steady-review.md). The wording
belongs in the next pass over launcher help.

It was left out of that plan because its on-screen wording had already had its one review, and this sentence was not
part of it.

Confidence: confirmed from source, not run.

Possible cover: none found.
