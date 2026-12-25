# In a Clone, picking another host and coming back replaces the cloned session's folder

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

The user opens Clone from the menu of a session that is not the one open behind the dialog. Folder shows that session's
project. They pick another host to see whether to run there, change their mind and pick the first host again. Folder now
shows the folder of the open session if it runs on that host, otherwise the host's most recent folder, or the home
folder. Nothing says that it changed. Launch then starts the clone in a different project from the session it was made
from.

## Details

A Clone's folder counts as untouched, so `choose_host` (crates/gui/farhelm-gui/src/launcher/draft.rs:1148) replaces it
on every change to another host. On the way back, the default comes from `default_folder`
(crates/gui/farhelm-gui/src/launcher/entry.rs:645), which looks only at the open session, and otherwise from the host's
launch history. The draft (`clone_of`, crates/gui/farhelm-gui/src/launcher/draft.rs:567) does not remember the source's
folder and host. The documentation of `default_folder` says that picking another host and then the open session's again
brings its folder back. That holds for a Clone only if the cloned session is also the open one.

A fix keeps the source's folder and its host in the Clone draft and uses them again when that host is chosen, before any
other default. To verify, clone a session that is not open in a launcher test, switch hosts twice and check the folder.

R-QNDMB in `CONTRACT/launcher-flow.md` says that a host change seeds an untouched folder again, and does not mention the
return to the source's host. R-6F4CH restores the source's folder in a Clone when the user goes back from a repository
to an existing folder, which suggests that the same is wanted here. The triaged entry
`leaving-new-environment-leaves-folder-at-home.md` has the similar loss through New container or New sandbox. Its
planned fix, in `plans/queue/folders-stay-with-their-machine.md`, does not change this case.

Confidence: confirmed from source; not run. Suggested bucket: other, because the field does show the new folder and the
detour is uncommon.

This entry came from the whole-product user-experience review.
