# The startup queue test requires dispatch to depend on a marker documented as presentation only

Reviewed commit: 9b2ddc5f806ac2aa203bef3df570abd5d210a0cf

## TLDR

The startup test requires a marker to control prompt delivery even though its documentation limits it to display.

## Details

Recorded in `other`. From the trailing review through `f677bd92` (run `f187755b-4a23-460b-8dec-d25b17040ee8`, Codex
`gpt-6.3-astra`, high effort). Source and contract analysis only.

Reviewer `ready/r32`, log line 88, reviewed `9b2ddc5f806ac2aa203bef3df570abd5d210a0cf`.

Location — `crates/gui/farhelm-gui/src/direct_agent/tests.rs:5540-5580`

TLDR The new reconnect test and the shared stream instructions tell maintainers different things about when the app can
send waiting prompts.

Details: crates/gui/farhelm-gui/src/direct_agent/tests.rs:5540-5580 explicitly requires no send after the Ready snapshot
until catch-up ends, then dispatch of the first prompt on replay_complete. view.rs:1008-1024,1314-1323 gates the queue
on live. Tip f677bd92fbe8e8a2e05117c293808c31e9ce5f61 view.rs:1044-1059,1210-1228,1369-1377,1416-1438 still uses that
transition.

R-89Q4W GUI INTERNALS.md:12-15 requires a live attachment, and R-48NJ4 GUI CONTRACT.md:131-138 at tip allows the idle
fallback. But crates/farhelm-proto/src/lib.rs:4670-4675 says “Consumers must not branch anything but PRESENTATION” and
“no session, lifecycle, or other client behavior may key off it”. crates/farhelm-proto/src/direct_agent.rs:112 uses that
same marker, forwarded via crates/farhelm-helm/src/terminal.rs:422-430,614-616 and
crates/farhelm-helm-client/src/terminal.rs:841-844. The established live gate predates this change (parent GUI
view.rs:1031-1046,1182-1183). The new test now prescribes its effect on sending after startup. Clarify the shared
comment to distinguish gating the current attachment’s user input on completed catch-up from inferring session lifecycle
or successful delivery, and retain the idle fallback.

Bucket other, confirmed source documentation discrepancy only. No evidence of lost or duplicated input because of this
check.

possible_cover the marker ends presentation catch-up and input depends on live indirectly, but its named exclusion of
other client behavior is broader. No product violation alleged. proposed_drop false.
