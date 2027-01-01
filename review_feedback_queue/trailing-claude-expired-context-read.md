# An expired Claude context read still reaches the SDK after adoption and can crowd out a fresh reading

Reviewed commit: e9b79ca5e284d8880dfbdfe1931ed02140f3a76e

## TLDR

After an update, Farhelm can ask Claude for a count it already discarded. If that call stalls, later compactions can
lose their readings too.

## Details

Review report compact-5/l10 on 222250701cfb01d2749c0bd1c4d8a216b4614408

Under crates/farhelm-supervisor/src/direct_agent/, CONTRACT.md:1591-1594 (R-650Q4) requires invalidating undispatched
requests when authority expires. R-KJKNC at :3609-3615 bounds the wait and isolates failed samples. Follow a summary
staged by claude/compact.rs:575-588 and saved by runtime.rs:7678-7685 before the host takes it. On adoption with no
unread output and its five seconds elapsed, claude/runtime.rs:453-455 accepts the saved Protocol intent and
runtime.rs:3432-3434 returns it to the unsent queue. Even when expiry runs before flush at runtime.rs:7402-7413,
claude/compact.rs:535-542 clears only the read and usage. runtime.rs:1164-1173,2990-3012 removes only finished Compact
writes. The stale summary is reassigned and sent at :7678-7710. claude-v2.mjs:603-628 holds the one SDK slot until the
promise resolves, even after its timer fires. A second request can thus time out without an SDK call. Drop only provably
local obsolete reads by identity and reassign the suffix before checkpointing. Preserve host-owned writes. Revision
after checking the general resend rule and claude/mod.rs:220-244. Ordinary read expiry does not withdraw unsent work,
unlike Clear timeout. Distinct from a deadline hidden by unread output or crossed during checkpoint.

Suggested bucket: other, extra passive work and a potentially missing estimate. Confidence: confirmed by source for
dispatch after expiry. Further missed readings depend on duration of the stale call.

Possible cover: R-650Q4 at CONTRACT.md:1617-1623 says “One the host never accepted is sent again.” This explains
reconciliation before expiry, but leaves the specific requirement at :1592 to invalidate expired requests. Clarify the
distinction for optional reads. compact-2/l2 and adapter-1/l8 concern other writes before deadline settlement. Neither
addresses a read sent after settlement.

Proposed drop: none
