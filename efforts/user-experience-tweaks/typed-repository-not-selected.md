# A repository typed in full does not count until it is also picked from the list

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

The user switches to Managed checkout, types "acme/bar" exactly as the field's placeholder asks, and presses Tab to go
on. The field shows acme/bar, but the launcher behaves as if it were empty. The Folder line says "Select a repository",
and Launch answers "Select a GitHub repository before launching". It looks as if Farhelm rejects the repository. The
user has to return to the field and press Enter, or click a list row with the very text they typed. In Folder, by
contrast, typing is enough.

## Details

Every edit calls `edit_repository_query` (crates/gui/farhelm-gui/src/launcher/draft.rs:1329-1340), which clears the
chosen repository. Only `pick_repository` (crates/gui/farhelm-gui/src/launcher/view/checkout.rs:756) sets it, from Enter
or a click. Leaving the field only closes the list (lines 229-234). `checkout_refusal`
(crates/gui/farhelm-gui/src/launcher/request.rs:489-518) then gives the same refusal (`SELECT_REPOSITORY`, line 217) for
an empty field and for a valid typed repository. The launcher already knows that the text is usable, because
`repository_choices` (crates/gui/farhelm-gui/src/launcher/view/checkout.rs:254-273) puts a valid typed pair first.
Nothing in the field tells a typed repository from a chosen one.

A fix chooses a valid typed pair when the field loses focus. The folder preview then runs as usual, so the exact path is
still shown before Launch becomes available, as R-2FHV4 requires. A smaller fix changes the words to "Press Enter to
choose acme/bar". Tests in crates/gui/farhelm-gui/src/launcher/checkout_tests.rs pin that a typed pair is not a choice
and would change.

R-9T3AG says that unselected repository input cannot launch, and R-R5P4D that choosing a repository is explicit. Neither
says why leaving the field with a complete repository should not count, so the maintainer has to decide whether to amend
them.

Confidence: confirmed from source; not run. Suggested bucket: high, as a moderate problem that people meet in ordinary
use on a main path. It could be other, because one more key press fixes it.

This entry came from the whole-product user-experience review.
