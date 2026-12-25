# Permission requests about steps that had ended

An Antigravity (Farhelm) permission request about a step that Farhelm itself marked cancelled, because the agent had
finished its answer or output was lost, is now refused with a warning instead of shown. After Farhelm restarts, or
briefly loses its connection to the agent, that goes for every remembered step that had ended. A request that was
already waiting can be withdrawn that way too, if the connection was lost before Farhelm saved it.

Pages that say a waiting approval survives a restart stay true in ordinary use but leave this out:
`agents/antigravity.md` and `how-it-works/what-survives-what.md`. See R-2G0T3 in
`crates/farhelm-supervisor/src/direct_agent/CONTRACT.md`.
