# A collapsed group gives no sign that a session inside it failed

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

A user keeps a project's sessions in a folded group and watches the group's dot. The host restarts overnight and every
session in the group is interrupted, or one ends in an error. The heading shows only a name and a count, as if there
were nothing to report, or a healthy green dot because another member runs. The same silence hides refused commands: a
user marks eight sessions, confirms Delete and folds the group, two deletes are refused, and the heading only counts
fewer sessions.

## Details

`Attention::highest` (`crates/gui/farhelm-gui/src/session_list/groups.rs:78-98`) picks the heading's dot from the
members' live status. It skips every member for which `status::live` returns nothing, and that is the case for exited,
interrupted and failed sessions (`crates/gui/farhelm-gui/src/session_list/status.rs:314-332`). `Live::group_rank`
(`status.rs:89-101`) ranks only waiting, unseen idle and running. In an open group the same rows are amber or red.

A refused Stop, Delete, Restart or Replace is drawn on the session's own row. The heading's refusal line
(`groups.rs:288-300`) reads only operations on the group itself. The marks are cleared when the batch ends, failures
included (R-Q4DVY), so nothing in the visible list tells that two sessions remained.

Verify by folding a group, letting a member end in an error, and looking at the heading; then by refusing a member's
Delete while the group is folded.

A fix gives the heading a mark for a member that failed or was interrupted and has not been opened since, or whose last
command was refused, and names that session in the mark's help. The compact row already has a small icon for ended
states.

Confidence: confirmed from source, not run. Suggested bucket: `other`; it needs a folded group, and opening the group
shows everything.

Possible cover: R-M7S37 (`CONTRACT/session-list.md`) defines the dot as waiting, then unseen idle, then running. It
specifies the set and does not accept missing failures. R-87FAP keeps bulk failures on their rows and does not discuss
rows that are hidden.

This comes from the whole-product user-experience review. One reviewer reported the ended states and another the refused
commands.
