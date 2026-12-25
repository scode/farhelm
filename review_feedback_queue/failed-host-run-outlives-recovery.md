# A host that works again keeps showing its earlier setup or update as failed

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

The last step of a setup or update only waits for the host to connect. If the host takes a little longer than 30
seconds, or a second sign-in question expires while the user is away, the run is marked failed although everything was
installed. The host then connects and its sessions work, but its row stays open with a red 'Failed' and advice to run it
again. The user distrusts a good host or repeats a whole upload and restart for nothing.

## Details

`attach_supervisor` (`crates/farhelm-helm/src/provisioning/service.rs:4067-4157`) fails the run when the wait ends or a
sign-in is needed. Only `resolve_failed_add_discovery` (about 3775) ever turns a failed run into a completed one; it
handles setups only and runs only when the user probes again. A host that connects changes nothing.

In the app, `disclosed()` (`crates/gui/farhelm-gui/src/hosts.rs:477-490`) keeps the row open for any failed run,
whatever the host's state, and `offers()` keeps offering Re-run. The attention mark is cleared by opening Hosts, so this
concerns the row.

Verify: let an attach step time out in a test and connect the host afterwards. Fix: when only the connect step failed
and the host later connects with the installed version, complete the step and the run. Or stop opening the row for it.

Suggested bucket: `other`, because the host works and nothing is lost, but the message is untrue and can cost a needless
repeat.

Confidence: Confirmed from source. How often a host connects just after the wait ends is not established.

Possible cover: R-7RRYK requires a failure to open the row. R-8TFXG and R-SWJ9D cover the attention mark and an expired
question. None accepts a failure that outlasts the recovery.

From the whole-product user-experience review at the reviewed commit. Source reading only; nothing was built or run. The
code on the main branch of 2026-12-24 still behaves this way.
