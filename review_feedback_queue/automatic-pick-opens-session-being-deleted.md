# The list can automatically open a session that is itself still being deleted

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

The user deletes the open session together with another one whose deletion takes longer than 20 seconds. Once the open
session is gone, Farhelm can switch the window to the slow one, although it is being deleted. That session then
disappears under the user and the window moves again.

## Details

Bucket: `other`. The wrong session opens for a while and the user is moved again. Nothing is acted on or lost.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer records `gui-list-actions-1/f1`, `gui-list-bulk-1/f4`. Source and contract analysis only,
unless the text says otherwise.

Coverage check when recorded: R-6B2BH defines the automatic pick and names no exception for sessions being deleted, so
it conflicts with the summary of R-Y9ZAR ('never opens a session being deleted'). It does not accept this behavior;
triage may decide that the spec, not the code, is to change. (CONTRACT/session-view.md R-6B2BH)

Location: `crates/gui/farhelm-gui/src/session_list/selection.rs:211`

`selection::automatic` (`selection.rs:211-230`) picks from visit history, then newest created, among every listed row,
excluding only the session that just went. The only protection for sessions being deleted is `hold_for_deletes`
(`selection.rs:189-194`), whose `deleting` input is 'a `Work::Delete` or `Work::EnvironmentDelete` is in this window's
operation store' (`session_list.rs:557-565`). The helm answers any Delete still running after `HOST_REPLY_BOUND` (20 s,
`crates/farhelm-helm/src/sessions.rs:3979`) with a 504 while the work goes on: ordinary Delete says 'Delete is still
running. The session list will show its result.' (`sessions.rs:4280-4287`), environment Delete likewise. The operation
store settles that as a refusal (`operations.rs` settle), so `deleting` goes false; for an environment Delete
`environment_delete::settle` also forgets the record (`CARRIES_ON`). The list observes the operation store and settles
again; with the selection cleared by the hold or proven gone, automatic() may return the session still being deleted,
whose row is still listed.

Route: mark the open session A and session B (agent slow to end, slow host, or a sandbox session), bulk Delete, confirm;
A finishes, B answers 504, B is the most recent visit left and is opened (and written as `last_selected`). For an
environment being deleted from Hosts or another client the same holds: `environment::deleting_reason`
(`environment.rs:290`) is available and used by the menus and bulk, but not here. Contradicts R-Y9ZAR
(`CONTRACT/session-list.md`): 'waits for every admitted Delete to settle and never opens a session being deleted'; the
module docs (`selection.rs:56-59`) repeat it. The rule's two tests cover only Deletes that are answered in time.

Fix: remember keys whose Delete settled with the bound's 504 until their row goes or another action succeeds, and
exclude them and rows whose environment is Deleting from automatic's candidates.

Reviewer's suggested bucket: other (a wrong automatic selection of a dying session; nothing is acted on or lost).

Confidence: confirmed by source, not observed.

Possible cover: R-6B2BH (`CONTRACT/session-view.md`) says the pick is the first currently listed session in the visit
history, excluding the session just removed, and that exited and disconnected sessions still count. It names no
exception for sessions being deleted, so it conflicts with the summary of R-Y9ZAR, whose detail only defines admitted
Deletes. If R-6B2BH is meant to win, the R-Y9ZAR summary and the module docs of `selection.rs` need correcting instead
of the code.

Why the row is still listed: the helm forgets it only after the supervisor confirms the teardown
(`forget_deleted_session` at `crates/farhelm-helm/src/sessions.rs:4407`; `sessions/sandbox.rs:281` and 287). An
environment Delete may not even have been sent yet. It can wait up to a minute for its host's turn
(`ENVIRONMENT_DELETE_TURN_WAIT`, `sandbox.rs:156`, awaited at 213), and the supervisor may then wait 30 seconds for its
locks (`SEAL_DELETE_ADMISSION_WAIT`, `crates/farhelm-supervisor/src/service/core.rs:483`).

The same pick happens with no batch at all, when the user deletes an open session while an environment visited earlier
is still being deleted or waits for Retry (R-4S0RT: its sessions stay shown). The pick is also written to the helm as
last selected (`open_automatically`, `selection.rs:439`).

Tests: `automatic_selection_waits_for_every_admitted_delete` (`bulk_tests.rs:591`) covers only Deletes answered with
success, and `a_504_settles_its_row_quietly_and_stops_its_environments_queue` (`bulk_tests.rs:2314`) never checks the
selection.

How to verify: with e open and a visited just before it, bulk Delete both. Answer e with 200 and a with 504, then push a
listing without e that still has a. a is selected.
