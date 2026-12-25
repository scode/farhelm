# Importing erases the groups, pins and mutes of remote sessions, even for hosts the file brings back

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

A user has sorted many remote sessions into named groups, pinned some and muted others. They import their own earlier
export on the same computer to undo a settings change. The same hosts reconnect by themselves and the sessions come
back, but every group, pin, pin order, mute and read mark on them is gone, groups that held only remote sessions have
disappeared, and the New dialog no longer offers the folders used on those hosts. The question before the import listed
what would be overwritten and did not mention any of this. An export does not contain it either, so it cannot be
restored.

## Details

`apply_contents` (`crates/farhelm-helm/src/store/config_bundle.rs:3304`) deletes every ordinary SSH host row (line 3324)
and inserts new rows with new IDs, without matching a returning host by its identity. The tables that hold this state
reference the host row with `ON DELETE CASCADE`: read marks, pins and notification marks
(`crates/farhelm-helm/src/store.rs:794-834`), group members (`store/session_groups.rs:24`), mutes
(`store/session_mutes.rs:15`), and launch and folder history. `session_groups::prune_empty` (line 3531) then removes the
emptied groups. The test `import_prunes_groups_emptied_by_replaced_hosts` (line 5440) pins the loss of the group.

On the same machine no Take over is needed: the owner ID a supervisor compares is derived from the registry namespace
(`helm_identity`, `store.rs:6759`), which an import leaves alone. So the sessions really do come back at once, without
their arrangement.

The question's words are `REPLACES_ALL` and `KEEPS` (`crates/gui/farhelm-gui/src/settings/transfer.rs:826-831`). They
list settings and say that running local sessions stay. `EXPORT_HELP` (lines 98-101) says 'running sessions' are left
out, and does not say that their groups and pins stay behind while the sessions themselves arrive after Take over on a
new machine.

A fix keeps the existing row, or moves its dependent state to the new one, when an imported host has the same identity
as a replaced one. At the least, the question should say that groups, pins and mutes of remote sessions will be lost.
Verify by extending the test above with a bundle that holds the same host identity.

Confidence: confirmed from source. Suggested bucket: `highest`, with doubt. For it: the arrangement is made by hand, it
cannot be restored, and the loss goes beyond what the confirmation states, which `review_feedback_queue/AGENTS.md`,
'Priority buckets', says keeps `highest`. Against it: the sessions are untouched and the arrangement can be rebuilt by
hand, so both reviewers suggested `high`. The recent folders alone would be `other`.

Possible cover: `R-YQD2C` says replaced hosts take their dependent rows with them and emptied groups are retired;
`R-C17C9` says empty groups disappear; `R-JM5AR` ties this state to the host entry. They describe the mechanism, do not
mention a host that the file brings back, and do not accept the loss or the silence.

This comes from the whole-product user-experience review. It was read from source, not run. The code was unchanged on
main when this was recorded.
