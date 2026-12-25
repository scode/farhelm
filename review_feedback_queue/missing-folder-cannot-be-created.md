# The launcher cannot create a folder for a new project and keeps saying it is missing after it was made

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

A user wants an agent to start a new project in ~/src/new-idea on a remote host. They type the path and read "This
folder does not exist on buildbox." Launch is refused. Nothing offers to create the folder, neither there nor in Browse,
and the line does not say what to do. The user has to make the folder in a terminal on that host, or start the agent in
the wrong folder. If they leave the launcher open while they make the folder elsewhere, the warning is still there when
they come back, although Launch would now work.

## Details

The warning's words are in `FolderProblem::lead` (crates/gui/farhelm-gui/src/launcher/view/folder_check.rs:80-86) and
come without an action. Browse offers only existing folders. The host refuses a missing directory at launch
(`check_cwd_access`, crates/farhelm-supervisor/src/service/core.rs:4420). A search of the launcher and the helm's
session requests found nothing that creates one. A managed checkout does create its missing checkout folder (R-1NYXP),
so the two destinations differ.

The check is sent only when the host, its connection or the path changes
(crates/gui/farhelm-gui/src/launcher/view/latest.rs and `check_key`,
crates/gui/farhelm-gui/src/launcher/view/folder_check.rs:104-125). Coming back to the window does not repeat it. Editing
the path away and back does.

A fix offers "Create it" on the warning line when only the folder is missing, or asks for confirmation at Launch. It
should not create a folder silently, because a mistyped path would then start the agent in a new empty folder. The check
should also run again when the window becomes active, or a short time after a "missing" answer.

R-JH3ZF says that the working directory is an existing directory and explains only why relative paths are refused.
R-WEB5Y makes the warning advisory. R-AXJCJ says that standard operation never requires SSH, which argues for a way to
do this in Farhelm. One exists today, though it is not mentioned: a Bash or Zsh session in the parent folder.

Confidence: confirmed from source; not run. Suggested bucket: other, because that workaround takes one command. It could
be high, since starting a new project is common.

This entry came from the whole-product user-experience review.
