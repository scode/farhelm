# Restart can recommend an unavailable Restart with… form for custom agents

Reviewed commit: 6945c2c399ef041f3d122e7d6683c55eea9cfb01

## TLDR

While retrying a conversation check, Farhelm can tell users to enter an ID now in a form they cannot open.

## Details

Review chat-6/l5 at 6945c2c399ef041f3d122e7d6683c55eea9cfb01

An Agent-tab custom launch can keep its saved resume command when the registration is deleted or loses resumption
support (CONTRACT/harness-custom.md:34-38,123-128). Its reports still use the pinned path
(crates/farhelm/src/hook.rs:358,444 and crates/farhelm-supervisor/src/service/core/vendor/positional.rs:82-89,185-192).
If the pinned process check needs a retry, plain Restart at crates/farhelm-supervisor/src/service/core.rs:14537-14552
offers the immediate workaround solely by harness capability. crates/farhelm-proto/src/launch.rs:811 includes Custom.
With no returned form, crates/gui/farhelm-gui/src/launcher/entry.rs:374-378,429-445 blocks opening on the current
registration and launcher/request.rs:694-704 gates the selector too. Further validation confirms the route.
CONTRACT/sessions-lifecycle.md:452-465 (R-0B625) requires a current registration for this form,
launcher/custom_registration.rs:119-129 returns the blocker, and core.rs:18753-18756 routes custom reports to this
policy. Plain Restart uses the stored launch at crates/farhelm-helm/src/sessions.rs:4206-4246. Trace a saved resumable
launch with a deleted registration through those branches. Qualify the advice with availability or let the app add it
from the current menu. The retry advice itself remains usable.

Suggested bucket: other, rare incorrect recovery instructions only. Confidence: confirmed from source, no execution.

Possible coverage: R-H4WEE governs the registration split, not misleading advice.
