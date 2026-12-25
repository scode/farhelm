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

Fix: say "name" instead of "title". The tests use the constant, so none pins the word.

It was left out of that plan because its on-screen wording had already had its one review, and this sentence was not
part of it.

Confidence: confirmed from source, not run.

Possible cover: none found.
