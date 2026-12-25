# The launcher's side column goes blank when the user leaves the command box with text in it

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

In a wide window a user types a few letters in the launcher's command box, then clicks a button in the form or presses
Tab. The column that held recent setups, templates or matches is now empty from top to bottom. Clicking the box again
changes nothing. Only another keystroke, Enter, or clearing the text brings a list back, and nothing says so.

## Details

`command_pane` draws the matches while the search is open, the recent setups and templates while the box is empty, and
an empty list otherwise (crates/gui/farhelm-gui/src/launcher/view/search/start.rs:211-222). Losing focus closes the
matches (crates/gui/farhelm-gui/src/launcher/view.rs:882-887), as do Escape, a press outside, and a refused pick whose
message says "Pick another from the list." with no list on screen. The box has no focus handler to reopen the matches,
while the Folder field opens its list on focus (crates/gui/farhelm-gui/src/launcher/view.rs:891-895).

The same column is blank in one other case: on a new installation with no launches and no templates, `draw_start_rows`
(crates/gui/farhelm-gui/src/launcher/view/search/start.rs:264) has no rows and says nothing, so the first New dialog
shows an empty 250-pixel column.

To verify, type `cla`, press Tab and look at the column. `the_inline_search_reflows_and_a_form_click_still_edits`
(search_view_tests.rs:1644) reaches this state and does not look at the column.

A fix would reopen the matches when the box is focused or clicked with text in it, and show the ordinary list, or a
short line saying what appears there, whenever the column would be empty.

Confidence: confirmed from source. Bucket: `other`; nothing is lost and typing recovers it. R-W091R and R-9TKH5 say the
results hide, the text stays and Enter reopens them. Neither mentions or accepts an empty column. This finding came from
the whole-product user-experience review and was read from source, not run.
