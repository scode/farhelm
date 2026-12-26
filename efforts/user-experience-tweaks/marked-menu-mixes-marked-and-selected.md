# The marked menu says "marked" and "selected" for the same sessions, under the heading "Session metadata"

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

A user has four sessions marked and another one open. In the menu for marked sessions, every item speaks of marked
sessions except one, which says "Mark selected sessions as unread". The list highlights the open session separately from
the marked ones, so the user has to wonder whether "selected" means that one.

The menu's heading is "Session metadata", a developer's term that doesn't say what the menu is for.

## Details

The item texts are in `MetadataAction::description` (`crates/gui/farhelm-gui/src/session_list/marking.rs`, ending at
line 336). The one for reading, "Clear unread indicators on marked sessions", and the others say "marked". The heading
is in the marked menu's render function (about line 1598).

How to verify: read those lines.

Fix: say "Show marked sessions as unread", since "Mark marked sessions" reads badly. Give the menu a plain heading such
as "Session actions".

Possible cover: R-R3HZT says that open and marked are separate states. It says nothing about these words, and it is the
reason the two should not be confused.

Suggested bucket: other. This is wording only. Confidence: confirmed from source.

From the whole-product user-experience review at the reviewed commit. Everything here comes from reading the source, the
tests and the rules. Nothing was built or run. The behavior is the same on `main` at `f3cacd97a`.
