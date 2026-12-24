# A conversation report is deleted, not retried, when the old agent process cannot be checked

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

When an agent is started again inside the same session after the first one exited, Farhelm must check that the first one
is gone before following the new conversation. If that check itself fails for a moment, Farhelm throws the new
conversation's report away instead of trying again. Restart can then resume the old conversation.

## Details

Bucket: `other`. Restart can resume the previous conversation, but only after a process read fails at the moment a
second agent process reports. Both conversations survive in the agent's own files.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer record `sup-agent-kind-3/f1`. Source and contract analysis only, unless the text says
otherwise.

Coverage check when recorded: No rule accepts losing the report. FILTER.md's unestablished-route filter was not applied:
the code path is confirmed, and what is open is only how often a kernel process read fails.

Location: `crates/farhelm-supervisor/src/service/core/vendor/codex.rs:151`.

judge_report_pin (crates/farhelm-supervisor/src/service/core/vendor/mod.rs:36) correctly returns Err when
procs::read_process cannot answer, so the pin is never released on unavailable evidence. The callers map that Err to
ErrorKind::Conflict: vendor/codex.rs:151, vendor/grok.rs:198 and vendor/positional.rs:181 (positional ignores it for
Stop). service/report_files.rs judge_report_file retries only ErrorKind::Internal or a report that raced a relaunch;
every other refusal is Disposition::Settled, and R-ARERC says settled reports are deleted. The neighboring failures in
the same functions (store row or pin could not be read) use Internal and are retried. Codex is the most exposed: a later
Stop from the new process is confirmation only (codex.rs returns Ignored when the stored runtime session differs), so
nothing repairs the loss until another SessionStart. Claude, Muse and Antigravity can recover at the next Stop, which
carries a full identity.

Verify by following the Err from judge_report_pin to judge_report_file.

Fix: return Internal for unavailable process evidence on selecting reports, so the drain puts the report back; keep the
quiet Stop behavior. A retry is safe because the ancestry is recorded in the report.

Test gap: the fault that simulates an unreadable process (claude_pin_process_fault) is wired only into the positional
path; Codex and Grok pass `|_| None`, and the reviewer found no test of this case for either. Source analysis only; not
run.

Suggested bucket: other. It needs a failed kernel process read at the moment a second agent process reports in the same
launch.

Confidence: likely. The code path is confirmed; the unverified premise is that such a read fails in practice (for
example when the supervisor is out of file descriptors on Linux).

possible_cover: R-5BT5N and R-SHFRY require that unavailable evidence never releases a pin, which holds; the reviewer
read neither as accepting loss of the report. R-ARERC describes an Internal refusal as a store or terminal host that
could not be read and does not mention process reads.
