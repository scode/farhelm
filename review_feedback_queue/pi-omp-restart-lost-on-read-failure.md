# A read failure at Restart permanently withdraws Resume from a Pi or OMP session

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

If you press Restart on a Pi or OMP session while its saved conversation cannot be read (a permission problem, too many
open files, a disk or network-home error), Farhelm permanently forgets that the session can be resumed, although the
conversation is still there. If the agent has already exited, nothing turns Restart back on. Codex and Grok sessions
keep Restart and say to try again.

## Details

Bucket: `high`. Plain Restart is lost for good on an ended session whose conversation is intact. Most reviewers
suggested other, because the trigger is rare and Restart with still works if the user can name the conversation. The
higher bucket is taken because the refusal does not mention that way back.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer records `sup-core-6/f2`, `sup-core-2/f1`, `sup-core-3/l5`, `sup-core-5/f1`,
`sup-core-9/f1`, `sup-agent-kind-3/l4`. Source and contract analysis only, unless the text says otherwise.

Coverage check when recorded: Not settled by any one source. R-ATR1C, R-A4311 and R-EXQ3H describe the withdrawal but do
not mention a read failure, and R-816JY promises the opposite for one. R-DCCV6 (`CONTRACT/global.md`) accepts losing "a
Resume offer" to an unhealthy local filesystem; it does not cover a permission or descriptor-limit failure. R-RW2D3
(`CONTRACT/agent-integration.md`) calls integration gaps for Pi and OMP "expected and ... not worth raising in code
review". FILTER.md's "Rare edge cases in harnesses without first-class support" comes close, but an ordinary read error
is not one of the triggers it lists, and the contradiction between the rules lies outside it.
`trailing-grok-enrichment-overwrites-resumable.md` is a similar loss for Grok, at a different place in the code.

`restart_session_named` calls `verify_report_only_resume` (`crates/farhelm-supervisor/src/service/core.rs:8242`, called
at 13566-13569) before it stops anything. For Pi and OMP that function matches `read_record` as
`Ok(None) | Err(_) => false` (`core.rs:8280-8283`). It then durably replaces the stored locator with one whose
`session_file` is None (`core.rs:8288-8306`; one UPDATE fenced on the generation and the old value,
`store.rs:6145-6171`). That token is not resumable, so the offer becomes `NotCaptured`. The refusal says the restart
offer "changed", not that the file could not be read.

`read_record` keeps OS errors apart from absence on purpose (`agent_kind/records.rs:23-26`, `46-73`, `113-127`):
`Ok(None)` is absence, and I/O failures remain errors "so the caller can refuse Resume". Codex and Grok check
`record_read_is_transient` (`core.rs:5970`) first and return a retry message without writing
(`service/core/vendor/codex.rs:25-33`, `vendor/grok.rs:41-47`). That helper's doc gives the reason, "No later polling
pass exists to repair a false loss", which applies to Pi and OMP too. The doc of `verify_report_only_resume` itself says
only that Codex and Grok keep their offers on OS read failures. It gives no reason for the difference.

Recovery: a live agent restores the offer with a later report. For an ended session, R-0B625 says Restart with is
available without a captured conversation for an agent launch with a stored resume command, with a required conversation
field, and service/core/CONTRACT.md R-RG0ME says such a named Restart skips this verification. So a user who can find
the conversation's ID can resume it by hand. The refusal does not say this. The rules were read, not the app code behind
them. The agent is not stopped, since the check precedes the stop, and the conversation file is untouched.

Rules: CONTRACT/sessions-restart.md R-816JY: 'A missing file withdraws Resume and records its notification then; a
different conversation withdraws Resume silently; an I/O read failure refuses that Restart with a retry message and
preserves Resume. Claude's transcript is checked differently (R-8DKG3).' Claude is its only exception.

Spec conflicts to settle with the fix:

- `CONTRACT/harness-pi.md` R-ATR1C ("A failed check withdraws the durable resume offer"), `agent_kind/INTERNALS.md`
  R-EXQ3H ("On failure the supervisor compare-and-replaces that exact locator and generation with a same-ID locator that
  names no file") and `CONTRACT/harness-omp.md` R-A4311 ("anything else refuses", "the durable resume offer is
  withdrawn") describe what the code does. None mentions a read failure, accepts losing a valid offer to one, or claims
  an exception to R-816JY.
- `vendor/INTERNALS.md` R-GPBTV spells out the R-816JY verdicts for Codex and says Grok shares them. It does not mention
  Pi or OMP.
- R-816JY says a missing file "records its notification then". R-H13YT (`CONTRACT/notifications-notices.md`) and R-8CRM9
  (`service/status/CONTRACT.md`) limit that notification to Codex and Grok, and the code follows them
  (`NotificationKind::ResumeWithdrawn` is posted only from `vendor/codex.rs:51` and `vendor/grok.rs:68`). So a Pi or OMP
  user whose file really is missing gets only the refusal. R-816JY needs either that scope or the notification.

Tests: `pi_report_before_publication_and_missing_file_refresh_the_offer` (`core.rs:25481`), which R-ATR1C cites, covers
only a deleted file. `assert_resume_read_failure_is_retryable` (`core.rs:24540`, "a passing read failure must not
permanently withdraw Resume") is called only by the Grok and Codex tests (24869, 25044).

Verify: give a Pi session with a captured locator a session file whose open fails with an error other than NotFound,
press Restart, then read `captured_conversation`.

Fix: in the shared body, return the retryable Conflict when `record_read_is_transient(&error)` holds, before building
the replacement locator. Withdraw only on a missing file, a parse error or another ID. Run the shared test helper for Pi
and OMP, and align R-ATR1C, R-A4311 and R-EXQ3H with R-816JY. A symlink at the path is also an I/O error (`O_NOFOLLOW`,
`open_regular_file` in `records.rs`), so it would become a retry too, as it already is for Codex and Grok; decide
whether that is wanted. If withdrawing is intended for these two agents, R-816JY needs the exception and its reason.

Confidence: confirmed from source for the code path and the disagreement between the rules. Nothing was executed, and
how often such a read error happens is unknown.

Possible cover: R-ATR1C, R-A4311 and R-EXQ3H, as above; R-DCCV6; R-RW2D3. R-4A28N accepts withdrawal for an OMP
conversation stored outside a session file or compressed, not for a passing read failure.
