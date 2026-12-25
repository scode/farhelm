# One press on a row's Delete in Trash destroys unpushed work without a question

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

A user deleted a session and was told that its folder moves to the trash and no files are deleted. Later they open Trash
to look for unpushed work. The rows look alike: a repository name with a time in it, and a small Delete button. They
press Delete on the wrong row, or press it expecting the question that Delete all in the same dialog asks. The folder is
deleted at once, with any uncommitted or unpushed work. There is no question, no undo and no restore. Only the button's
hover help says that it will not ask.

## Details

`entry` (`crates/gui/farhelm-gui/src/trash/dialog.rs:1008-1144`) connects the button to `Handles::delete` (`:485-510`),
which sends the request through `TrashButton::delete` (`trash.rs:535-552`). The words "Permanently delete this folder
immediately without confirming. Uncommitted or unpushed work in it will be lost." are only its help
(`dialog.rs:1036-1044`). The introduction (`:607-611`) says that files may be removed immediately once deletion starts,
not that this button starts it without asking. A short pause protects against rows that move under the pointer, not
against a wrong row or a wrong expectation.

The behavior is intended and pinned by
`an_entrys_delete_runs_at_once_and_keeps_its_row_until_a_listing_confirms_it_gone` in `trash/dialog/tests.rs`.

A fix asks in place as the host's Delete all does, or holds the request for a few seconds with Undo. Either changes the
rules below. Showing on the row which session the checkout belonged to, recorded as
`trash-rows-hide-session-and-path.md`, would make a wrong choice less likely.

Confidence: confirmed from source.

Suggested bucket: `highest`, with an uncertainty: work the user owns is lost by one ordinary press, but it is their own
press on a button named Delete. If that counts as consent, `high`.

Possible cover: `R-HVZFM` (`CONTRACT/checkouts-trash.md`) and `R-TJJMT` specify that the button removes the checkout
"immediately without confirmation or a lost-work warning". Neither detail section gives a reason or says that the loss
is accepted.

This came from the whole-product user-experience review, by reading source. Nothing was run. The defect is still there
on main at f3cacd97a.
