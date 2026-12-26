# The Folder field does not complete a typed path, although the contract promises a completer

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

The user has worked in ~/work/api and now wants ~~/work/website. They type "~~/work/w" in Folder. The list that opened
under the field says "No recent folders", and Tab moves to the next field. The field looks as if it completes paths, but
it only knows folders that were used in earlier launches. The user has to type the rest from memory, or use Browse,
which does not accept the half-typed path.

## Details

`folder_choices` (crates/gui/farhelm-gui/src/launcher/view/folder_list.rs:118-150) builds its rows from the launch
history, Home and Local home. A typed path reaches the host only for the check of whether exactly that folder exists
(crates/gui/farhelm-gui/src/launcher/view/folder_check.rs:148-190).

Rule R-YAFBF in `CONTRACT/launcher-flow.md` says: "The create form provides a directory picker and completer against the
target host's filesystem." The picker exists and the completer does not. R-BMT37 allows one bounded directory level per
request and forbids a recursive search, which completion inside one folder respects.

A fix asks the host for the folders in the typed path's parent, keeps those whose names start with the last part, and
offers them under the field. It is the same request that `browse-narrow-advice-does-not-work.md` needs. If completion is
not wanted, the rule should be changed instead.

Confidence: confirmed from source, and a search of the launcher found no completion of typed paths. Suggested bucket:
other, because the full path can be typed; the maintainer may rate it higher because the contract promises it.

This entry came from the whole-product user-experience review.
