# Grok Build admission collapses ConcurrentChange and I/O errors to resumable=false

Reviewed commit: 65877eaec99edf83a8de31c8ac5019985cb8293a

## TLDR

While a Grok Build 2.x session is running turns, a routine prompt submission or stop hook can silently disable Restart
for an already-verified conversation when Grok writes to its SQLite database during verification (or hits a transient
I/O error), and can permanently delete a waiting enrichment report instead of retrying it — including during bulk
Replace's pre-delete drain.

## Details

Bucket: `high`. From the trailing review of
`f677bd92fbe8e8a2e05117c293808c31e9ce5f61..fca597bcf592c2bdb32b49cc7ac4c7c090312381` (run
`77f58fd5-a0cb-4808-9be0-ed27e884dd68`, Antigravity CLI `agy -p`, `gemini-4-neon` at high effort under
`persistent-review`). Source and contract analysis only.

### Grok Build admission collapses ConcurrentChange and transient I/O errors to resumable=false, overwriting verified Resume readiness and settling/deleting waiting enrichment reports

Reviewer record `grok-sup/f1` (finding, log line 7); location:
`crates/farhelm-supervisor/src/agent_kind/grok/evidence.rs:70-84`.

Reviewed commit: 65877eaec99edf83a8de31c8ac5019985cb8293a Suggested bucket: high Confidence: confirmed Proposed drop:
none Possible cover: none (R-4D6R9 states capture passes use the stored binding without re-reading files and Restart
checks for subsequent changes; R-SV9JJ states a rejected report never withdraws readiness; R-816JY / R-GPBTV keep Resume
intact on OS read errors rather than withdrawing it; R-ARERC puts back Internal-refused reports without withdrawing
readiness. The code comment at evidence.rs:68 — "Never carry readiness forward from an earlier report" — is
implementation commentary, not a spec rule, and guards against carrying readiness across different conversations/files
rather than justifying destructive downgrade or report-file deletion on an inconclusive ConcurrentChange/I/O error.)

TLDR: While a Grok Build 2.x session is actively running turns, a routine prompt submission or turn-end callback can
silently disable Restart for an already-verified conversation whenever Grok is writing to its session database at the
same time (or when the temporary snapshot directory hits a transient I/O error). For the same reason, a waiting
enrichment report that hits a transient read/snapshot error is permanently consumed and deleted as unverified instead of
retried — including during bulk Replace's pre-delete drain, which relies on transient errors putting the report back so
bulk Replace refuses rather than replacing a resumable session. Vendor conversation files on disk remain untouched, so
the user loses Farhelm's Resume link rather than the underlying Grok history.

Details: In `crates/farhelm-supervisor/src/service/core/vendor/grok.rs:210-274`, `report_grok_conversation` runs on
every `SessionStart`, `UserPromptSubmit`, and `Stop` hook (all three are registered in
`crates/farhelm-supervisor/src/agent_kind/grok.rs:51`).

1. For an already-verified session (`previous.resumable == true`, `previous.session_file == Some(path)`), when
   `UserPromptSubmit` or `Stop` arrives for the same UUID, `GrokLocator::merge_report`
   (`crates/farhelm-supervisor/src/agent_kind/grok.rs:261-277`) returns `incoming` whose `resumable` is `false` (set in
   `GrokLocator::reported`). Even an older out-of-order `SessionStart` for the same UUID (`grok.rs:244-246`, which
   returns `Ok(previous)`) still falls through to `incoming.verify().await`.
2. `report_grok_conversation:227` unconditionally calls `incoming.verify().await`, which calls `evidence::at_admission`
   (`crates/farhelm-supervisor/src/agent_kind/grok/evidence.rs:70-84`).
3. `evidence::verify` (`evidence.rs:89-111`) copies `session.sqlite` and `session.sqlite-wal` (up to 256 MiB) into a
   private tempdir and checks `Stamps` before and after on `meta.json`, `session.sqlite`, `session.sqlite-wal`, and the
   transcript. Any write by Grok during the copy raises `ConcurrentChange` (an `io::Error`).
4. `at_admission` retries `check()` once immediately with zero backoff, and if the second attempt also sees
   `ConcurrentChange` (or any other transient `io::Error`, e.g., `ENOSPC` in `$TMPDIR` or `EMFILE`), collapses `Err(_)`
   to `false` (`first.unwrap_or(false)` / `check().await.unwrap_or(false)`).
5. `report_grok_conversation:256-273` then commits `incoming` with `resumable: false` via `admit_pinned_conversation`
   and returns `Ok(ReportAdmission::Accepted)`.

This has two concrete failure modes:

- **Overwriting verified readiness**: On an already-verified session, committing `resumable: false` durably withdraws
  `RestartOffer::Resume` (with no notification, since only Restart notifies on withdrawal per `R-8CRM9`).
  `UserPromptSubmit` in particular fires right as Grok begins writing the new user message and streaming response into
  the transcript and `session.sqlite-wal`, so two back-to-back snapshot copies during active turn writes readily hit
  `ConcurrentChange` twice — especially as `session.sqlite` grows.
