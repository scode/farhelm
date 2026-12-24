# Held status dot tells users to wait for a current action even when environment deletion failed

Reviewed commit: f803d64eeed4742d78dcab0433edaa8dfab19f4a

## TLDR

When deleting a sandbox or container fails and its stale session row still shows a live last-known status, hovering or
focusing the session's status dot tells the user to "Wait for the current action on this session to finish." instead of
saying deletion failed and needs a retry in Hosts.

## Details

Bucket: `other` (misleading tooltip/accessible wording only; the dot is correctly non-clickable and the row's own
deleting badge/menu still report the failed deletion). From the trailing review of
`274581c8466adfc168f352c382fb289a0ff925d4..2f628b9662b79546d68a7dcb68b49fe98d8840f3` (run
`bc158e91-4087-4905-a98a-97c000a09286`, Antigravity CLI `agy -p`, `gemini-4-neon` at high effort under
`persistent-review`). Source and contract analysis only.

### Held status dot tells users to wait for a current action even when environment deletion failed

Reviewer record `session-availability-and-misc/f1` (finding, log line 1); location:
`crates/gui/farhelm-gui/src/session_list/seen.rs:165`.

Reviewed commit: f803d64eeed4742d78dcab0433edaa8dfab19f4a Suggested bucket: other Confidence: confirmed proposed_drop:
none possible_cover: none

TLDR: When deleting a sandbox or container fails and its stale session row still shows a live last-known status,
hovering or focusing the session's status dot tells the user to "Wait for the current action on this session to finish."
instead of saying deletion failed and needs a retry in Hosts.

Details: In `crates/gui/farhelm-gui/src/session_list/seen.rs:165-176` (added in
`f803d64eeed4742d78dcab0433edaa8dfab19f4a`), `seen::dot` branches on `if menu::refused(session.key, cx)` and
unconditionally formats `Blocker::Busy.reason()` (`"Wait for the current action on this session to finish."`) into the
`MarkToggle` accessible name and hover help. However, `menu::refused`
(`crates/gui/farhelm-gui/src/session_list/menu.rs:810-816`) includes `environment::held(key, cx)`
(`crates/gui/farhelm-gui/src/session_list/environment.rs:395-404`), which returns `true` for
`HostStateView::Deleting { failure: Some(_) }` (as well as `failure: None` and `lifecycle_changing`). Because stale
cached session rows with a live last-known status (`Running`, `Waiting`, `Idle`) remain visible while an environment is
deleting or after deletion fails (per `R-4S0RT` and `crates/gui/farhelm-gui/src/session_pane/unavailable.rs:313`),
`seen::offered(row)` returns `Some(...)` and `seen::dot` emits the "Wait for the current action on this session to
finish." tooltip/status text even though no action is running and the control will stay unavailable until the user
retries deletion in Hosts.

How to verify: Inspect `seen::dot` at `crates/gui/farhelm-gui/src/session_list/seen.rs:165-176`, `menu::refused` at
`crates/gui/farhelm-gui/src/session_list/menu.rs:810-816`, and `environment::held` at
`crates/gui/farhelm-gui/src/session_list/environment.rs:395-404`, or render a live stale session row whose host is
`HostStateView::Deleting { failure: Some("...") }` and read `session-seen-<key>`'s accessible name/hover help.

Fix: Use
`super::environment::deleting_reason(session.key, cx).unwrap_or_else(|| super::availability::Blocker::Busy.reason())`
(which is already a lightweight lookup in `environment.rs:265` and avoids building a full `SessionAvailability` snapshot
per row, keeping `R-WA74T` / `R-08Z5Q` intact).

Caveats: User-facing impact is limited to misleading tooltip/accessible wording on the status dot during failed (or
in-progress) environment deletion; the dot is correctly non-clickable and the row's own deleting badge/menu still report
the failed deletion.

### Provenance

Trailing code review of `274581c8466adfc168f352c382fb289a0ff925d4..2f628b9662b79546d68a7dcb68b49fe98d8840f3` (run
`bc158e91-4087-4905-a98a-97c000a09286`), Antigravity CLI `agy -p` (`gemini-4-neon` at high effort) under
`persistent-review`.

- `session-availability-and-misc/f1` (finding), group `session-availability-and-misc`, findings log line 1

Extended from the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer record `gui-list-core-3/f5`.

Found again by the whole-codebase review at 4e37eb7dfda23b360aa77897bab84c00336c7631. The code is now at
`crates/gui/farhelm-gui/src/session_list/seen.rs:165-180`. The defect and fix are unchanged. This adds:

- A correction to the caveats: the row's own 'Delete failed' mark is drawn on noncompact rows only. A compact row draws
  just the generic 'Host being deleted' clock (`session_list/row.rs:488-512`), so there the wrong text on the dot is the
  only advice the row offers.
- The surfaces that get it right check deletion first: `SessionAvailability::blocker` returns `Blocker::Deleting` before
  Busy (`availability.rs:277-280`, 318-320), which gives "Deleting this session's sandbox failed, so its actions are
  unavailable. Open Hosts to retry deleting it." (`environment_ui.rs:1286-1293`).
- Test situation: `environment_tests.rs` has a failed-deletion test (from line 1771) that checks the mark. The wording
  'Wait for the current action' appears in no session-list test.

Confidence: confirmed from source; not observed running.
