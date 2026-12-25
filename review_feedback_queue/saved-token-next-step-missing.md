# Adding a token does not say that it must still be assigned to a host or recipe

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

You want `git push` to work for the agents on your server. You add a GitHub token in Settings, Credentials, and it says
Saved. Pushing still fails. The missing step is to choose the token in that server's own settings, or in a recipe. The
page says only "No recipes or SSH hosts use this credential." and does not say that this means the token has no effect
yet, or where to change it.

## Details

The section's opening text is `INTRO` (`crates/gui/farhelm-gui/src/settings/credentials.rs:261`, "Recipes and SSH hosts
refer to these by name") and the use line is at `crates/gui/farhelm-gui/src/settings/credentials.rs:150`. The editor
adds that line, the storage warning and the note about Delete
(`crates/gui/farhelm-gui/src/settings/credentials/editor.rs`, `Render`). What a GitHub token does (it becomes
`GH_TOKEN`, and Git uses it over HTTPS) is said only in the forms where it is assigned
(`crates/gui/farhelm-gui/src/hosts/settings/credentials.rs:97`,
`crates/gui/farhelm-gui/src/settings/recipes/editor/credentials.rs:430`). Those forms point here; nothing here points
back.

Fix: extend the use line of an unused credential, for example "Not used yet. Choose it in an SSH host's settings under
Credentials, or in a recipe."

Confidence: confirmed from source. Suggested bucket: `other`: the use line is a hint and the website explains the step.
Possible cover: none found (R-8C32M describes the lists).

This came from the whole-product user-experience review at the reviewed commit. It was read from source; nothing was
run.
