# Settings search says "No matches" for text size and keyboard shortcuts

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

Someone who finds the terminal text too small opens Settings and types "font" or "zoom". Settings answers "No matches"
and says to try a setting name or a word from its description. The size buttons exist, in the session's header, and the
list of shortcuts is in the ? menu. Settings gives no hint of either, so the user concludes that Farhelm cannot do it.

## Details

The catalog holds only controls drawn in Settings, plus registered custom agents
(`crates/gui/farhelm-gui/src/settings/search.rs`, `catalog` and `update_custom_entries` at 817-840). The empty state is
at `crates/gui/farhelm-gui/src/settings/search.rs:1015` and `1093`. No text in Settings contains "font", "zoom" or
"keyboard". The controls are at `crates/gui/farhelm-gui/src/terminal/text_size.rs:235` and
`crates/gui/farhelm-gui/src/help_menu.rs:118`.

A fix adds a few results that only point, such as "Terminal text size is in the session header", and leaves the controls
where they are.

Confidence: confirmed from source by searching the strings.

Suggested bucket: `other`. It is a dead end without harm.

Possible cover: `R-NYP2Z` keeps controls with a natural place in the main window out of Settings. That settles where the
controls live, and not what search says about them.

This came from the whole-product user-experience review. It was read in source, not run.
