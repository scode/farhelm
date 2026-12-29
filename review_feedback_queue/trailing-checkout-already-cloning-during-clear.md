# A checkout already cloning during Clear cache can still build a new ready copy

Reviewed commit: 2b6f1b9132e3a7dbe091f598a929025e3108c599

## TLDR

Clearing a host or switching off ready checkouts while a new checkout starts can still leave an extra copy on disk.

## Details

Review misc-6/l6 at 2b6f1b9132e3a7dbe091f598a929025e3108c599

crates/farhelm-supervisor/src/service/core.rs:13216 freezes the trigger. At 13666–13697 the host and shim are already
running while database confirmation is awaited. The shim can reach crates/farhelm-supervisor/src/launch.rs:3346 and
start cloning independently. The clear at crates/farhelm-supervisor/src/service/spare_builder.rs:92–106 invalidates only
existing entries. The trigger is registered only at core.rs:13898–13902, so if the clear arrives during that wait,
register at spare_builder.rs:119–142 inserts the earlier enabled choice. The worker processes the clear first at
282–296, then can build after the clone finishes. This contradicts CONTRACT/checkouts.md:1049–1052 (R-457RG) for a
checkout already cloning. Verify by following the child start, database await and admission order. Stamp triggers with a
clear generation before child startup and downgrade stale registrations under the same mutex, preserving cache
maintenance and the launch's own take choice. The cancellation test starts from already registered creates. Additional
validation: crates/farhelm-supervisor/src/service/handlers.rs:370–489 spawns Create independently of the reader. At
:3300–3316 Clear queues synchronously on admission, via service/connection.rs:1251–1258. launch.rs:3342–3362 starts the
clone without waiting for ConfirmRunning. The Settings caller uses an unordered request
(crates/gui/farhelm-gui/src/settings/checkouts.rs:221–229 and operations.rs:860–868), and the test at core.rs:40669
already has registered triggers before clearing. These checks rule out implicit request serialization.

Suggested bucket: other, narrow timing and extra disk use. Confidence: likely, depends on independent scheduling of shim
and clear before confirmation finishes. Static source only.

Possible coverage: R-2N36C and R-SPY06 describe registration and entry invalidation, but do not expressly exempt a clone
already running.
