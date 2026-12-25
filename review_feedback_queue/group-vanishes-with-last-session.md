# A group disappears, with its name and place, when its last session is deleted

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

A user keeps one group per project, in an order they chose. At the end of a task they delete the finished sessions of
one project, meaning to start new ones tomorrow. With the last one the group itself goes: its name, its place and
whether it was folded. The Delete question does not mention it. The next day they have to move the first new session
into a new group, type the name again and move the group back to its place.

## Details

`prune_empty` (`crates/farhelm-helm/src/store/session_groups.rs:110-118`) deletes every group without members, in the
transaction that removed the last one. It runs for a move, for a session that is no longer listed and for a removed
host. An empty group cannot be made either: a new group needs at least one session (`session_groups.rs`,
`GroupError::EmptySelection`). No text about the group was found in the Delete question or the bulk delete code.

Starting the new session before deleting the old one, or using Replace, keeps the group, but nothing says so.

Verify by grouping one session, deleting it, and looking for the group in the list and under Move to group.

A fix keeps an empty group, drawn as an empty heading, until the user removes it with Ungroup. A smaller one tells the
user in the Delete question that the group goes too.

Confidence: confirmed from source, not run. Suggested bucket: `other`. The loss is a name and a position, but it comes
back with every finished batch of work.

Possible cover: R-C17C9 (`CONTRACT/session-list.md`) says that a group disappears when its last member moves out or is
deleted. It gives no reason and does not call the loss accepted. The user documentation states it as well. A fix changes
that rule.

This comes from the whole-product user-experience review. Two reviewers reported it. The related finding that new
sessions never start in a group is a separate item.
