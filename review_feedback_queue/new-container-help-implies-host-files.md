# The launcher's words suggest that a new container sees the user's files, but it starts empty

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

A user who works in a folder on a Linux machine wants the agent contained and picks New container on that machine. The
help for Host says that the container is created "with your checkout and files inside it". The help for Folder says
"Start in an existing folder on this host", and Folder shows `~`. They launch, wait minutes for the first image, and the
agent reports an empty folder. Nothing in the launcher says that a container or sandbox cannot see the host's folders.

## Details

The Host help for containers is at `crates/gui/farhelm-gui/src/environment_ui.rs:871-874`. The Folder option in
`destination_choice` has one fixed help text (`crates/gui/farhelm-gui/src/launcher/destination_rows.rs:313`), also when
a new environment is chosen. The visible notice says only "Deleting the last session removes this container and its
files." (`crates/gui/farhelm-gui/src/environment_ui.rs:886`). A search of the launcher and the Containers page found no
words about host files. The container guide on the website does say that nothing is mounted from the host.

Fix: say in the open, near Folder, that a new container or sandbox starts empty and cannot see the host's folders, and
that Managed checkout brings a repository in. Correct both help texts.

Confidence: confirmed from source for the words and the behavior. That users read them this way is a judgment. Suggested
bucket: `high`, because this is a natural first use and the mistake shows only after a long wait.

Possible cover: R-EAJQB (no bind mounts) and R-GMYWK (Folder is the container's home) specify the behavior, not what the
user is told. R-R6CE3 asks only for the deletion note.

This came from the whole-product user-experience review. It was read in source and not run. The behavior is unchanged on
main at `f3cacd97a`.
