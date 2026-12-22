---
kind: fixed
---

Pressing Space on a switch in Settings no longer saves the opposite of what you meant when the switch changes at the
same moment. Before, a badly timed press could turn session confirmations back off, let Farhelm create billed Tensorlake
sandboxes without asking again, or close every open tunnel.

The switch has to change under the user for this to happen: a save the helm refuses or answers just then, or a change
made by an agent or the command line. The press is now ignored until the new value is on screen. The agents' folder
trust and hook setup switches already worked this way. This adds every other switch on the shared preferences, the
cached checkout switch, the tunnel switch and "Create Tensorlake sandboxes without asking". The plan
(`settings-consent-switches-presentation`) expected no release note; this entry is here because users can meet the bug.
