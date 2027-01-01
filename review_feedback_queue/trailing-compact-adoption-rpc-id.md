# An inherited Compact write can lose its saved RPC identity before the next checkpoint

Reviewed commit: e9b79ca5e284d8880dfbdfe1931ed02140f3a76e

## TLDR

If another turn starts before an inherited Compact write settles, a second supervisor takeover may fail to reopen the
chat.

## Details

Review report compact-4/l4 on 9c64ae4ae46eb0f29201e6f0fb80e9ca4f900424

All paths relative to crates/farhelm-supervisor/src/direct_agent/. runtime.rs:3413-3454 keeps an inherited write until
an Info poll (:3475-3496, :7446-7496). The agent host only acknowledges the sending connection
(crates/agent-host/src/host.rs:773-785). If Codex finishes before that poll and another turn begins,
codex/input.rs:526,567-569 clears the operation including rpc/start (codex/compact.rs:130-134). Only another Compact
checks the remaining intent at runtime.rs:2265-2271. A prompt makes the save urgent (:2468-2483), and flush checkpoints
before checking the input slot (:7677-7691). checkpoint_body (:3928-3968) retains the old write but
validate_compact_write (codex/compact.rs:625-658) refuses it without rpc. Trace a prompt after rapid refusal as the
shortest path. Keep write correlation separately until settlement, or settle inherited input before dropping the
identity. A subsequent healthy checkpoint can repair this before another adoption.

Synthesis clarification: runtime.rs:265,7387,7490-7496 polls every 250 ms. The first tick can occur immediately. The
premise is a poll still reporting the inherited write unwritten, followed by a rapid response and new turn before the
next poll. A fresh prompt or autonomous start clears the RPC while its old intent can still be recorded. A second
Compact is refused, a Clear needs a new outbound exchange behind the old write, and Restart starts a new host. None is
needed for the described route. R-XJFA6 at CONTRACT/durability-and-upgrades.md:365-385 does not list unreadable agent
checkpoints as an accepted result.

Suggested bucket: high, could make a live session unavailable on another disconnect. No established loss of the
underlying conversation or process

Confidence: likely, depends on output and the next turn beating the inherited input poll and another adoption before
replacement of that checkpoint

Possible cover: R-AE47K, R-650Q4. Writing the inconsistent checkpoint needs only one takeover.

Proposed drop: none
