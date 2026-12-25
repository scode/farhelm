# The quick switcher matches the hidden home folder, so ordinary words find every session

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

Rows in the quick switcher show folders as "~~/git/app". The search also looks at the part behind the "~~", such as
/home/alice. A user who types "home" to name a new session for a homepage, or types their own account name, sees every
session listed with no letter highlighted and no reason given. The first of them is selected, not the row for a new
session, so pressing Enter, as the hint suggests for a new name, opens an unrelated session.

## Details

`ranked` (`crates/gui/farhelm-gui/src/session_list/quick_switcher.rs:333-361`) matches the full folder path.
`abbreviated_path_marks` (307-321) deliberately drops highlights that fall inside the shortened home folder, and the
test `abbreviating_home_keeps_the_selected_path_occurrence` (`quick_switcher/tests.rs`) covers that case. Any match,
even one with scattered letters, is selected ahead of the row that offers a new session. On Linux the word "home" is in
nearly every path, on a Mac "users" is.

Verify with `ranked` on the folder /home/alice/git/x and the query `home`.

A fix searches the folder in the form the row shows, with "~" for the home folder, and does not match text the user
cannot see. A query that itself starts with "/" could still be compared with the full path.

Confidence: confirmed from source, not run. Suggested bucket: `other`; visible and undone in a moment.

Possible cover: R-Z5PDW and R-S1SXV (`CONTRACT/desktop-chrome-and-ui.md`) specify the matching and the selection without
accepting matches in hidden text. `switcher-search-misses-home-abbreviation.md` is the opposite failure in the same
function, and its triaged fix, to match the shortened folder as well as the full one, leaves this finding open. The two
are best fixed together.

This comes from the whole-product user-experience review.
