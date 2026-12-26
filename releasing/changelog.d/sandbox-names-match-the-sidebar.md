---
kind: fixed
---

The quick switcher, the line that says Farhelm is waiting for a Restart or Replace, and the Rename dialog now call a
session's own sandbox or container by the name the sidebar shows, such as "dev sandbox". They used its alias, or a name
Farhelm generated. Typing "dev sandbox" in the quick switcher now finds the session. The alias, or the generated name if
it has no alias, still finds it too, but the row then doesn't mark what matched.

A sandbox or container you gave an alias shows its recipe's label in these three places instead of the alias, as it
already does in the sidebar.
