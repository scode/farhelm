# New, cloned and agent-started sessions always land outside every group

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

A user keeps a group for a project and wants a second session for it. Neither New nor Clone can put the session in the
group, even when they clone a session that is in it. The new row appears below all the groups, away from the sessions it
belongs with, and has to be moved in from its menu or by dragging. The same goes for every session that an agent in the
group starts, so a group needs constant upkeep.

## Details

A session gets a group only by an explicit move, or by copying another session's: `inherit`
(`crates/farhelm-helm/src/store/session_groups.rs:122`) is reached through `inherit_viewer_state`, and its only caller
outside tests is the second half of Replace (`crates/farhelm-helm/src/sessions.rs:5294`). A search of the launcher's
source found no use of session groups. A group's own menu offers Rename, Move up, Move down and Ungroup
(`crates/gui/farhelm-gui/src/session_list/menu.rs`, `group_contents`), so there is no way to start a session from the
group either.

Verify by cloning a grouped session and looking at where the clone appears.

A fix could let a clone join its source's group and add "New session in this group" to the group's menu. Whether
sessions started by an agent should join its group is a design choice.

Confidence: confirmed from source, not run. Suggested bucket: `other`; a missing convenience that costs a few clicks for
each new session.

Possible cover: R-0X06T (`CONTRACT/session-list.md`) says what Restart, Replace, Replace with and Delete do to
membership and does not mention New, Clone or sessions started by agents.

This comes from the whole-product user-experience review. Two reviewers reported it.
