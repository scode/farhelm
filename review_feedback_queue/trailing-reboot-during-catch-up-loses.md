# Reboot during catch-up loses Copy for messages already listed in the new snapshot

Reviewed commit: d2446de0486ffd2cbc66ba560e1b65cd7c7ffa52

## TLDR

If a host reboots after sending the queue but before finishing reconnect, the interruption card can omit the latest
messages and offer stale ones instead.

## Details

Review messages-9/l3 at d2446de0486ffd2cbc66ba560e1b65cd7c7ffa52

Relative to crates/gui/farhelm-gui/src, direct_agent/view.rs:3998 applies the snapshot and
direct_agent/transcript.rs:935 installs its entire queue. view.rs:11661,12628 uses that queue for display. Only
QueueUpdated (3963-64) or the last record part (4220-24,4240) copies it to recovery. Losing the connection discards
partial record state (4430). session_pane/card.rs:474-479,736-739 reads only the earlier copy. R-6A50T puts the entire
queue in the snapshot, only settlement needs the last record. R-F20D9 requires any complete queue to replace the
previous one. Consider returning to a discarded session with messages queued while absent, then reboot between snapshot
and last. The saved host queue can be gone and these messages need never have entered this viewer's outbox. Save the
full queue on snapshot receipt independently of settlement, filtering current returns once available.
terminal/set/tests.rs:12520-45 completes both attachments and misses the gap. Verify by tracing an interrupted
attachment after a changed snapshot, including an empty one. Additional source verification of split delivery:
crates/farhelm-supervisor/src/service/direct_stream.rs:238-245 sends the snapshot and record separately.
crates/farhelm-helm-client/src/terminal.rs:1028 queues individual outputs and its terminal/tests/direct_agent.rs:204-225
expects idle between them. direct_agent/view.rs:3688-97 consumes whatever is available. No atomic handoff protects this
interval. Synthesis: distinct from codex-5 l5. No dispatch, rejection or quit is needed. The latest queue can include a
saved message from a previous desktop launch, so this UI session has no outbox entry. R-48NJ4 explicitly allows a delay
after the snapshot. drafts.rs:1035-1060 also relies on the stale recovery copy for detecting unfinished input. In
contrast, the private-refusal path has already removed the queued message at codex/input.rs:414-415 before the refusal
reaches the app, and requires independent protection.

Suggested bucket: highest, a reboot can remove the host copy while the app discards the only remaining message text.
Confidence: confirmed in source, no runtime observation.

Possible coverage: R-ACCKR accepts loss of host state, but R-ATSYP explicitly requires preserving the last queue seen by
the app during the UI session.
