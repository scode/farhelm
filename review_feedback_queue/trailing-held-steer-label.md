# The GUI rule prescribes a turn-end label for queued steers that must join the open turn

Reviewed commit: e2c74cb5a8012de460df0bde3741bde9638853b7

## TLDR

Following the display rule literally would tell users that a message waits for the next turn even though it can only
reach the current one.

## Details

R-F20D9 at crates/gui/farhelm-gui/src/direct_agent/CONTRACT.md:878-889 calls a held prompt queued and says a queued one
gets the turn-end line. CONTRACT/direct-agents.md:370-373,948-950 also promises a reason. But a second steer waiting on
the previous answer under CONTRACT/harness-codex.md:282-286 is held, cannot start a new turn and has no host reason
(crates/farhelm-supervisor/src/direct_agent/codex/input.rs:311, crates/gui/farhelm-gui/src/direct_agent/waits.rs:69-73).
tests/stopping.rs:991 specifically rejects the turn-end interpretation. Qualify the summaries and details to restrict
the turn-end label to next-turn entries and specify the no-reason interval before acceptance, retaining permission
precedence. Source only.

Suggested bucket: other, contract disagreement. Confidence: confirmed.

Possible cover: R-F20D9 says to use host reasons but does not qualify the queued instruction.

Introduced in 6ded7d91cbb569d51e213fc00649b588702678db.

Trailing review waiting/l9.
