# Trash rows do not say which session a checkout belonged to or give its path

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

A user needs a file from a deleted session. Trash says that files can be copied out of a folder on its host. Its rows
show names such as `web-20261113T174055Z` with the repository and a time, but not the session's title or branch, so
among several checkouts of one repository the user has to guess. The folder that holds them is a line below all rows. If
the host has two such folders, no row says which applies. None of this can be selected or copied, so the path is retyped
by hand, over SSH for a remote host.

## Details

`entry` (`crates/gui/farhelm-gui/src/trash/dialog.rs:1008-1144`) draws name, size, repository and time. The full path of
each checkout is sent to the app but not drawn; `folders` (`trash/listing.rs:185-200`) reduces the paths to their parent
folders, drawn after all rows (`dialog.rs:918-934`). The host does not send a session title. The app has a click-to-copy
field (`components/copy_field.rs`) that this dialog does not use.

A fix shows each row's full path with a copy control, and records the last session's title when the checkout is moved to
Trash so the row can show it.

Confidence: confirmed from source.

Suggested bucket: `other`. The work can be reached with effort.

Possible cover: `R-QVWQ1` says the dialog shows repository, time, size and the directory to copy work out of. It does
not accept rows that cannot be told apart. `R-AXJCJ` says ordinary use never needs SSH.

This came from the whole-product user-experience review, by reading source. Nothing was run. The defect is still there
on main at f3cacd97a.
