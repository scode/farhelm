# One host whose trash cannot be read disables Delete all everywhere, with no reason and no retry

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

A user with a laptop and a slow SSH host opens Trash to free space. The slow host does not answer in time, so its card
shows an error and no way to try again. The footer's Delete all is grey for all hosts, and its hover help still says
that it deletes every trashed checkout on all reachable hosts. Waiting does not help. The user is not told that the
other host is the reason, that closing and reopening Trash reads it again, or that each host's own Delete all still
works.

## Details

`global_batches` (`crates/gui/farhelm-gui/src/trash/listing.rs:515-547`) returns nothing until every reachable host has
a readable listing. The footer button is then drawn busy with fixed help (`trash/dialog.rs:705-719`). The error block of
a failed read has no control (`:881-885`), and `TrashButton::listed` (`trash.rs:348-378`) reads again only a host that
had reported removing something. Other reads come from opening the dialog, a reconnect or a change in that host's trash.

The same help stays on entry and host buttons that are unavailable for other reasons. For a host with more than 10,000
items the card says that only bulk deletion is unavailable, but `entry_target` (`listing.rs:422-438`) refuses single
deletes there too.

A fix adds Try again to the failed card, and gives each unavailable button help that names what it waits for, or lets
Delete all go ahead on the hosts that answered.

Confidence: confirmed from source.

Suggested bucket: `other`. The hosts' own buttons are a way round it and nothing is lost. It could be `high`, since one
passing failure stops cleanup everywhere without explanation.

Possible cover: `R-ADFJ2` and `R-61PDF` specify that Delete all waits for every reachable host. Neither covers the
missing reason or the missing retry.

This came from the whole-product user-experience review, by reading source. Nothing was run. The defect is still there
on main at f3cacd97a.
