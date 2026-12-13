---
kind: fixed
---

Updates of remote hosts that Farhelm starts on its own no longer hold up adding or updating a host yourself, or starting
a new sandbox or container session, while they run on slow hosts.

Context for curation: automatic updates used the same four slots as setups, manual Updates, uninstalls and new
environment launches, so four slow background updates could stall all of those across the fleet. Automatic updates now
run one host at a time in a slot of their own, and a host waiting for its turn stays free for anything you do with it
meanwhile, including updating it yourself. With many hosts to update, the automatic updates take longer to get through
the fleet than before, since they no longer run four at a time. The one exception is a host whose SSH sign-in you have
just answered: its update starts as soon as you answer, even while another host is updating, so you are not asked to
sign in again once the other update finishes. The same goes for a host whose sign-in check succeeds without asking you,
for example because you loaded its key into your SSH agent meanwhile. Those updates still leave the four slots alone.
