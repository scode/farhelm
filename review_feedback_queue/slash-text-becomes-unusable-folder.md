# Launcher text with a slash, such as feat/login, replaces the folder with a path that can never launch

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

The launcher says that typing words like "fix login bug" names the session. A user who names sessions after branches
types "feat/login" and presses Enter. The folder they had chosen is replaced by "feat/login" and the session has no
name. The form shows no warning. Launching fails with "working directory is not absolute: feat/login (a relative path
would resolve against the supervisor process, not the client)". Typing "acme/widgets" without the "gh:" label ends the
same way.

## Details

`path_shaped` (crates/gui/farhelm-gui/src/launcher/search.rs:515-517) accepts any text that starts with `/`, `~` or `.`
or contains a slash, spaces included. Such text offers "Use this path" and "Browse this path"
(crates/gui/farhelm-gui/src/launcher/search.rs:808-811), the first preselected. Because there are rows, the name
fallback (crates/gui/farhelm-gui/src/launcher/search.rs:868) never runs, so the name is not offered at all.

Taking the row calls `edit_folder` (crates/gui/farhelm-gui/src/launcher/draft.rs:1286), which checks nothing and has no
undo. The folder check asks the host, but `FolderProblem::recognize`
(crates/gui/farhelm-gui/src/launcher/view/folder_check.rs:64) knows only the refusals for a missing folder, a path that
is not a folder, and an unusable one. So neither the field nor a refused launch marks the folder. The refusal is written
in crates/farhelm-supervisor/src/service/core.rs:4396. A relative path typed directly into the Folder field is equally
unmarked.

To verify, call `search` with `feat/login`. `a_path_offers_use_this_path` in search_tests.rs pins relative forms such as
`./a b`, so it changes with the fix.

A fix would treat only text starting with `/` or `~` as a path. Other text with a slash would offer the name row, and
the repository row when it has the form owner/repo. The folder check would recognize the relative-path refusal and say
that a folder must start with `/` or `~`.

Confidence: confirmed from source. Bucket: `high`; an ordinary session name silently discards the folder choice, and the
product's own first suggestion always fails. `name:feat/login` works, but the launcher does not mention `name:`. R-JH3ZF
says relative paths are not accepted, R-CZ78B gives only unmatched text a name row; neither accepts this. This finding
came from the whole-product user-experience review and was read from source, not run.
