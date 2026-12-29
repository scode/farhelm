# Unanswered cleanup calls can prevent stopping a turn while a steer is outstanding

Reviewed commit: 0fcde06d911de46b735b07c786aebe2ddb8c9473

## TLDR

After many rapid conversation clears, Farhelm can refuse to stop current work until an unrelated request finishes.

## Details

Review codex-11/l16 at 0fcde06d911de46b735b07c786aebe2ddb8c9473

Static source at 6551db148 under crates/farhelm-supervisor/src/direct_agent/. codex/open.rs:219-246 permits another idle
clear while previous unsubscribe calls wait. Each answered config and opening releases its slot (codex.rs:1127-1133) but
open.rs:321-327 immediately adds a cleanup call. With 31 such calls a start fits and its acceptance frees the last slot.
A steer takes it at codex/input.rs:494-501. A turn stop then fails at :978-983 via codex.rs:492-494 before an interrupt
is sent. CONTRACT.md:2785-2790 requires an immediate interrupt even with that steer outstanding. The reservations at
:1283-1285 cover child and switch reads only. Compare codex/tests/switch.rs:804-842 at MAX_PENDING - 1 instead of
stopping at MAX_PENDING - 2. Bound outstanding cleanups before admitting a further clear to preserve the two slots.

Suggested bucket: other, exceptional pressure. Confidence: confirmed by source for the driver's supported
outstanding-call state. Requires 31 unanswered cleanups within the 60-second timeout, no observed incidence.

Possible coverage: codex-9/l10 covers a different outcome after cleanup deadlines expire. This refusal occurs before
expiry.
