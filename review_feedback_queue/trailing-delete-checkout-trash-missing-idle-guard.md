# Deleting checkout Trash on a standalone Tensorlake sandbox omits the idle-activity guard

Reviewed commit: 250341bbe8b6b6d1d963a28fa35fa51f82d8ee63

## TLDR

Emptying archived checkouts from Trash on a standalone Tensorlake sandbox neither holds off nor resets Farhelm's idle
auto-suspend timer. If the sandbox hits its idle timeout while a Trash deletion is running, Farhelm can drop the
connection mid-request, report an uncertain timeout warning, and freeze cleanup until you resume the sandbox manually
(borderline `high`/`other`).

## Details

Bucket: `high` (borderline `high`/`other`, elevated from the reviewer's `other` under the unattended bucketing rule in
`review_feedback_queue/.agents/trailing-review.md`, "Unattended by default"). What would move it down to `other`: the
trigger needs a standalone Tensorlake sandbox to have no active sessions and hit its idle expiry during a Trash delete,
and it loses no user-owned work (Trash holds already-archived checkouts and suspension freezes processes rather than
killing them), so triage may treat the interrupted deletion and lost-reply warning as an edge-case annoyance rather than
material UX degradation.

From the trailing review of `2f628b9662b79546d68a7dcb68b49fe98d8840f3..a0bcc9b133dc13ff8e60a9386ebcb52a58cd3f00` (run
`c892217e-7277-435f-8406-07b33623bd35`, Antigravity CLI `agy -p`, `gemini-4-neon` at high effort under
`persistent-review`). Source and contract analysis only.

### `delete_checkout_trash` lacks an idle-activity guard

Reviewer record `auto-suspend-backend/f1` (finding, log line 7); location: `crates/farhelm-helm/src/sessions.rs:508`.

- Reviewed commit: `250341bbe8b6b6d1d963a28fa35fa51f82d8ee63`
- Suggested bucket: `other` (borderline `other`/`high`)
- Confidence: `confirmed`
- Proposed drop: `none`
- Possible cover: `none`

In `crates/farhelm-helm/src/sessions.rs:508-548`, `delete_checkout_trash` (`POST /api/checkout-trash/delete`) acquires
`state.trash_requests.lock(req.host)` and sends `client.delete_checkout_trash(req.ids)` to the supervisor without
acquiring `state.manager.activity().mutation(req.host)` or `host_provision_lock`.

Standalone Tensorlake hosts (`is_session_owned == false`) run ordinary sessions and archive managed checkouts into
`.farhelm-trash` on delete (`do_delete_session` -> `delete_session_fenced`, `sessions.rs:4331-4386`). Meanwhile,
`ListSessions` (`crates/farhelm-supervisor/src/service/listing.rs:104-152`) does not report in-flight Trash deletion or
`trash_remover` work. When a standalone Tensorlake sandbox has zero sessions or only idle sessions and the user empties
Trash near idle expiry, `auto_suspend::Idle::check` (`crates/farhelm-helm/src/environment/auto_suspend.rs:120-171`)
observes `in_flight == 0` and a clean `ListSessions`, withdraws the supervisor connection through
`lifecycle::change_locked` (`hold_connection` + `release_shared_connections`), and suspends the sandbox. That cuts off
the in-flight `DeleteCheckoutTrash` reply (producing an `R-Y8BEK` lost-reply uncertainty warning) and freezes recursive
cleanup until manual Resume. Even a fast Trash delete that finishes right before expiry does not advance
`last_activity`.

How to verify: Add a unit test in `sessions_tests.rs` or `auto_suspend.rs` confirming `activity().in_flight` stays
non-zero while `delete_checkout_trash` awaits the supervisor reply and that `last_activity` advances when it finishes.

Fix: Acquire `let _mutation = state.manager.activity().mutation(req.host);` inside the owned future of
`delete_checkout_trash` (inside `within_host_reply_bound_saying`, so the guard covers the full RPC lifetime even past
the 20-second reply bound).

### Provenance

Trailing code review of `2f628b9662b79546d68a7dcb68b49fe98d8840f3..a0bcc9b133dc13ff8e60a9386ebcb52a58cd3f00` (run
`c892217e-7277-435f-8406-07b33623bd35`), Antigravity CLI `agy -p` (`gemini-4-neon` at high effort) under
`persistent-review`.

- `auto-suspend-backend/f1` (finding), group `auto-suspend-backend`, findings log line 7
