---
kind: fixed
---

A host waiting at **Sign-in needed** stays there when a change to its Tailscale setting fails, instead of being tried
again at once and asking you to sign in although nothing about the host changed. Pressing **Sign in**, or a settings
change that does go through, tries it again as before.

Context for curation: the Tailscale toggle is the case that was found. A destination edit also takes the host over
briefly but changes its connection settings, which ends the wait anyway, and suspend, resume and Tensorlake setup apply
only to sandbox and container hosts, which never ask to sign in; removing a host takes it over only for those kinds
too. With the unreleased "Sign-in needed kept across a restart" entry (`sign-in-needed-across-restart.md`) the failed
toggle also used to lose the remembered wait, so a later helm restart tried the host again; the curator may fold that
half into that entry.
