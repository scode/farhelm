# A pinned session's way out of its group is called Global pins instead of Remove from group

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

A user pinned a session inside a group and now wants it out of the group. For any other session, Move to group offers
"Remove from group". For this one that line is missing, and in its place stands "Global pins", with the same folder icon
as the groups. The sidebar has no heading of that name, so it reads like another group. Marking the same session
together with a second one brings "Remove from group" back.

## Details

`crates/gui/farhelm-gui/src/session_list/groups.rs:459-481` picks the label: a menu for a single row that is grouped and
pinned gets "Global pins" with the help "Leave the group and stay pinned above all groups", and everything else gets
"Remove from group" with "Leave the group". Both send the same request (`SessionGroupTarget::Ungrouped`).

Verify by opening Move to group for a pinned group member, then for the same member marked with another one.

A fix uses "Remove from group" in both cases and says in the help, or in a line under it, that the session stays pinned
above all groups.

Confidence: confirmed from source, not run. Suggested bucket: `other`; the hover help explains the item once the user
rests on it.

Possible cover: R-XX2VE (`CONTRACT/session-list.md`) names the item "Global pins" and gives no reason for the name, and
R-XC924 says that the list has no Pinned heading. A fix changes R-XX2VE's text.

This comes from the whole-product user-experience review.
