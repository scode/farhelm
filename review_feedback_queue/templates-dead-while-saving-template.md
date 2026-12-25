# Templates look available while Save as template is open, but picking one does nothing

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

A user presses Save as template, sees an existing template in the launcher's side list and clicks it to look at it or
apply it. The row highlights under the pointer as usual and nothing else happens. Enter on a template found with the
`tl:` search does nothing either and leaves the results open. The user cannot tell a blocked row from a broken app.

## Details

`take_start_choice` (`crates/gui/farhelm-gui/src/launcher/view/search/start.rs:120-125`) and `take_search_row`
(`crates/gui/farhelm-gui/src/launcher/view/search.rs:443-445`) return at once for a template while `save_panel` is set.
`search_enter` and `take_drawn_search_row` skip even their "no longer available" words in that state (`search.rs:387`,
`:405`). `row_disabled` (`search.rs:523-536`) decides whether a row is drawn grey and gives it its help, and it does not
look at `save_panel`.

Launch in the same state does explain itself: "Finish or cancel saving the template before launching."
(`crates/gui/farhelm-gui/src/launcher/view.rs:164`). `search_view_tests.rs` pins only that the click leaves the draft
alone.

A fix returns such a reason from `row_disabled` for template rows while the panel is open, so that they are drawn grey
with help, and shows it when Enter reaches one.

Possible cover: R-Y78T9 says that a template shortcut is consumed without changing the draft while a template is being
saved. It concerns the key shortcut and does not say that silence is accepted. The plan `launch-answers-tell-the-truth`
keeps this early return and adds no reason for the rows. `refused-side-column-row-silent-on-enter.md` is a different
case, in which the row is already grey.

Confidence: confirmed from source, not run. Suggested bucket: `other`; the user can recover and nothing is lost. This
came from the whole-product user-experience review at the reviewed commit. The problem is still in the source on main as
of 2026-12-24.
