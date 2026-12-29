# A backward clock step can give a newer shell the recovered older shell’s number

Reviewed commit: 909ed533fc9f5cf34922c42899b84fec7b505de0

## TLDR

After a supervisor restart with a temporarily unavailable shell and a backward clock adjustment, a newly opened tab can
keep the original tab’s name when the older shell returns.

## Details

Review terminal-6/l1 at 909ed533fc9f5cf34922c42899b84fec7b505de0

Source only. In crates/farhelm-supervisor/src/service/core/host_tabs.rs:263-267 a placeholder loses both number and
stamp. Consider a lone surviving Terminal 2 after Terminal 1 closed. Its fallback is 1. At :419-432 and :510-530 the new
shell gets 2, but :440-451 ignores the unknown stamp, so the new shell can be stamped earlier than the original. The
agent can be healthy independently (crates/farhelm-supervisor/src/service/core.rs:16750-16834). When recovery learns the
original stamp and number (:294-298, :2152-2177), :314-329 sorts the new shell first.
crates/farhelm-proto/src/lib.rs:2666-2676 lets that shell retain 2 and demotes the older shell to 3. Verify by tracing
the order with an older stamp greater than the current clock. Preserve a creation order or high-water mark independent
of readable tags through restart, or explicitly settle this exception in the contract. The clock ordering limitation
predates this change, but deciding number ownership by that order is new. Synthesis confirms the production route. In
crates/farhelm-supervisor/src/service/core/host_tabs.rs:2095-2102 a temporarily unavailable host becomes that
placeholder. :1725-1749, :1789-1795 and :1819-1860 recover and publish it under the lifecycle claim.
crates/farhelm-supervisor/src/hosts/tag.rs:138-144 uses wall time. The test at host_tabs.rs:2667-2674 explicitly
excludes the unknown stamp and never brings its tag back. The recovery test at core/tests/host_terminals.rs:4930-4963
has no intervening open. Neither detects inversion. The fix must keep working when the older tag is temporarily
unavailable, including across a second supervisor restart.

Suggested bucket: other. Rare incorrect label and order, requests use IDs. Confidence: confirmed by source.

Possible coverage: Discovery 2 cross-check expands required regression coverage. Merge terminal-7/l8 as the same
placeholder case. Keep launch-10/l9 alongside this under one ordering fix. In that path there is no placeholder to
reserve even a fallback number. The interval at
crates/farhelm-supervisor/src/service/core/tests/host_terminals.rs:10375-10382 permits a new Terminal 1 before
core.rs:8991-9029 merges the original Terminal 1. Checking only existing placeholders misses that path, while refreshing
a repaired directory alone still leaves this case at host_tabs.rs:2095-2102. CONTRACT/terminal-tabs.md R-PEVNX accepts
duplicate issuance but says “The older tab then keeps it”. R-BWNEN explicitly requires newer stamps.

### Related report from launch-10/l9

If the host clock moves back and a shell opens after the launch folder is repaired but before recovery, the older shell
can return behind the newer one and lose its Terminal 1 label.

Review launch-10/l9 at cc4ae54be523ddc1042e005014d751985e7ee75b newly merges previously unlisted shells into sessions
with fresh opens. The timestamp allocator predates this change.

Static source. Under crates/farhelm-supervisor/src/service, core/tests/host_terminals.rs:10375–10385 documents and
exercises a new open during that interval. With a single earlier numbered tab missing from the cell,
core/host_tabs.rs:510–531 allocates number 1 and stamps from the cell alone at 440–452 using wall time
(../hosts/tag.rs:138–144). After a backwards adjustment, that stamp can precede the older shell's. core.rs:8991–9029
appends recovered hosts without reconciling the chronology. core/host_tabs.rs:314–330 sorts by stamp and
crates/farhelm-proto/src/lib.rs:2666–2675 awards a duplicate to the first listed, displayed by
crates/gui/farhelm-gui/src/terminal/set.rs:2067. Compare the future stamp test at host_tabs.rs:2657–2675 with an
initially empty cell and subsequent recovery. R-BWNEN explicitly requires a strictly later stamp to survive clock
reversal. Establish a durable per-session high-water mark or refresh missing tab metadata before allocating a new stamp.

Suggested bucket: other, rare order and label error, no wrong-target action established. Confidence: confirmed by source
given clock reversal and a new open before retry.

Possible coverage: Reconciled with terminal-6/l1 after reading its distinct path. Combine under the same ordering fix,
retaining both cases. There a listed placeholder reserves fallback 1 but no creation stamp
(host_tabs.rs:263–267,419–451), so a newly assigned 2 collides with the original 2 when individual re-adoption restores
the tag (:1725–1749). Here the old tab is entirely absent, so no fallback is reserved, and directory recovery brings
back the original 1. Refreshing only the directory cannot address a still unreadable tag. A durable ordering fix must
survive both paths and another supervisor restart. l3 and R-PEVNX accept duplicate allocation but require the older
shell to keep its number (CONTRACT/terminal-tabs.md:167–168). This is a distinct inversion of that fallback. R-DCCV6
includes launch-folder repair.

### Related report from terminal-7/l8

After restart and a backward clock adjustment, the newer terminal can keep the name that the older one was promised
back.

Review terminal-7/l8 at 909ed533fc9f5cf34922c42899b84fec7b505de0

Compare CONTRACT/terminal-tabs.md:163-169 with
crates/farhelm-supervisor/src/service/core/host_tabs.rs:267,316,419-452,510-527. If only Terminal 2 remains and its tag
is temporarily unavailable after supervisor restart, it displays 1. The next opening can take 2 and a stamp earlier than
the unknown original because MAX is excluded. Recovering the old tag (:1348-1361,1854,2152-2177) restores its later
stamp. The list sorts the newer shell first and crates/farhelm-proto/src/lib.rs:2666-2677 reserves 2 for it. Check the
two cases tested separately at host_tabs.rs:2640 and :2667 together through readoption. Preserve a durable creation
sequence independent of wall time or qualify the guarantee if that order cannot be recovered.

Suggested bucket: other. Confidence: confirmed by source. Late Close replies retain the tab ID, see c2.

Possible coverage: Terminal-6 l1. R-PEVNX accepts duplicates but specifies which tab wins.
