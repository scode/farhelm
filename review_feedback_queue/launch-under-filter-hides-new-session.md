# A session started while the list is filtered never appears in the list, and nothing says why

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

A user filters the list to Waiting to work through questions, or to one machine, and then starts a new session. It opens
in the main area, but the sidebar does not list it and no row is highlighted, because a fresh session is not waiting or
runs somewhere else. If the user clicked elsewhere while it started, it does not open either: a message saying it
started shows for about four seconds, and after that there is no trace of it. They may think the launch failed and start
it again. Picking a hidden session in the quick switcher, by contrast, clears the filters so that the session can be
seen.

## Details

A successful launch ends in `opened` (`crates/gui/farhelm-gui/src/launcher/launch.rs:1149-1185`). It either calls
`selection::choose`, which selects and remembers the session and does not touch the filters, or shows the "Started"
pill, which has no action. The code that widens the filters for a hidden session is `SessionList::picked_from_switcher`
(`crates/gui/farhelm-gui/src/session_list/filters.rs:377-390`), and its only caller is the quick switcher
(`crates/gui/farhelm-gui/src/session_list/quick_switcher.rs:830`).

New proposes a host from the open session and not from the host chosen on the rail, so a launch on a host other than the
filtered one is easy to reach. Sessions in a new sandbox or container belong to no host on the rail, so any host filter
hides them. The remaining clues are the pressed filter, the host chip and the "N of M" count, all set earlier by the
user.

Verify by choosing Waiting, launching a session and looking for its row.

A fix applies the switcher's check after a launch that opens its session, and clears the filter that hides it. When the
launch does not open its session, the pill should say that the current filter hides it, or offer to show it.

Confidence: confirmed from source, not run. Suggested bucket: `other`; the session runs and All shows it, but starting
work and not finding it is a common, confusing moment.

Possible cover: R-KYPFG (`CONTRACT/launcher-flow.md`) shows the pill "including when a filter or Hosts hides the new
row", without saying why that is enough. R-PZA4M in the same file says that such a session "appears in the sidebar",
which a filter contradicts. R-KFDYW ("Filtering is not deselecting", in `CONTRACT/session-view.md`) is about applying a
filter over an open session. R-N0X7F gives the reset to the quick switcher only.

This comes from the whole-product user-experience review. Three reviewers reported it independently.
