---
kind: changed
---

When you choose a GitHub token for a host, Git in its new sessions, terminal tabs and checkouts now uses that token for private github.com repositories over HTTPS, and does not need the GitHub CLI for it. It takes the place of your own Git credential helpers for github.com there. Hosts need an update first.

This applies to ordinary SSH hosts, sandboxes and containers. Before, an SSH host used the token for Git only where you had already set the GitHub CLI up as Git's credential helper, and a sandbox or container needed the GitHub CLI installed; the warning about a missing GitHub CLI is gone. Farhelm does not edit Git's configuration files for this. On a sandbox or container that has the GitHub CLI, it still sets that up as Git's credential helper, as before. SSH remotes, GitHub Enterprise and gists are not affected. The token also allows pushing, if its permissions do. An SSH host's Credentials settings now explain what Git does with the token.
