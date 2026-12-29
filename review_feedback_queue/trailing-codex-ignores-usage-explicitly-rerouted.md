# Codex ignores usage from an explicitly rerouted turn while checking the thread’s default model

Reviewed commit: fe59296025cdd02aea41d950d072f02d6588104d

## TLDR

A turn can show its actual model but no context reading if Codex reports usage before answering a separate settings
check. If that is its last report the meter stays blank.

## Details

Review codex-16/l7 at fe59296025cdd02aea41d950d072f02d6588104d

Under crates/farhelm-supervisor/src/direct_agent/, follow codex/tests/switch.rs:674-692 up to the live voice reroute on
the accepted root turn, with a valid matching usage report before the successful text reply. CONTRACT.md:1836-1837
distinguishes thread defaults from the effective turn model. codex/settings.rs:488-495,885-890 treats voice as current
and :533-539 keeps that override across the read. Yet :508-517 requires Sent::keeps (:151-162), impossible for a change
of model even after the turn explicitly reroutes. codex.rs:766-773,861-870 thus discards fresh usage despite R-GB1W8 at
CONTRACT.md:2059-2070. Let an explicit known live turn override satisfy model attribution during an outstanding defaults
check, keeping root, gap and turn guards and without settling the switch. This concerns an accepted turn before the
answer, independent of failed checks with an Unknown display.

Suggested bucket: other, narrow timing-dependent display omission. Confidence: confirmed from static source only.

Possible coverage: R-A6JEC requires Unknown for an unverified attempt after failure, distinct from this outstanding
check.
