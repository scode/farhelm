---
kind: fixed
---

Removing a GitHub token or API endpoint token from a host now also removes copies that an interrupted delivery left in
Farhelm's folder there. After you update, Farhelm checks each sandbox and container once, at its next connection, and
removes credentials that should already have been gone.

Context: the check does not wake a suspended sandbox. Where a GitHub token is chosen, `gh`'s Git setup runs once more on
that sandbox or container, which replaces a github.com credential helper set there by hand since. Ordinary SSH hosts are
not part of the check: a leftover copy there goes with the next delivery or removal of that credential.
