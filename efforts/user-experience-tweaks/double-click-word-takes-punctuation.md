# Double-clicking a word copies the full stop or colon after it, and stops short at a bracket in an address

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

A double click is the quick way to copy one name, and Farhelm copies at once. When an agent writes "I pushed the change
to fix-login." and the user double-clicks the branch name, the full stop comes along, and `git checkout fix-login.`
fails. The same happens with a colon after a file name, and with a table border or angle bracket that touches the word.
The extra character is highlighted but easy to miss.

## Details

`WORD_SEPARATORS` (`crates/gui/farhelm-grid-model/src/selection.rs:11`) contains the space, `( ) [ ] { }`, the
apostrophe, the comma, the double quote and the backtick. `word_range` (134-175) runs to the nearest of those and trims
nothing, so `. : ; ! ? < > | =`, box-drawing characters and typographic quotes stay in the word. `end_selection` then
writes it to the clipboard.

The opposite fault comes from the same list: a double click on
`https://en.wikipedia.org/wiki/Rust_(programming_language)` or on an address with an apostrophe stops at that character.
`parenthesis-cuts-printed-address.md` covers the link, and not this selection.

Fix: drop trailing sentence marks from the word unless the click was on them, treat box-drawing characters, `<`, `>` and
`|` as separators, and select the whole printed address or path when the click is on one. Full stops and colons inside a
word must stay, for names such as `config.yaml` and `src/main.rs:12`.

The comment above the constant says that the list is kept identical to the old client's and to xterm's default. That is
where it came from; no rule requires it. The test `selection_word_and_line_ranges_match_cell_owned_text` has no sentence
punctuation.

Confidence: confirmed from source.

Suggested bucket: `other`. It is easy to correct once noticed. Many terminals include a trailing full stop too, so
triage may see this as taste; the colon and the table border are the stronger cases.

Possible cover: none in the rules.

From the whole-product user-experience review at `a81241ccde7526f6b3020e5624c9e9c6accffef9`. The conclusions come from
reading source and specs; nothing was run. The code named here is unchanged on the main the finding was recorded
against.
