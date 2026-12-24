# Changing a host's address as its automatic update starts can use up the new address's update

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

You change a host's address while Farhelm is about to update that host by itself. Farhelm rightly drops the update meant
for the old address, but it can count that as a failed attempt at the new one. The host at the new address then keeps
its update badge and is not updated automatically until it reconnects, Farhelm restarts, or you choose Update.

## Details

Bucket: `other`. No wrong host is touched, and the badge and a manual Update remain.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer record `helm-provisioning-6/f5`. Source and contract analysis only, unless the text says
otherwise.

Coverage check when recorded: Close to the FILTER.md filter 'Races a person would have to win inside a sub-second
window': the state clears on the next connection. Not treated as filtered because `retarget` waits for other locks
before writing and its Tailscale path waits for a route guard, so the window is not shown to be about a second or less.
`R-ZXJSR` covers failed attempts, not an update dropped because the address changed.

Location: `crates/farhelm-helm/src/provisioning/automatic.rs:401`

`refused()` (`automatic.rs:401`) says an obsolete route consumes no attempt, but it recognizes only
`ProvisioningRequestError::Busy` and `SshRouteChanged`. After an automatic run is claimed, `launch_claimed_run`
(`crates/farhelm-helm/src/provisioning/service.rs:2867` onward) waits for the host's provisioning lock and rechecks the
row. A changed destination there is `HostStoreError::StaleAttempt` (`service.rs:2895`) and a changed Tailscale mode is
`HostStoreError::SshModeChanged` (`service.rs:2898`). `refused()` treats both as real failures and returns the host's
CURRENT incarnation, which `scan()` stores as attempted (`automatic.rs:287-288`). If the connection to the new address
is already up, its one automatic attempt is spent.

Route, from source: retarget (`crates/farhelm-helm/src/hosts.rs:1155`) takes the provisioning lock (1166), then waits
for other locks before writing. Admission checks only busy and the connection, not that lock, so an automatic run
planned earlier can be claimed in this window and then waits. For a host using Tailscale SSH, retarget keeps the
provisioning lock after the registry change while it retires the old address's shared connections (1209, released at
1237); its own comment says a refresh on the new address can commit meanwhile. So the new connection can be live before
the waiting run gets the lock and is refused.

A Tailscale mode change is less exposed: it parks the connection first, and normally releases the lock before the new
dial has finished. An update resumed after a sign-in is not affected: it counts an attempt only when the incarnation is
still the original one.

Tests: `an_obsolete_route_refusal_leaves_the_replacement_connection_eligible` (`automatic.rs:428`) covers only the
planning-time `SshRouteChanged` refusal. The `StaleAttempt` tests in `crates/farhelm-helm/src/provisioning.rs` cover
setup confirmations.

How to verify: hold the provisioning lock, let the scan claim a run, change the destination, wait for the new
connection, release the lock, and check that the next scan plans the host.

Fix: treat these two errors as an obsolete route in `refused()`, or record the original incarnation rather than the
current one.

Confidence: confirmed from source for the error handling. The timing is possible from the lock order, not observed.

Possible cover: none known. R-ZXJSR covers failed attempts, not an update dropped because the address changed.
