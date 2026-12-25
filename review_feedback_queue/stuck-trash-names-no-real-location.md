# When a trashed folder cannot be deleted, Farhelm names neither the file nor the folder's real name

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

An agent ran Docker in a managed checkout and left files owned by root. The user deletes the checkout from Trash. The
row turns to "Could not free space" with "permission denied while removing files; check ownership and directory
permissions". It does not say which file. The user opens the folder shown after "On disk" and looks for the name on the
row, which is not there: Farhelm renamed it to a name starting with `.rm:`, which a plain `ls` hides. They may conclude
that it is gone, while the space stays used and every Retry fails the same way.

## Details

`failed` (`crates/farhelm-supervisor/src/service/trash_remover.rs:243-256`) replaces every permission error with that
fixed sentence. The error underneath has no path either: the removal walk returns bare system errors
(`checkout_trash.rs:297-396`). "Something is mounted inside this archive ... unmount it before retrying" (`:355-359`)
does not say what is mounted where.

`retire_archive` (`:840-854`) renames the folder with the prefix `.rm:` (`:46`) before removal. `listed_archive`
(`:502-520`) strips the prefix from the name and keeps the real path in another field, which the app receives and does
not draw: the failed row shows only time and reason (`crates/gui/farhelm-gui/src/trash/dialog.rs:1129-1141`), and "On
disk" shows only the parent folder. The bell's notice carries no path at all and suggests retrying (`rail_notices.rs`).

A fix adds the path of the first entry that failed to the error, keeps it in the permission sentence, and shows the
folder's full current path, with a way to copy it, on a failed row and in the bell.

Confidence: confirmed from source. How often agents leave such files is a judgment.

Suggested bucket: `high`. Root-owned files from containers are common in agents' checkouts, disk space stays used, and
the user gets an instruction they cannot follow.

Possible cover: `R-M3446` says that Farhelm never changes permissions and shows a reason with Retry. `R-QVWQ1` promises
the directory to copy work out of. None accepts a missing or wrong location.

This came from the whole-product user-experience review, by reading source. Nothing was run. The defect is still there
on main at f3cacd97a.
