# A goal starting after Codex confirms idle but before settings return loses its meter for the turn

Reviewed commit: fe59296025cdd02aea41d950d072f02d6588104d

## TLDR

When Codex starts new work while Farhelm is finishing reconnect checks, even fresh counts after those checks can leave
the context meter blank for that turn.

## Details

Review codex-16/l6 at fe59296025cdd02aea41d950d072f02d6588104d

In crates/farhelm-supervisor/src/direct_agent/, codex/recovery.rs:500-513,584-590 verifies idle with no active turn and
retains recovery solely for settings. codex.rs:823-848 delivers a subsequent live root turn/started.
codex/input.rs:757-770 treats this new turn as interrupted simply because recovery remains installed. A valid root
settings report ends recovery at codex/recovery.rs:519-535 but leaves that flag set. Even with known settings and no
switch, codex/settings.rs:508-517 and codex.rs:766-773,865-870 then reject fresh usage outside recovery until another
start or reroute. R-AE47K and R-GB1W8 distinguish a new turn with known settings from one whose reroute could have been
missed. Compare codex/tests.rs:2260-2281 with the start ordered immediately after idle, before either report. Track live
starts after verified idle separately from the synthetic history start at codex/recovery.rs:495. Keep rejecting reports
during recovery.

Suggested bucket: other, display omission requiring a particular recovery ordering. Confidence: confirmed by static
source only.

Possible coverage: none
