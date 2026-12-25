---
kind: fixed
---

Saving an SSH host's address without editing it no longer sends the old address again. That could undo an earlier
change that was still waiting for the host.

When an SSH host's address leads back to this computer, or to a sandbox or container Farhelm manages, Farhelm now
advises removing that new entry or changing its address, also when setting it up fails for that reason. The advice used
to be to remove the other one, which cannot be done for this computer and would delete the sandbox or container.

When the list of hosts cannot be read at startup, the Hosts heading no longer claims there are 0 hosts.

Not in a stable release before, so nothing to announce: Connection in Host settings now has the unsaved dot like the
other sections (`host-settings-sidebar.md`), and the text under "Manage sessions on this host without asking" no longer
says that agents must ask while "Run farhelm commands without asking" is on.
