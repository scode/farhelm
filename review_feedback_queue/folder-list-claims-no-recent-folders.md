# The folder list says "No recent folders" when they are loading, unreadable, offline or just not matching

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

A user picks a host that is asleep and opens Folder to find last week's project. The list says "No recent folders",
although the host has a history that will show once it connects. The same words appear while the history is still
loading, and for as long as the launcher stays open if it could not be read. They also appear when the user types a few
letters that match none of the eight folders in the list. In all of these cases the sentence is wrong, and the user
concludes that Farhelm forgot their folders and types the path from memory.

## Details

`draw_folder_rows` (crates/gui/farhelm-gui/src/launcher/view/folder_list.rs:299-326) draws "No recent folders" whenever
no recent folder is among the rows. `folder_choices` (lines 118-150) turns a missing history into an empty list and
applies the typed text as a filter. `launch_history` (crates/gui/farhelm-gui/src/launcher/view/history.rs:403-411) has
nothing while the read is out, after a failed read, and for any host that is not connected (`history_key`, lines
86-100). The module documentation says that a failed read is treated as no history. A failed read also makes the
prefilled folder the home folder, and nothing tells the user why.

A fix gives each state its own words: "Reading recent folders…", "Couldn't read recent folders", "Recent folders show
once buildbox is connected" and "No recent folder matches". The repository suggestions already tell such states apart
(`repository_empty_message`, crates/gui/farhelm-gui/src/launcher/search.rs:986-998). Tests in
crates/gui/farhelm-gui/src/launcher/folder_list_tests.rs pin the present words for a host that is not connected and for
a read that is still out.

`history-search-says-no-match-while-unread.md` reports a similar statement in the command box's search. Its decided fix
does not reach this list. R-ZW3TV describes the list and its filter without these states.

Confidence: confirmed from source; not run. Suggested bucket: other, because the path can still be typed.

This entry came from the whole-product user-experience review.
