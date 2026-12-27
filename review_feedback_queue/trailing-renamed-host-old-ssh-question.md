# A pending automatic Update prompt can still show the old SSH question under the newly saved host name

Reviewed commit: 6489c61d1b886eefeaece9c8a224f996b2843aca

## TLDR

After repairing an address, users can be asked to answer the old connection's question under the new name, even with a
new connection already asking.

## Details

Source and contract review through `a0074f6bfa0191327f5153bc9e35a56e26375e58`. Check the location there as well as at
the cited change. The line numbers can differ.

Reviewer record `host-1/l21` at `crates/farhelm-helm/src/hosts.rs:1399–1451`.

Commit `6489c61d1b886eefeaece9c8a224f996b2843aca` (extends the existing unreferenced retarget behavior to referenced
hosts).

Source only. In crates/farhelm-helm/src/, provisioning/automatic.rs:195–217,261–276 records the pending setup and can
then wait planning a different host. The next scan drops the obsolete incarnation (automatic.rs:119–123,
setup_sign_in.rs:253–258), but the listener at automatic.rs:66–80 awaits the current scan first. Compare
provisioning/tests/automatic_sign_in.rs:441 and 1366. hosts.rs:1399–1451 changes the address and manager.rs:2323–2343
advances incarnation without retiring the auto-only question, unlike mode edits at hosts.rs:1533. Once settings closes,
crates/gui/farhelm-gui/src/sign_in.rs:66–78,484–490,579–599 prefers the old Setup question by host ID and titles it with
the current display name, which on an unaliased host is the new destination. The stored-route prompt has no new_address.
Additional admission checks confirm this ordering. Pending returns through service.rs:2034–2059 and releases the
planning guards. The waiter in provisioning/setup_sign_in.rs:492–526 retains a route read guard, which conflicts with
the mode change at hosts.rs:1528, not the address write. An already open editor checks its own sign-in and GUI operation
at hosts/settings.rs:1056–1100 and hosts/settings/new_address.rs:69–71. There is no installation run yet
(hosts/offers.rs:583–584,620). Trace a held fleet scan with the address check using a separate ready setup connection.
Retire obsolete automatic checks at commit and fence late activation, or show each question’s original destination until
it retires.

Suggested bucket: other. Temporary misleading prompt and delayed access to a fresh question, no separate machine or loss
established.

Confidence: confirmed by source for this ordering.

Possible cover: R-ZEAR5 tracks automatic eligibility by incarnation. R-MXNY1 allows pending work to follow the entry,
but the prompt stays on the old connection.

Proposed drop: none
