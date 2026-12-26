# Refreshing the leftover container list gives no sign that it is being read

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

In Settings, Containers the user sees "None found" or an error about leftover containers, fixes the host and presses
Refresh. The leftovers part does not change until the answer comes, which can take 20 seconds. If the answer is the
same, nothing ever changes. The user cannot tell a fresh answer from an old one. The only Refresh stands beside the
other heading, "Container hosts", so a user looking at the leftovers may not find it at all.

## Details

Bucket: `other`. Missing feedback on a control that works.

From the whole-product user-experience review at a81241ccde7526f6b3020e5624c9e9c6accffef9. Source and contract analysis
only; nothing was run.

`start_round` (`crates/gui/farhelm-gui/src/settings/containers.rs:187-197`) keeps `leftovers` and `leftover_error` and
records no reading state. Rendering (526-546) draws 'Checking for other containers...' only before the first answer of
the opening. The leftovers heading has no action (522); Refresh is attached to the hosts heading (588-595), and only its
hover help mentions the leftovers.

The Tensorlake list shows 'Checking...' during each read, then 'None found' with the time it was checked, and has
Refresh beside its own heading (R-NQXPW, R-R0GSG).

Fix: follow that pattern here. Show that a read is running, show when the list was last read, and put a Refresh beside
the leftovers heading.

Confidence: confirmed from source, and unchanged on the main branch checked while recording.

Possible cover: none that accepts it. R-DNXMR says the list follows the sandbox-leftovers pattern, which supports the
finding. The planned `containers-leave-nothing-behind` keeps Refresh as the way to retry hosts that were not asked, so
more users will depend on this feedback.
