+++
summary = "Shared ntfy alert settings shapes, quiet-hours and grace-period bounds, send-test outcomes, and the blocked-agent instruction constants."
implements = ["agent-integration","notifications-alerts"]

[[owns]]
path = "crates/farhelm-proto/src/ntfy.rs"
tag = "permanent"
reason = "module file beside its directory"
+++

# ntfy settings and blocked-agent instruction

Shared types and constants for ntfy alert settings (read/write shapes, quiet hours, grace-period bounds, and send-test
outcomes) together with the fixed blocked-agent instruction framing and default criteria. Behavioral rules live in
`CONTRACT/notifications-alerts.md` and `CONTRACT/agent-integration.md`.

## Summary

No rules yet.
