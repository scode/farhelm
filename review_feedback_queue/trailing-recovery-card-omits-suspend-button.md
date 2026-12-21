# Recovery card omits the post-Stop Suspend recovery button when showing an open session's outcome line

Reviewed commit: 2f628b9662b79546d68a7dcb68b49fe98d8840f3

## TLDR

When an open sandbox or container session is showing its recovery card (Interrupted or missing terminal) and Stop and
suspend finishes Stop cleanly but fails to suspend or leaves cleanup incomplete, the open session pane displays the
failure text inside the recovery card without the promised Suspend recovery button.

## Details

Bucket: `other` (the user can still suspend via the header toolbar Suspend button, the row menu, or the sidebar row's
Suspend recovery button). From the trailing review of
`274581c8466adfc168f352c382fb289a0ff925d4..2f628b9662b79546d68a7dcb68b49fe98d8840f3` (run
`bc158e91-4087-4905-a98a-97c000a09286`, Antigravity CLI `agy -p`, `gemini-4-neon` at high effort under
`persistent-review`). Source and contract analysis only.

### Recovery card omits the post-Stop Suspend recovery button when showing an open session's outcome line

Reviewer record `billing-stop-gui-and-bulk/f1` (finding, log line 3); location:
`crates/gui/farhelm-gui/src/session_pane/card.rs:444`.

Reviewed commit: 2f628b9662b79546d68a7dcb68b49fe98d8840f3 (introduced in 82a0b97e2253e7871281e7e8d2fccbffb64572d3,
#5797) Suggested bucket: other Confidence: confirmed proposed_drop: none possible_cover: none

TLDR: When an open sandbox or container session is showing its recovery card (Interrupted or missing terminal) and Stop
and suspend finishes Stop cleanly but fails to suspend or leaves cleanup incomplete, the open session pane displays the
failure text inside the recovery card without the promised Suspend recovery button.

Details: In `crates/gui/farhelm-gui/src/session_pane/header.rs:672-696`, `SessionPane::header_lines` returns an empty
`Vec` whenever `card` (`card::shows_row`) is true, delegating the open session's outcome banner (`outcome::pane_line`)
to the recovery card (`crates/gui/farhelm-gui/src/session_pane/card.rs:51-53`). When #5797 added post-Stop Suspend
recovery (`Tone::RecoverSuspend`), `header.rs:694-695` was updated to attach
`outcome::recovery(key, "session-header", window, cx)` via `outcome::with_recovery(line, recovery)`, but
`crates/gui/farhelm-gui/src/session_pane/card.rs:444-446` was missed and still renders `outcome::pane_line(key, cx)`
alone (`lines.push(line.w_full().into_any_element());`).

Because a reachable Interrupted or `terminal_missing` session in a connected sandbox or container keeps Stop and suspend
enabled in the header, row menu, and bulk actions, triggering Stop and suspend and receiving
`StopAndSuspendSuspendFailed`, `StopAndSuspendCleanupIncomplete`, `HostSuspendOutcome::Failed`, or
`HostSuspendOutcome::SkippedCleanupIncomplete` leaves the open session pane showing the failure message with no Suspend
recovery button, violating `CONTRACT/environments-sandbox-sessions.md` `R-CCZG5` and
`crates/gui/farhelm-gui/src/session_list/CONTRACT.md` `R-VFSWX`.

How to verify: Inspect `crates/gui/farhelm-gui/src/session_pane/card.rs:444-446` vs
`crates/gui/farhelm-gui/src/session_pane/header.rs:672-696`, or write a GPUI test in `session_pane/card_tests.rs` or
`session_list/environment_tests.rs` opening an Interrupted sandbox session, settling Stop and suspend with
`HelmMarker::StopAndSuspendCleanupIncomplete`, and asserting `drawn(cx, "session-header-recover-suspend-a")` (or
card-scoped recovery id).

Fix: Pass `window: &mut Window, cx: &mut App` (or pre-compute `recovery: Option<Button>` in `SessionPane::render` as
`session_list.rs:1287` does for rows) into `card::draw` and wrap `outcome::pane_line(key, cx)` with
`outcome::with_recovery(line, recovery)`.

Caveat: The user can still suspend via the header toolbar's Suspend button, the row menu, or the sidebar row's Suspend
recovery button, which is why the bucket is `other` rather than `high` or `highest`.

### Provenance

Trailing code review of `274581c8466adfc168f352c382fb289a0ff925d4..2f628b9662b79546d68a7dcb68b49fe98d8840f3` (run
`bc158e91-4087-4905-a98a-97c000a09286`), Antigravity CLI `agy -p` (`gemini-4-neon` at high effort) under
`persistent-review`.

- `billing-stop-gui-and-bulk/f1` (finding), group `billing-stop-gui-and-bulk`, findings log line 3
