---
kind: fixed
---

Choosing New container or New sandbox in the launcher and then going back to an existing host brings back the folder you
had, instead of leaving it at `~`.

Before this, a folder typed or picked for a host was lost as soon as a new environment was chosen, and a launch after
going back started in the home directory. Picking a different host on the way back still replaces a folder you had not
typed or picked, as any host change does. When the launcher opened on a new environment (New beside a sandbox or
container session, or Clone of one), going to an existing host now loads that host's usual folder. New with a managed
checkout chosen before the host's recent folders had loaded also gets that folder on going back to Folder.