- **Deleting waiting initial enrichment instead of retrying (including during bulk Replace)**: Because
  `report_grok_conversation` returns `Ok(ReportAdmission::Accepted)` instead of `ErrorKind::Internal`,
  `judge_report_file` (`crates/farhelm-supervisor/src/service/report_files.rs:274-294`) returns `Disposition::Settled`
  and deletes `enrichment.json` (`report_files.rs:550-555`) instead of returning `Disposition::Retry` and putting the
  file back (`R-ARERC`). On a first turn (or during `drain_before_bulk_replace` in `report_files.rs:114-133` when an
  `enrichment.json` is waiting on disk and snapshot copying hits a transient I/O error or `ConcurrentChange`), deleting
  `enrichment.json` with `resumable = false` prevents retry and prevents `drain_before_bulk_replace` from returning
  `uncertain()`, allowing `check_bulk_replace` (`service/core.rs:14248-14319`) to see `RestartOffer::NotCaptured` and
  proceed with bulk Replace.

Note on `evidence.rs:68`: Keeping readiness out of a _new_ conversation or a _changed_ `session_file` is right (and
missing `Ok(false)` or non-transient mismatch errors can still leave `resumable = false`), whereas collapsing an
inconclusive `ConcurrentChange` or OS I/O error into `Ok(ReportAdmission::Accepted)` with `resumable = false` treats
active vendor writes and transient OS errors as missing/invalid records, diverging from `R-816JY`, `R-GPBTV`, `R-SV9JJ`,
and `R-ARERC`.

How to verify:

- Source trace of `report_grok_conversation` (`service/core/vendor/grok.rs:210-274`), `GrokLocator::merge_report`
  (`agent_kind/grok.rs:244-277`), `GrokLocator::verify` (`agent_kind/grok.rs:285-287`), `evidence::at_admission`
  (`agent_kind/grok/evidence.rs:70-84`), `judge_report_file` (`service/report_files.rs:274-294`), and
  `drain_before_bulk_replace` (`service/report_files.rs:114-133`).
- A unit test with a verified Grok Build session receiving a `UserPromptSubmit` or `Stop` while `verify_exact_files()`
  returns `ConcurrentChange` twice (or an `io::Error`) will observe `resumable` flipped from `true` to `false` in the
  store and the drop file deleted as `Disposition::Settled`.

Fix direction:

- Propagate transient/inconclusive verification errors (`record_read_is_transient` / `ConcurrentChange`) from admission
  verification as `ErrorKind::Internal` so `judge_report_file` returns `Disposition::Retry` (putting the report file
  back per `R-ARERC`, preserving any existing verified `resumable = true` binding, and causing
  `drain_before_bulk_replace` to return `uncertain()`). Additionally, consider skipping redundant full-DB snapshot
  copies on same-UUID/same-path `UserPromptSubmit` enrichments (or out-of-order older `SessionStart`s) once
  `previous.resumable` is already `true`, letting Restart perform the exact-target check per `R-4D6R9`.

### Provenance

Trailing code review of `f677bd92fbe8e8a2e05117c293808c31e9ce5f61..fca597bcf592c2bdb32b49cc7ac4c7c090312381` (run
`77f58fd5-a0cb-4808-9be0-ed27e884dd68`), Antigravity CLI `agy -p` (`gemini-4-neon` at high effort) under
`persistent-review`.

- `grok-sup/f1` (finding), group `grok-sup`, findings log line 7

Extended from the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer record `sup-core-9/f3`.

### Later review: the loss is final after the last turn

A whole-codebase review of `4e37eb7dfda23b360aa77897bab84c00336c7631` reached the same defect independently (source
only, nothing executed) and adds the following.

Nothing repairs the loss when it follows the last turn. `report_grok_conversation` (`service/core/vendor/grok.rs:228`)
and Restart's own check (`vendor/grok.rs:38`) are the only places that verify, and Restart is not offered for a binding
that is not ready. So if Grok's Stop hook is processed while Grok is still saving, or a read fails then, and the user
exits Grok, Restart stays unavailable although the conversation is saved and intact.

The same errors at Restart keep the offer and ask the user to retry (`vendor/grok.rs:41-47`). Codex has no such loss: a
Stop on a ready binding returns before any file is read (`vendor/codex.rs:180-186`).

A narrower fix: when the previous binding is ready for the same UUID and path and the new check fails only with a
retryable error, keep it ready. Restart checks again anyway. No test covers a retryable failure on enrichment of a ready
selection.

Possible cover to weigh in triage: R-RW2D3 (`CONTRACT/agent-integration.md`) says session tracking for Grok is
"intentionally partial; gaps there are expected and are not worth raising in code review", and its lost-work exception
may not apply because the conversation survives and no wrong one is resumed. For read errors and a full disk, R-DCCV6
(`CONTRACT/global.md`) accepts "losing durable state, such as a Resume offer". Whether Grok writes across both snapshots
in practice is not established.
