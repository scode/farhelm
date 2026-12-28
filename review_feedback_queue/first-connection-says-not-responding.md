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

## Review through 4ef2ac63

Reviewed commit: 4ef2ac63c64b516487d49fa5fc4c1cd44dff5372

The unavailable card says a host isn’t responding after it has already answered

### Source from `host-status/l3`

Change under review: 9d10aa893ed53a312162ec4014edeb2922a392d6

Location: `crates/gui/farhelm-gui/src/session_pane/unavailable.rs:323`

The older message also called a connecting host unresponsive. #6426 retains that claim in both new branches at 323-331.
Follow an active reconnect with a cached session through crates/farhelm-helm/src/manager.rs:6639 and 5977-6010. After a
successful hello, the helm publishes Connecting/SettingUp while waiting for local identity storage.
crates/gui/farhelm-gui/src/hosts/identity/phase.rs:487,693-705 supplies ‘finishing connection setup’ and no remedy. The
pane (session_pane.rs:1172-1184) therefore says the host isn’t responding alongside that evidence. Use neutral
connecting text for pending stages, preserving the sign-in remedy. Check a cached row during SettingUp against R-08DR0.

Suggested bucket: other, diagnostic or test accuracy only. Confidence: confirmed by source, no execution.

possible_cover: none

proposed_drop: none
