# A session on a host still making its first connection says the host isn't responding

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

A user starts Farhelm with a remote session open. While the first SSH connection is being made, a card over the session
says that the host isn't responding. Nothing has failed yet, and the small print on the same card says that the first
attempt is under way. A healthy host looks broken at every start, for as long as the connection takes.

## Details

Bucket: `other`. It clears by itself when the connection succeeds.

Every row of a host that is not connected is stale (`crates/farhelm-helm/src/aggregate.rs:220`), so the unavailable card
shows from the start. `notice` in `crates/gui/farhelm-gui/src/session_pane/unavailable.rs` (lines 298-311) uses one
fallback sentence, "isn't responding", for every host state without a remedy, and `phase::remedy`
(`crates/gui/farhelm-gui/src/hosts/identity/phase.rs`, line 690) returns none for both a connecting and an unreachable
host. The evidence line below it reads "Attempt 1: connecting to the host…". One attempt may run for 20 seconds
(`CONNECT_ATTEMPT_TIMEOUT`, `crates/farhelm-helm/src/manager.rs`, line 205).

The queued item `unavailable-card-claims-session-running.md` and its plan (`plans/queue/host-settings-keep-edits.md`, PR
8) replace the second half of the sentence, but keep "isn't responding" for connecting hosts, so this remains after that
plan lands. R-08DR0 asks the card to name the cause and does not accept a wrong one.

A fix: for a connecting host with no failed attempt, say "Connecting to build-box…", and keep "isn't responding" for
after a failure. A card test can feed a connecting host on attempt 1 with no error and check the explanation;
`unavailable_tests.rs` feeds attempt 3 and checks only the small line. Confidence: confirmed from source; how long the
card is normally visible was not measured.

This came from the whole-product user-experience review. It was read from source and not reproduced.
