# Import warns about recent remote folders but silently erases recent remote launch setups too

Reviewed commit: eef318134eb14de007514fc5aa3c86b822d2d8ab

## TLDR

Even importing the same machine's own export removes reusable remote launch choices. The new warning only mentions
recent folders and session organization.

## Details

Review hosts-10/l3 at eef318134eb14de007514fc5aa3c86b822d2d8ab

crates/farhelm-helm/src/store/config_bundle.rs:327-330 excludes both histories and :3475-3479 deletes the remote host
rows. crates/farhelm-helm/src/store.rs:4169-4183,4219-4231 cascades both histories separately. A recent setup fills all
saved choices and destination (CONTRACT/launcher-flow.md:391-396), distinct from folder recall. Compare
crates/gui/farhelm-gui/src/hosts/remove.rs:127 which names both. Add recent setups to EXPORT_HELP and REMOTE_LOSSES in
settings/transfer.rs and check both accessible strings in export_and_import_explain_what_remote_sessions_lose. The
deletion predates this change, the new explanation is incomplete.

Suggested bucket: other, loss of a convenience history. No established loss of unique user-authored work. Confidence:
confirmed by source.

Possible coverage: CONTRACT/durability-and-upgrades.md:478-484 R-CC2S1 excludes launch history from exports. R-D49ES
lists mandatory losses but does not justify omitting this one.
