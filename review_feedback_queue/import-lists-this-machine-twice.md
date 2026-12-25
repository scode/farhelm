# Importing on a machine the old one managed over SSH lists it twice without saying so

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

A laptop manages a desktop as one of its remote hosts. The user makes the desktop their main machine and imports the
laptop's file there. The desktop is now in the Hosts list twice: as this computer, and as a remote host that points back
at itself. The import knew this and cleared that entry's permissions, credential choices and tunnels, but the question
and the result count it as an ordinary imported host. The user finds a broken row and has to work out that it is the
computer they are sitting at.

## Details

`apply_contents` checks each imported SSH host with `collides_with`
(`crates/farhelm-helm/src/store/config_bundle.rs:1518`). A host whose identity is this machine's own arrives without its
identity, permissions, credential choices and tunnels (line 3348). `counts` (line 657) leaves its tunnels out and still
counts it among the hosts. The tests `an_imported_host_claiming_this_machine_arrives_without_its_identity` (line 5031)
and `..._without_its_trust` (line 5059) pin this.

Nothing tells the user. The inspection has no field for it, and neither `ImportSummary::render`
(`crates/gui/farhelm-gui/src/settings/transfer.rs:932`) nor `imported_line` (line 775) mentions it. Only the website's
Settings page does, and it advises fixing the address, which makes no sense for a host that is this very machine.

The row then connects back to this machine and reads Duplicate, or stays unreachable if this machine does not accept SSH
from itself. The advice on the Duplicate row, to remove the local host, is a separate queued item,
`duplicate-host-advice-removes-local-host.md`, planned in `plans/queue/host-settings-keep-edits.md`. This file is only
about the import.

A fix leaves this machine out of the imported hosts and says so in the question, or names the entry in the result and
advises removing it. Leaving it out changes `R-YQD2C` and `R-CC2S1`, and templates or checkout overrides that name that
host would have to follow to this machine or be dropped.

Confidence: confirmed from source for the import and its silence. The unverified premise is that the row reaches
Duplicate, which needs this machine to accept SSH at the imported address and to run the same Farhelm installation that
the old computer managed. Suggested bucket: `other`; nothing stops working. Possible cover: `R-YQD2C` and `R-CC2S1`
specify that the host arrives stripped, and do not accept leaving the user untold.

This comes from the whole-product user-experience review. It was read from source, not run. The code was unchanged on
main when this was recorded.
