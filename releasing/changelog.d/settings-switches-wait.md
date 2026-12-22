---
kind: fixed
---

Pressing Space on a switch in Settings no longer saves the opposite of what you meant when the switch changes at the
same moment. Before, a badly timed press could turn session confirmations back off, let Farhelm create billed Tensorlake
sandboxes without asking again, or close every open tunnel. The same goes for the switches in a host's own settings, where
it could let agents start YOLO sessions on that host without asking.

The switch has to change under the user for this to happen: a save the helm refuses or answers just then, or a change
made elsewhere: by an agent or the command line for a switch in Settings, or by **Always allow** on an approval card for
a host's permission. The press is now ignored until the new value is on screen. The agents' folder
trust and hook setup switches already worked this way. This adds every other switch on the shared preferences, the
cached checkout switch, the tunnel switch, "Create Tensorlake sandboxes without asking", and a host's five permission
switches and its Tailscale switch. The app's own automatic update switch still has the fault. The plans
(`settings-consent-switches-presentation` and `act-on-shown-frame`) expected no release note; this entry is here because
users can meet the bug.
