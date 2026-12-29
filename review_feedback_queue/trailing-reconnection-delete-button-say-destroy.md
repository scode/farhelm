# After reconnection the Delete button can still say it will destroy the entire sandbox or container in its tooltip

Reviewed commit: a84edcff29b2a65987cc09409278e4e115344971

## TLDR

A user reviewing a deletion can see the new session-only confirmation alongside help that still says the whole
environment will be deleted.

## Details

Review hosts-14/l5 at a84edcff29b2a65987cc09409278e4e115344971

Static inspection. Under crates/gui/farhelm-gui/src/, session_list/delete.rs:303-325 narrows the offer on reconnect.
session_list/environment_delete.rs:181-190 chooses different help (environment_ui.rs:1901-1909,1953-1961).
prompt.rs:1174-1185,1282-1294 changes the help but retains the control and focus. As documented at prompt.rs:1922-1928,
layers/tooltip.rs:645-665,785-800,891-924 retains the initial help while waiting or visible. Check the help when
keyboard focus stays on Confirm across a host push, including a tooltip scheduled before the push. The new tests inspect
prompt words and outgoing commands without checking the held tooltip. Invalidate the old tooltip on a scope change while
preserving focus, or use help that remains accurate across both scopes.

Suggested bucket: other, misleading text about a destructive action. The outgoing request remains narrower and still
requires a fresh answer, so no excess deletion established. Confidence: confirmed by source.

Possible coverage: R-KYSGE specifies retaining a tooltip but does not justify contradictory destruction warnings.
R-DAVT7 calls for replacing Confirm help with the reword. Shared mechanism with l3, distinct control and commit.
