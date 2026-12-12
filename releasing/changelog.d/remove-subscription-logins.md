---
kind: breaking
---

Farhelm no longer stores Claude Code or Codex subscription logins or sends them to your hosts, Tensorlake sandboxes and containers. Settings → Credentials now holds only GitHub tokens and API endpoint tokens, and each agent in a recipe uses None or API endpoint. Upgrading removes saved logins and switches the recipes that used them to None, so you now sign in to Claude Code or Codex yourself on those hosts, or set the recipe to an API endpoint, which can still reach a proxy or load balancer on your side through the recipe's tunnels.

Upgrading leaves built snapshots alone. When a host made from a recipe next connects, Farhelm refreshes the credentials for new sessions to remove any old Claude Code subscription token, even one it never recorded sending. If Farhelm cannot read either agent's selected token, removal waits for the next successful connection. Running agents keep their credentials until restarted.

Farhelm cleans up Claude Code's own settings only where it recorded writing them. If cleanup fails, the host shows a warning and Farhelm retries on reconnect or when you replace a token the host uses. A Codex login file (`~/.codex/auth.json`) already on a host stays there until you sign out in Codex on that host. API endpoints and their tokens, GitHub tokens, the Tensorlake API key and recipe tunnels are unchanged. The docs' Tensorlake sandboxes page carries the same upgrade note.

The maintainer made this change for terms-of-service reasons. This fragment covers the whole change: the Settings and recipe editor half and the follow-up that removes the logins from the helm, upgrades its database and stops sending them to hosts.

The plan `remove-oauth-credential-shipping` carries a settled release note, which is the maintainer's own wording and should be used as the highlight in preference to this draft: "**Farhelm no longer stores or sends Claude Code or Codex subscription logins to remote environments.** Saved subscription logins are removed on upgrade and recipes using them switch to None; API endpoints, GitHub tokens, and recipe port forwarding stay as before, and any Codex login file already on a host remains until you sign out in Codex. The motivation for this change is to not take on any risk on behalf of the users with respect to the terms of service. Automatic tunneling is still supported, so if you are using an API endpoint or a load balancer, you can continue to get that set up automatically by Farhelm by configuring the appropriate ports."
