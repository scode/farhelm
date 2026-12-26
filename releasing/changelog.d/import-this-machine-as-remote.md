---
kind: fixed
---

Importing a configuration that lists the machine you're importing on as a remote SSH host no longer keeps that host's
permissions, credential choices and outbound tunnels. Container templates that use that host are disabled until you pick
a host again.

Farhelm can't tie the imported host to a particular machine, so those permissions, credential choices and tunnels could
have gone to a different machine at the same address. If that host should be a different machine, correct its address,
connect, and then set them again in Host settings.

This typically happens when you move to a machine that the old one already had under Hosts. The host itself is still
imported, and the import question counts only the tunnels that will be imported. Tunnels on SSH hosts are new since the
last stable release (`ssh-host-outbound-tunnels.md`); the permissions and credential choices are not. (Plan
`import-colliding-ssh-host-clear-trust`, which expected no release note. This entry is here because it changes what an
import keeps.)
