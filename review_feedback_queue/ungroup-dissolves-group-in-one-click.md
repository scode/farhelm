# Ungroup dissolves a whole group on one click, with no question and no undo

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

A user keeps fifteen sessions of one project in a group. They open the group's menu to move it down and hit Ungroup, the
next item. The heading disappears for every window, and the fifteen sessions fall back among the other ungrouped ones in
whatever order the list is sorted. Nothing asked first and nothing offers to undo it. To repair it the user has to
remember which sessions belonged together, mark each one, create the group again with its old name and move it back to
its place.

## Details

`crates/gui/farhelm-gui/src/session_list/menu.rs:1312-1329` builds the item: its click closes the menu and sends
`groups::ungroup(id)` at once. The panel lists Rename, Move up, Move down and Ungroup in that order
(`menu.rs:1337-1348`), with no separator and no danger color, and End moves focus straight to Ungroup. The helm deletes
the group row (`crates/farhelm-helm/src/store/session_groups.rs`, `ungroup_sessions`), and the memberships go with it by
cascade (`session_groups.rs:26`), so nothing is left to restore from. The line under the item, "Keep the sessions and
their pins", is true but does not say that the grouping is lost.

Verify by reading the click handler: there is no question between it and the request.

A fix could offer an undo for some seconds after Ungroup, or ask with the group's name and member count when the group
has more than a few members. Setting the item apart from the Move items would also help.

Confidence: confirmed from source, not run. Suggested bucket: `other`. The user pressed the item that does this, and no
session, conversation or pin is lost, only an arrangement made by hand. The related
`group-menu-shift-puts-ungroup-under-move-down.md` was first recorded as a borderline `highest` because a group is
dissolved unasked, and triage then judged that it looked like `other`. It has since been fixed in pull request 6176 and
is no longer in the queue.

Possible cover: R-MRV4N and R-SPMA1 (`CONTRACT/session-list.md`) specify what Ungroup does and that the menu offers it.
Neither mentions a question or accepts its absence. The related finding was about Ungroup taking Move down's place while
the menu is open. Its fix closes the menu when its items change and does nothing about a plain click on Ungroup.

This comes from the whole-product user-experience review. Three reviewers reported it independently.
