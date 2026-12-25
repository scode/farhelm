# Container hosts: automatic start, address, uninstall and Forget

Several pages about containers and hosts describe the old behavior.

- The automatic start of a stopped container no longer waits for Farhelm to be connected on its container host. It needs
  only that host's Podman to answer (R-3B3G0, `CONTRACT/environments-containers.md`). `containerized-sessions.md` says
  "when your helm reconnects to the container host", and `what-survives-what.md` says "when its host is connected".
- Uninstall refuses while containers or recipe images are on the host, before it changes anything there (R-X4H7J,
  `CONTRACT/hosts-provisioning.md`). `manage-hosts.mdx` and `uninstall.md` list only sessions as a reason.
- The address of such a host can now change, but only to one that reaches the same machine and account. Its Tailscale
  setting still can't (R-S6JK2). `containerized-sessions.md` says the host can't be retargeted.
- **Forget this host** appears only after Remove was refused and a fresh check could not confirm the machine, so nobody
  finds it by looking through the menus. The machine may only be switched off. Its containers and the credentials in
  them stay there (R-S6JK2, R-42X20).
- Settings → Containers says "Not checked" for hosts the leftover list did not ask. On a Mac that always includes the
  Mac itself, so "None found" does not appear there (R-DNXMR).
