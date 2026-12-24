# Replace says both sessions still exist when the original was already deleted

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

The user replaces a session, and while the replacement starts, an agent or another client deletes the original. The
replacement runs and the original is gone, which is what the user wanted. Farhelm still reports a failure and says both
sessions still exist.

## Details

Bucket: `other`. A wrong message and a failed-looking Replace; nothing is lost and the replacement is running.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer records `helm-sessions-1/f1`, `helm-client-1/f1`, `helm-sessions-2/l7`,
`helm-sessions-4/f1`, `gui-list-actions-1/f4`. Source and contract analysis only, unless the text says otherwise.

Coverage check when recorded: R-WBB7X requires the 'both sessions still exist' wording for every explicit refusal
without considering NotFound; it describes the wrong statement, it does not accept it. R-5ET5A accepts not knowing
whether the source remains, not a false claim. R-SQ92G treats the same race as success, but only in sandboxes and
containers. The filter for rare, self-correcting glitches might apply to the narrow race; it was not used because a
second Replace after a 20-second timeout reaches this without a race, and because the success handling is skipped too.

Location: `crates/farhelm-helm/src/sessions.rs:5372`

`finish_replacement` (`crates/farhelm-helm/src/sessions.rs`, from about 5294) maps a supervisor `NotFound` on the
source's delete to success only when the host row is session-owned (guard at 5343-5351, R-SQ92G). On every other host it
falls to the general arm. There the `NotFound` is a `SupervisorError`, so `refusal_is_definite` is true (5372-5376), and
the reply, an Internal error (500), is "created replacement session ... but could not remove the original ...: ... no
such session ...; both sessions still exist" (5377-5383). The supervisor answers exactly that `NotFound` when the ID is
absent from its live session map: `crates/farhelm-supervisor/src/service/handlers.rs:1396-1408`. The code comment at
5355-5361 calls the statement "simply true", which is false for `NotFound`.

Route 1: Replace reads the source, sends CreateSession, then DeleteSession. A create takes the host-wide directory lock
(`crates/farhelm-supervisor/src/service/core.rs:9098`, `admit_create`) and holds it across its launch (comment at
`core.rs:5444`). A Delete of the source that arrives meanwhile, for example `farhelm agent delete` from another session,
waits for that lock (`handlers.rs:1392`), so it is normally queued ahead of Replace's own DeleteSession, which is sent
only after the create reply reached the helm. Replace does not block it: its deleting mark is taken only after the
create (5307-5325).

Route 2, with no other client: a Replace that passes 20 seconds gets a 504, and the app offers the source's Replace
again. Nothing in `replace_session_inner` (`sessions.rs`, about 4990-5290) checks the deleting mark the first Replace
holds; only viewer writes and the approval relay read it (`sessions.rs:4570`, `approvals.rs:467`). A second Replace
pressed while the first waits for its source delete makes a second replacement, its delete queues behind the first and
gets `NotFound`, and the reply again claims that both sessions exist. The comment on `HOST_REPLY_BOUND` accepts the
duplicate replacement as a risk ("may leave a duplicate replacement. That risk is accepted rather than guarded here"),
but not the false statement.

Who sees it: plain Replace's line is drawn only on the source's row, header or card
(`crates/gui/farhelm-gui/src/session_list/outcome.rs`, `row_line` and `pane_line`). Once the pushed list has dropped the
source nothing shows it (pinned by `a_replace_refused_after_its_source_went_lets_the_selection_move_on` in
`lifecycle_tests.rs`), and the visible effect is that the replacement is not opened in the source's place (R-WPQ75).
Replace with shows the words in the returned launcher with or without a source row, with a wrong "Not launched." in
front.

The early return also skips `forget_deleted_session` (5402). The other Delete normally does that cleanup, so no stale
row follows from this.

Rules: R-WBB7X (`crates/farhelm-helm/src/sessions/CONTRACT.md`) says "an explicit supervisor refusal, or a delete that
never reached the wire, is definite: the source was not removed, and the reply names both ids and says both sessions
still exist". That is untrue for `NotFound`, so its text needs the same correction. R-SQ92G
(`CONTRACT/environments-sandbox-sessions.md`) already says of the same race that finding the source "already gone counts
as success", for sandboxes and containers. R-5ET5A (`CONTRACT/sessions-lifecycle.md`) accepts that "whether the source
is still there after a failed removal depends on how the removal failed", not a misstatement.

Tests: `sessions_tests.rs` covers an Internal refusal ("supervisor lost the process table entry", asserting "both
sessions still exist") and a lost reply. None answers the delete with `NotFound` on an ordinary host.

How to verify: a helm test whose fake supervisor answers the source's DeleteSession with `ErrorKind::NotFound` after a
successful create.

Fix: treat a supervisor `NotFound` for the source as success on every host, run `forget_deleted_session`, and narrow
R-WBB7X to match. At the least, say that the original no longer exists.

Confidence: confirmed from source; not executed.

Whether one window lets the user press Delete while its own Replace is pending is settled: it doesn't. The window's
store refuses a second operation on a session that has one in flight (`Operations::admit`,
`crates/gui/farhelm-gui/src/operations.rs:1102`). The overlap therefore needs another client or an agent, or the same
window after the helm's 20-second bound has answered the first Replace with a 504 (R-JEEEJ) while the work goes on.
Replace and Delete are then both enabled again.

On the helm, two things look like protection against the overlap but are not. `activity().mutation`
(`crates/farhelm-helm/src/manager/activity.rs`) only counts work for the idle timer, and `deny_session`
(`crates/farhelm-helm/src/approvals.rs:276`) refuses agent requests and viewer writes, not another Delete.
