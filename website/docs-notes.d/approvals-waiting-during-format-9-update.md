# Approvals that wait during one particular update

The update that brings saved format 9 for Antigravity (Farhelm) sessions takes Allow away, once, from permission
requests that were already waiting: each keeps waiting, but shows only its title and can only be refused, with a warning.
A request about a step that was running then is cancelled until the agent reports the whole step again. Later updates
don't do this.

Pages that say a waiting approval survives a restart or update stay true but leave this out: `agents/antigravity.md` and
`how-it-works/what-survives-what.md`. See R-AE47K and R-2G0T3 in
`crates/farhelm-supervisor/src/direct_agent/CONTRACT.md`, and `releasing/changelog.d/older-session-lost-output.md`.
