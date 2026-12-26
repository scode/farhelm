---
kind: fixed
---

When you replace or remove a GitHub or API endpoint token, Farhelm also removes temporary copies left by an interrupted
delivery. If Farhelm can't confirm they're gone, it warns you and tries again on reconnect.

After you update, Farhelm checks each sandbox and container once, at its next connection, and removes credentials that
should already have been gone.

Context: the check does not wake a suspended sandbox. Where a GitHub token is chosen, `gh`'s Git setup runs once more on
that sandbox or container, which replaces a github.com credential helper set there by hand since. Ordinary SSH hosts are
not part of the check: a leftover copy there goes with the next delivery or removal of that credential. On sandboxes
and containers, a new token is in place even if cleanup fails, but GitHub CLI setup waits for cleanup to succeed.
