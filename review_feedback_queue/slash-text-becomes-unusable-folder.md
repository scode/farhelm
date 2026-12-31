# Launcher text with a slash, such as feat/login, replaces the folder with a path that can never launch

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

The launcher says that typing words like "fix login bug" names the session. A user who names sessions after branches
types "feat/login" and presses Enter. The folder they had chosen is replaced by "feat/login" and the session has no
name. The launcher now warns that the folder must start with / or ~/ and blocks Launch, but the first suggestion still
replaces the user's folder. Typing "acme/widgets" without the "gh:" label ends the same way.

## Details

`path_shaped` (crates/gui/farhelm-gui/src/launcher/search.rs:515-517) accepts any text that starts with `/`, `~` or `.`
or contains a slash, spaces included. Such text offers "Use this path" and "Browse this path"
(crates/gui/farhelm-gui/src/launcher/search.rs:808-811), the first preselected. Because there are rows, the name
fallback (crates/gui/farhelm-gui/src/launcher/search.rs:868) never runs, so the name is not offered at all.

Taking the row calls `edit_folder` in `launcher/draft.rs`. By the time the local path check explains the problem, the
choice has already replaced the previous folder.

To verify, call `search` with `feat/login`. `a_path_offers_use_this_path` in search_tests.rs pins relative forms such as
`./a b`, so it changes with the fix.

A fix would treat only text starting with `/` or `~` as a path. Other text with a slash would offer the name row, and
the repository row when it has the form owner/repo.

Confidence: confirmed from source. Bucket: `high`; an ordinary session name silently discards the folder choice, and the
product's own first suggestion always fails. `name:feat/login` works, but the launcher does not mention `name:`. R-JH3ZF
says relative paths are not accepted, R-CZ78B gives only unmatched text a name row; neither accepts this. This finding
came from the whole-product user-experience review and was read from source, not run.
