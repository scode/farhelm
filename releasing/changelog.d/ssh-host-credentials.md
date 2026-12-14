---
kind: added
---

SSH hosts can now use the GitHub token and Claude Code or Codex API endpoints saved in Settings → Credentials: choose
them in the host's settings, under Credentials. Farhelm sends them to the host over its existing connection, and
replacing a saved token updates the hosts that use it; the agents' own configuration and your Git configuration there
are left alone.

Context for curation: Settings → Credentials now names the SSH hosts that use each credential, and a credential an
SSH host uses cannot be deleted. If delivery fails, the host shows Credentials not delivered in its details and the
attention list. Removing an SSH host from Farhelm, or uninstalling Farhelm there, leaves the credential files Farhelm
delivered on that host until a Farhelm connects to it again. On an SSH host, a GitHub token reaches agents and shells
as `GH_TOKEN` only; unlike environment hosts, Farhelm does not run `gh auth setup-git` there, so a private HTTPS clone
through plain `git` works only if the user's Git is already set up to use `gh`. Adopting a new identity for a host
clears its credential choices. A save still in progress for the old installation cannot restore them. The old machine
keeps whatever files Farhelm delivered there. The next connection to the new install rewrites or removes the files that
install holds. After Take over, Farhelm sends its saved credentials to that host again even if nothing changed.
On a host made from a recipe this includes running the GitHub setup (`gh auth setup-git`) again. Take over on this
machine's local host tries to remove the GitHub token and API endpoint files another Farhelm delivered here. If
cleanup fails, Farhelm retries on reconnect while the helm keeps running. SSH and recipe hosts show a warning until
delivery succeeds. On the local host, failures appear only in the helm log. The supervisor protocol version changes,
so hosts must be updated with the helm.

Farhelm waits for the disk to sync before confirming a change to an SSH host's credential choices. On a Mac, a
sudden loss of power can still undo a change held in the drive's cache.

Host settings says the credentials were sent only when Farhelm can confirm delivery of the choices you saved.
If the host reconnects during the save, you may see that delivery is unconfirmed even though the host is connected.
Save credentials works even when the list of saved credentials could not be read, so you can still switch an agent
to None or change a base URL; only the credential pickers wait for the list.
