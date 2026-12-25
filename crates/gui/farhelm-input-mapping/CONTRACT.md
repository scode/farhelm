+++
summary = "Native key, text and pointer events mapped to the supervisor's grid input messages without gpui; Alt-click cursor moves; checked against the supervisor's real encoder."
depends = ["crates/farhelm-proto/src/grid","crates/farhelm-supervisor","crates/farhelm-terminal-emulator","crates/gui/farhelm-grid-model"]
implements = ["terminal-core"]
implements_rules = ["R-Y35VV","R-VW7J4"]
+++

# Input mapping: contract

What the GPUI terminal may rely on when it turns native key, text and pointer events into the supervisor's grid input
messages. No obligation of the old specs was assigned here: the crate's calling contract and its bounded-coverage note
are in its `README.md` and `fixtures/README.md` for now (a known follow-up, not a complete contract). The dependencies
on the supervisor and the terminal emulator are dev-dependencies: the tests read the supervisor's byte fixtures in place
and check mapped events against its encoder.

## Summary

No rules yet.
