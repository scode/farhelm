# An export leaves out sandboxes and containers without saying so

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

A user with two remote hosts and two Tensorlake sandboxes moves to a new laptop. The export page says it saves remote
SSH hosts, templates and recipes, and lists what it leaves out without mentioning sandboxes or containers. The import
reports two hosts. The user erases the old laptop. The sandboxes are not on the new one and cannot be taken over there,
although they still hold the agents' work and may still cost money. The most the new laptop offers is a list of
sandboxes that are not on this Farhelm, with a Delete button.

## Details

`scrub_hosts` (`crates/farhelm-helm/src/store/config_bundle.rs:1169`) deletes every sandbox and container host from the
exported copy (line 1193), and `scrub_templates` (line 1225) points their templates at the unmatchable
`host-not-exported`, so such a template arrives unusable. Nothing reports either. In
`crates/gui/farhelm-gui/src/settings/transfer.rs`, `EXPORT_HELP` (lines 98-101), `exported_line` (line 758) and
`imported_line` (line 775) do not mention them, and the import question speaks of sandboxes only as something on this
machine that blocks an import. The website's Export & import section has the same gap.

On the new machine, with the Tensorlake key imported or entered again, the sandboxes appear in Settings under 'Sandboxes
not on this helm', marked 'from another helm' (`crates/gui/farhelm-gui/src/settings/tensorlake_sandboxes.rs:85`, line
451), where the action is Delete (`R-HXMHF`). The matching container list covers only containers that this Farhelm owns
(`settings/containers.rs`, module docs), so containers left by the old machine do not appear at all.

A fix says on the export card, and after an export that dropped any, how many sandboxes and containers stay with this
machine, and advises finishing or deleting them before retiring it. The export's reply would have to carry that count,
or the app can count them from the host list it already has.

Confidence: confirmed from source for the omission and the missing words. The state on the new machine was read from
source, not observed. Suggested bucket: `high`, because work can be stranded and billing can go on in the very situation
the page is for. It is not `highest` as recorded, because Farhelm deletes nothing and the loss needs the user to retire
the old machine; if stranding an agent's work counts as losing it, it would be. Possible cover: `R-CC2S1` lists what
stays behind without naming sandboxes or containers, and `R-YDKKK` lists environment hosts as never exported. Neither
accepts leaving the user untold.

This comes from the whole-product user-experience review. It was read from source, not run. The code was unchanged on
main when this was recorded.
