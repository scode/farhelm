# Git on a host uses the GitHub token chosen for it

A GitHub token chosen for a host now answers Git's HTTPS logins for github.com in the sessions, terminal tabs and checkouts Farhelm starts there, on SSH hosts, sandboxes and containers alike, with or without the GitHub CLI.

"Manage hosts" still says that private HTTPS clones use `GH_TOKEN` only when the host's Git is already configured to use `gh`. That is no longer true. Its other statement, that Farhelm never edits Git configuration or runs `gh auth setup-git` on an SSH host, still is. "Start a session" credits a configured token to sandboxes and containers only, and "Tensorlake sandboxes" credits `gh`'s credential helper alone; the token works without it now.

What a user can trip over: for github.com the token replaces their own credential helpers, so a token with narrower access than their usual login can make a repository fail that worked before. A login that Git uses without a helper (in the remote's URL or `~/.netrc`) still comes first. A host must be updated before it connects again; until then it shows **Needs update**.

Rules: R-AJ5AV, R-2DMB9, R-3241S and R-JEW0T in `CONTRACT/environments-credentials.md`. Pages: `using/manage-hosts.mdx`, `using/start-a-session.mdx`, `using/tensorlake-sandboxes.md`.
