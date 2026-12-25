# Browsing the home folder lists every hidden folder before the user's own folders

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

On a host without recent folders the launcher starts in the home folder, and the user presses Browse to find their
project. The list begins with `.cache`, `.cargo`, `.config`, `.local`, `.ssh` and all the other hidden folders, one row
each with the whole path repeated. A development machine often has dozens of them. Folders with a capital letter follow,
and "projects" or "src" come at the very end. Nothing says that the wanted folders are further down, and there is no
filter.

## Details

`browse_directory_blocking` (crates/farhelm-supervisor/src/service/core.rs:6401) keeps every directory without looking
at its name. `select_directory_browse_children` sorts the full paths by byte value (line 6525), where a dot comes before
letters and capitals come before lowercase. The launcher draws the rows in the order received, with the full path as the
label (crates/gui/farhelm-gui/src/launcher/view/browse.rs:179-262).

Hidden folders also use up the 200 rows that a listing may hold and count toward the 1,024 entries that are read. They
therefore make the case in `browse-narrow-advice-does-not-work.md` more likely.

A fix sorts without regard to case and puts hidden folders last, before the 200 limit is applied. They should stay
reachable, because some users do keep work in them. Labelling a row with the folder's own name instead of its full path
would make the list easier to scan. The test `directory_browse_expands_home_and_bounds_immediate_children` in the same
file expects the present order and has to change.

R-BMT37 and R-YAFBF require a picker with one bounded level and say nothing about order.

Confidence: confirmed from source. How many hidden folders a user has is an estimate. Suggested bucket: other, because
the folder can still be found or typed.

This entry came from the whole-product user-experience review.
