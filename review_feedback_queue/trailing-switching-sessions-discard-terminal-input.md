# Switching sessions can discard a terminal input failure already queued for the GUI

Reviewed commit: da3e4a1eefde9c39fb4fd1bea6f16fa0f0953e42

## TLDR

Switching away while terminal output is catching up can leave no warning when the user returns, even though Farhelm
already received a report that input may be missing.

## Details

Review terminal-8/l4 at da3e4a1eefde9c39fb4fd1bea6f16fa0f0953e42

Additional source checks confirm the eviction gap. The release handler at
crates/gui/farhelm-gui/src/terminal/attached.rs:660-665 does not drain the feed. Its batch limit is eight (:296), versus
256 queued events (crates/farhelm-helm-client/src/terminal.rs:148). In
crates/gui/farhelm-gui/src/terminal/attached.rs:1136-1155 the view owns the only consumer, with a weak owner update and
a yield between bounded batches. Only delivery at :1188 and :1366 records the warning. A reconnect event already queued
behind a batch (crates/farhelm-helm-client/src/terminal.rs:800-820) can still be unread when
crates/gui/farhelm-gui/src/session_pane.rs:724-747,915-945 relinquishes a non-chat set. Dropping that view drops the
pump and receiver. No subsequent attachment reissues the report. R-48MNQ requires survival through view eviction. Check
the order against crates/gui/farhelm-gui/src/session_pane/tests.rs:194
input_warning_survives_fast_success_and_view_eviction, which consumes the warning before switching. Preserve
already-received failure signals independently of the view, scoped to the same UI session and target, or drain them at
teardown.

Suggested bucket: other, a timing-dependent missing warning without proof of further harm. Confidence: confirmed by
source.

Possible coverage: none
