# The import result says hosts were removed that the file put straight back

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

A user with three remote hosts imports their own earlier export. The result reads 'Imported 3 remote SSH hosts, ...' and
then 'Removed 3 previous remote SSH hosts.' All three hosts are in the list, so nothing the user would call removed was
removed, and they have to compare the list from memory to be sure. If one host really had been missing from the file,
the line would still say that three were removed.

## Details

`apply_contents` returns `removed_ssh_hosts` as the number of all earlier ordinary SSH host rows
(`crates/farhelm-helm/src/store/config_bundle.rs:3536`). It does not compare their destinations or identities with the
imported hosts. `imported_line` (`crates/gui/farhelm-gui/src/settings/transfer.rs:782-788`) prints the number.

The number is true of the stored rows, which are deleted and written again, and false in the sense a user reads.

A fix counts, and names, only the earlier hosts that have no counterpart in the file by identity or destination, and
says nothing when there are none. `import-question-hides-lost-hosts.md` asks for the same names before the answer, so
the two fit in one change. The internal list that drives the teardown must stay complete.

Verify with a store test that imports a store's own export. Confidence: confirmed from source. Suggested bucket:
`other`, misleading words after a correct action. Possible cover: none found; `R-YQD2C` says only that the result names
what the running helm must reconcile.

This comes from the whole-product user-experience review. It was read from source, not run. The code was unchanged on
main when this was recorded.
