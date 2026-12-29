# A delayed permission reply can put the previous run’s warnings on a restarted session

Reviewed commit: dfd616578b8ccd5614240c7b007510058ea1bf9c

## TLDR

After Restart the session can briefly report unrestricted access observed only in its previous run.

## Details

Line references are against 9fd2195358b3c2256cf3d5051a9393393a733b61.

Review protocol/l1 at `crates/farhelm-helm/src/sessions.rs:3518`.

Synthesis adds caller and impact evidence. The UI sends in order (crates/gui/farhelm-gui/src/operations.rs:866-875), but
an approved agent Restart enters independently at crates/farhelm-helm/src/agent_requests.rs:3418-3427.
client.rs:2389-2392,3179-3197 wakes separate request tasks, without serializing cache commits. A delayed task can resume
after Restart records its row. Even an unknown new status leaves the old warning visible because
crates/gui/farhelm-gui/src/permission.rs:209-214 checks warnings before staleness.
CONTRACT/session-status-row.md:415-425,440-445 limits the effect to display. The refresh request at sessions.rs:3569 is
no guarantee of successful correction while offline. Source resolves the lead.
crates/farhelm-supervisor/src/service/handlers.rs:2690-2712 checks generation before awaiting checkout metadata and
sending. A Restart can overtake the old snapshot or its recording on the helm.
crates/farhelm-supervisor/src/service/core.rs:15763-15784 preserves both creation fields on Restart.
crates/farhelm-helm/src/sessions.rs:4469 records Restart and :3518-3528,3562-3569 then OR old flags into that new row on
the same connection. manager.rs:3029-3047,3066-3081 checks connection only.
crates/gui/farhelm-gui/src/session_list/summary.rs:298-306 displays those flags. Compare the receipt’s run against a run
identifier carried on the cached row before merging, refreshing on mismatch. The existing sessions_tests.rs:4020-4022
checks tabs and an older list, not Restart.

Reviewer priority — other, transient incorrect attribution until refresh. Confidence: confirmed by source, no execution.

Possible overlap — R-86HKJ allows conservative merges but R-P951M resets observed history on Restart.
