---
kind: fixed
---

Setting up or updating a Linux host where Farhelm isn't running yet now stops, before Farhelm makes any changes, if the
host has another processor type, home folder or folder for the supervisor's startup file than the one that was checked,
for example because its address now leads to a different machine. Farhelm says that the host no longer matches what was
checked and asks you to try again from the host's menu, as it already stopped for Macs.

Before, it could put files into the wrong folders on that machine or install a program that cannot run there. The check
applies when no supervisor answers on the host. It is not an identity check: another machine with the same processor
type and folders passes, unless the host is reached through Tailscale, where a change of machine is noticed separately.
A host that no longer meets the requirements for setup is refused with that reason. The message now names the commands
in the host's menu, Re-run for a setup and Update for an update, for Macs too.
