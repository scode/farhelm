# When one whole-sandbox Delete stands for several marked sessions, only one row shows its refusal

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

The user marks several sessions in one suspended or unreachable sandbox or container and confirms the Delete that
removes all of it. If Farhelm refuses, for example because the sandbox is busy, only one of the marked sessions says so.
The others lose their marks and show nothing.

## Details

Bucket: `other`. Nothing is lost and one row does carry the reason. The user is under-informed about the others.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer record `gui-list-bulk-2/f2`. Source and contract analysis only, unless the text says
otherwise.

Coverage check when recorded: R-Q4DVY accepts clearing the marks of failed targets, not the missing line. R-FMMJV and
R-F6ZZ7 say the Delete runs once per resource, not how its failure is shown. (CONTRACT/session-list.md R-Q4DVY)

Location: `crates/gui/farhelm-gui/src/session_list/bulk.rs:1190`

`run_batch` (`bulk.rs`, the `target.whole() && wholes.contains(&host)` branch) puts every target's key in the batch's
target list, then skips the second and later targets of one environment without a hold, a queue entry or a line. Only
the first target's key sends the request, so the refusal lands on that key alone (`environment_delete.rs` settle,
278-335; its last branch leaves the refusal on frozen.key). `finish_batch` then clears the marks of all targets, the
skipped ones included. The question also draws a row for the first target only (drawn, `bulk.rs`, about 1577-1583), so
nothing on screen ever tied the other marked rows to this Delete.

Route: mark two sessions of a suspended sandbox, press Delete, confirm. The helm's `delete_whole_environment`
(`crates/farhelm-helm/src/sessions/sandbox.rs:512`) calls `remove_host_checked`, which takes the host's provisioning
lock without waiting and answers 409 'host N is busy with another operation' if a setup, update or earlier removal holds
it (`crates/farhelm-helm/src/hosts.rs`, `provision_lock_or_busy`). A failure after the deletion has been recorded may
instead show on every row through the host's own deleting state; I did not trace that case, so this finding covers
refusals that leave the host state unchanged.

Why wrong: R-87FAP (`CONTRACT/session-list.md`): 'A host failure stays on that host's marked rows', and its summary says
to explain each refusal on its row.

Tests: `an_unconnected_environments_marked_sessions_share_one_whole_delete` (`bulk_tests.rs`, about 2153) answers the
Delete with success only and asserts that b has no line. No test in `bulk_tests.rs` answers a shared whole Delete with a
refusal; `environment_delete_tests.rs` covers a refusal for a single session.

How to verify: read `run_batch`, `finish_batch` and settle. Source reading only; not run.

Fix: when the shared Delete is refused, leave the same line on the rows it stood for, or keep their marks.

**Reviewer's suggested bucket**: other. Nothing is lost and one row does carry the reason; the user is under-informed.

Confidence: confirmed from source for the silence on the other rows.

Possible cover: R-FMMJV and R-F6ZZ7 say the Delete runs once per resource, but not how its failure is shown. R-Q4DVY
accepts clearing the marks of failed targets ('including when some rows failed or were refused'), not the missing line.
