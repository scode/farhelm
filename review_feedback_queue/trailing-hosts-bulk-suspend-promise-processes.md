# Hosts and bulk Suspend still promise processes will resume without the container reboot warning

Reviewed commit: 841f3e7d33d0ac7649b9268d74f2bb30cd9178b3

## TLDR

A user pausing containers from Hosts or the marked sessions list can still be told the processes will continue on Resume
without seeing that rebooting the machine ends them.

## Details

Review environment-1/l6 at 841f3e7d33d0ac7649b9268d74f2bb30cd9178b3 (incomplete fix, the other messages predate it)

Static comparison. Under crates/gui/farhelm-gui/src/, environment_ui.rs:1985-2003,2024-25 qualifies the session action
and suspended card. hosts/lifecycle.rs:67-68,181-204 instead tells the user processes pick up where they left off, with
host_suspend_help at environment_ui.rs:1028-1032 promising pause until Resume. The menu hover does have the new text.
session_list/bulk_environment.rs:911-946 says freeze until Resume, but the per-container caveat (environment_ui.rs:706)
only mentions CPU and memory. Additional confirmed surface: session_list/row.rs:493,1035 and session_pane/details.rs:421
use session_list/row_marks.rs:530 and session_list/environment.rs:104-105, whose shared Suspended tooltip also promises
processes pick up where they left off. Use the same provider-specific warning for these questions and their help and
assert it for containers in mixed selections. R-XNR62 and R-7SH56 explain why a restarted container cannot resume its
old processes. Synthesis: The tests in session_pane/environment_tests.rs:212-239,480-514 and
session_list/environment_tests.rs:1202-1220 exercise the affected single-session surfaces, not grouped Suspend or the
host question. session_list/environment.rs:323-326,600-610,642-650 checks uncertainty and reported work separately from
activity timestamps. A passive resize and fresh keyboard input are not themselves reports of running work. The host
question thus depends on the activity read, not on the new warning.

Suggested bucket: other, misleading guidance on alternate actions. Confidence: confirmed. The action itself pauses and a
separate reboot would be required to end processes. No reboot caused by this change.

Possible coverage: R-BNK7N requires the memory caveat but does not expressly accept the unqualified promise.
