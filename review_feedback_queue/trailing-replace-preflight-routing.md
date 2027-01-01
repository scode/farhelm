# Sweep owns the agent-specific preflight but misses the Replace approval rule in spec routing

Reviewed commit: e2c74cb5a8012de460df0bde3741bde9638853b7

## TLDR

A change to how the supervisor checks the original session can miss the requirement to refuse before launching a second
program.

## Details

Extended with a routing check. scripts/spec-for crates/farhelm-supervisor/src/service/session_hosts.rs lists neither
agent-cli-core nor R-2TJWS. crates/farhelm-supervisor/src/service/sweep/CONTRACT.md:4-5,18,28 owns session_hosts.rs and
teardown.rs. service/session_hosts.rs:664-682 decides whether an agent replacement may create with a recorded starter,
and teardown.rs:560-564 distinguishes this check from deletion. Both affect how the host checks the original before
creating (CONTRACT/agent-cli-core.md:89-93,522-526). Pin R-2TJWS in implements_rules for sweep, which already cites it
at line 640. Compare the isolated path listing afterwards.

Suggested bucket: other, review routing omission only. Confidence: confirmed from source and isolated spec listing.

Possible cover: sessions-lifecycle is declared but does not include the agent card rule.

Introduced in 1d8675a35d69552f025fb7a545b798d2423f1c06 (activated by 225ab31000b74494938d419b7c2ada867d1b1373).

Trailing review relay/f1.
