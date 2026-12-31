# A folder pasted with a space after it is reported as missing

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

A user copies a project path from a chat message or a terminal and the selection includes the space after it. They paste
it into Folder. The path looks right, but the line under it says "This folder does not exist on buildbox." and Launch is
refused for the same reason. The user checks on the host, finds the folder and starts to doubt Farhelm or the host.
Nothing points to the space, which cannot be seen. A path copied from a shell command, such as "~/My\ Project", fails
the same way, though there the backslash is at least visible.

## Details

For paths beginning with `/` or `~/`, the launcher sends the field's text unchanged, both for the check while typing
(crates/gui/farhelm-gui/src/launcher/view/folder_check.rs:104-190) and for the launch. The host changes only a leading
`~` (`expand_tilde_path`, crates/farhelm-supervisor/src/service/core.rs:4297) and then looks the path up exactly
(`check_cwd_access`, line 4420). The text field removes a copied line end
(crates/gui/farhelm-gui/src/components/text_input.rs:1411-1430), but its comment says that a space the text really ends
with stays. The warning does not repeat the path, so there is nothing to compare. The Default checkout folder setting,
by contrast, is trimmed when it is saved.

Folder names that really end in a space are legal, so a fix should not simply cut spaces off. It can try the exact path
first and, if that is missing, the path without outer spaces. Or the warning can say "The path ends with a space." A
leading space now triggers a local warning that the path must start with / or ~/. A trailing space remains part of the
folder name.

R-6S59J and R-WEB5Y describe the warning and do not mention spaces.

Confidence: confirmed from source; not run. How often people paste such paths is a judgment. Suggested bucket: other,
because the launch is refused and typing the path again fixes it.

This entry came from the whole-product user-experience review.
