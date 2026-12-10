---
kind: added
---

Ordinary SSH hosts can now use your saved credentials from Settings → Credentials: a GitHub token, and a Claude Code
or Codex API endpoint. Farhelm writes them into its own private files on the host, over the connection it already
has, and never edits the agents' own configuration files or your Git configuration there. Replacing a saved token
pushes the new value to connected hosts that use it, and a credential an SSH host uses cannot be deleted. Removing an
SSH host from Farhelm, or uninstalling Farhelm there, leaves the credential files Farhelm delivered on that host until a
Farhelm connects to it again.

Context for curation: this entry covers the helm, supervisor and protocol half (the GUI's Host settings Credentials
section follows in a second PR of the same plan, which updates this fragment). On an SSH host, a GitHub token reaches
agents and shells as `GH_TOKEN` only; unlike environment hosts, Farhelm does not run `gh auth setup-git` there, so a
private HTTPS clone through plain `git` works only if the user's Git is already set up to use `gh`. Adopting a new
identity for a host clears its credential choices; the old machine is left untouched, so it keeps whatever files Farhelm
delivered there, and the next connection to the new install rewrites or removes the files that install holds. After
Take over moves a host's supervisor from another Farhelm to this one, Farhelm sends its saved credentials to that host
again even if nothing changed; on an environment host made from a recipe this includes running the GitHub setup
(`gh auth setup-git`) again, so seeing it run a second time is expected. Take over on this machine's local host
removes the GitHub token and API endpoint files another Farhelm delivered here, so sessions started here afterwards no
longer get them. The supervisor protocol version changes, so hosts must be updated with the helm.
