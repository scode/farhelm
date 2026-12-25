# Importing gives this computer the old one's name, icon and color, against what the page says

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

A user who named their old laptop 'Work MacBook' imports its configuration on a new computer they already named
'Studio'. The question says that this machine's host identity stays as it is. Afterwards the new computer is listed as
'Work MacBook', with the old icon and color, and its local sessions appear under that name. If the old computer had no
name of its own, 'Studio' is simply erased. While both computers are in use they carry the same name, and the user may
think they are looking at the other one.

## Details

`apply_contents` runs `LOCAL_HOST_UPDATE` (`crates/farhelm-helm/src/store/config_bundle.rs:3245`, run at line 3322) with
the file's alias, icon and color for this machine's own row, empty values included. The alias is what the app shows as
the host's name. The test `import_keeps_this_machine_and_replaces_its_remote_hosts` (line 4750) pins the old machine's
name on the destination.

`IMPORT_HELP` and `KEEPS` (`crates/gui/farhelm-gui/src/settings/transfer.rs:112-114` and lines 830-831) say 'This
machine's host identity and any running local sessions stay as they are.' There 'host identity' means an internal ID,
which a person reads as the name. `REPLACES_ALL` (line 826) does not list the name either, and the result line does not
mention it. The website says 'Your Mac's local host and any sessions running locally stay intact.'

A fix keeps the destination's own name and appearance, at least when the user has set them, or says in the question that
this computer takes the exported one's name, icon and color. The first also needs `R-YQD2C` and the test above changed.

Confidence: confirmed from source. Suggested bucket: `other`, confusing but quickly corrected in the host's settings.
Possible cover: `R-YQD2C` says this machine's row 'takes the bundle's alias and appearance', without a reason. `R-CC2S1`
says this machine's own host 'keeps its identity' and does not mention the name. Neither accepts the contradiction with
what the user is told.

This comes from the whole-product user-experience review. It was read from source, not run. The code was unchanged on
main when this was recorded.
