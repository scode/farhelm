# A queued successful save reply can mask a later template deletion and reattach the draft to a replacement

Reviewed commit: 9f748234857d39987095859828d8a8eda0ad93a9

## TLDR

After saving a template, a later deletion and reuse of its name can leave the old draft editing the new template. A
subsequent rename can move the new template’s shortcuts.

## Details

Line references are against 9fd2195358b3c2256cf3d5051a9393393a733b61.

Review settings/l7 at `crates/gui/farhelm-gui/src/templates/editor.rs:1158`.

Source only. The pre-existing editor already trusted a reused name. This remaining case defeats the new continuity
guarantee in R-Y3VFW. crates/farhelm-helm/src/ui_channel.rs:1213-1226,1241-1248 sends the save changes and reply
together, then can send newer catalog changes. crates/farhelm-helm-client/src/channel.rs:280-302 signals a completion
and continues reading queued events without waiting for the GUI completion task.
crates/gui/farhelm-gui/src/session.rs:189-193 applies each ready event, while operations.rs:1404-1414 handles the reply
on a separate task. If save success, removal and recreation are queued when the pump drains, templates/dialog.rs:482-506
sees a readable absence while still writing. For an in-place edit templates/editor.rs:1142-1162 discards that
observation on success. For a rename the observer only tracked the old name. templates/dialog.rs:688-694 checks only the
latest catalog, which again contains the saved name. The editor remains attached and editor.rs:1022-1027 can rename the
replacement. Check the ordering against templates/leave_tests.rs:1369-1388 and :1439-1460, which do not queue
replacement after a successful reply. Apply settlement at the reply boundary before subsequent pushes or retain ordered
absence information after that boundary. An actual rename’s old-name removal must remain harmless. Follow-up establishes
the writer. crates/farhelm-helm/src/agent_requests.rs:766-810,3973-3990,4005-4041 and templates.rs:167-213,252-278
support separate template deletion and creation. With commands_without_asking, approvals.rs:669-674 and
crates/farhelm-proto/src/approvals.rs:469-484 let a delete and a plain template create finish without waiting on the
GUI. The UI pump and completion run on separate foreground tasks. With a ready queue containing only a few events the
pump need not yield between them. The GUI can be delayed while the helm publishes each distinct update. A later ordinary
Save after editing a field of the still-open draft overwrites the replacement through editor.rs:1022-1027 and the
unconditional PUT in crates/farhelm-helm/src/templates.rs:75-78,180-185. This is not merely a stale display. With
detachment the collision check would reject that same Save.

Reviewer priority — highest. Confirmed source route to loss of a newly saved template’s fields after a subsequent save,
however rare the queue timing. Confidence: confirmed by source, no execution.

Possible overlap — R-Y3VFW excepts disappearance during a successful pending write, but here deletion comes after
success in channel order. R-TSDZ2 covers concurrent field edits. R-Z9S77 allows stale untouched fields and R-TY8RF
allows races after a name check. Neither permits skipping the name collision check after a post-reply readable
disappearance. Compare crates/gui/farhelm-gui/src/templates/CONTRACT.md:168-175, editor_tests.rs:3168-3189. The delete
publishes its change separately at crates/farhelm-helm/src/templates.rs:275-277.
