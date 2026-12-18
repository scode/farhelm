---
kind: changed
---

Farhelm no longer checks for old terminals (the ones earlier releases ran in tmux) each time it starts on a host.
Updating to 0.39.0 already ended them and marked the sessions that ran in them as interrupted, ready for Restart.

Context for curation: this only matters on a host where 0.39.0 or later failed to end the old terminals at startup (it
logged the failure and started anyway, still marking those sessions interrupted). On such a host, a tmux server an
earlier release started can keep running until you end it yourself or the host reboots, and its leftover `tmux.sock` and
`tmux.conf` stay in Farhelm's state directory, unused. Notifications about old terminals that are already in the session
list stay there as history.
