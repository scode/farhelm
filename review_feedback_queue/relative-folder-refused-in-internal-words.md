# A folder without a leading / or ~ gets no warning, then a refusal about "the supervisor process"

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

A user types "projects/app" in Folder, meaning the folder in their home. A missing folder would be flagged under the
field within a moment, but here nothing appears, so they take the path to be good. Launch answers "working directory is
not absolute: projects/app (a relative path would resolve against the supervisor process, not the client)". The user
knows neither a supervisor process nor a client, the field is not marked, and nothing says to write ~/projects/app. An
empty Folder field gets the same sentence with nothing where the path should be. "~name/app" gets no warning either,
though its refusal does say what to write.

## Details

The host refuses a relative path in `ensure_cwd_usable` (crates/farhelm-supervisor/src/service/core.rs:4391-4400) for a
launch and in `ensure_browse_cwd_usable` (line 6571) for Browse and for the check while typing. `expand_tilde_path`
(line 4297) refuses "~name". The launcher's `FolderProblem::recognize`
(crates/gui/farhelm-gui/src/launcher/view/folder_check.rs:62-79) knows only "does not exist", "is not a directory" and
"is not usable". It therefore treats these definite answers as inconclusive, stays silent while the user types and
leaves the field unmarked after the refused launch. `draft_refusal` (crates/gui/farhelm-gui/src/launcher/request.rs:328)
has no check for an empty or relative folder. Only the field's hover help states the rule
(crates/gui/farhelm-gui/src/launcher/view.rs:2765).

A fix checks this in the launcher, which needs no host. It shows "Start the folder with / or ~/, for example
~/projects/app" under the field, and "Choose a folder" when the field is empty. The host's sentence should say the same
in plain words, because Browse and the command line show it too.

R-JH3ZF in `CONTRACT/launcher-flow.md` refuses relative paths and explains why, which this does not question. R-X1DWV
says that only a missing folder or a non-directory produces a warning, and R-6F1W6 lists the refusals that mark the
field. Neither says why a relative path is left out, and both would need a small amendment. Two end-to-end tests in
`crates/farhelm/tests/e2e/session_lifecycle.rs` check the present text.

Confidence: confirmed from source; not run. Suggested bucket: other, because the launch is refused safely and the text
stays in the field.

This entry came from the whole-product user-experience review.
