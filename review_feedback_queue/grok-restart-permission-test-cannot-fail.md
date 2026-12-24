# The Grok test for a changed permission on Restart with would pass if the change were ignored

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

Nothing is wrong for users today. A test says it protects someone who restarts a Grok session with a new permission
mode, but it would still pass if the restart kept the old permission, so a later mistake there could ship unnoticed.

## Details

Bucket: `other`. A test gap over shared code that an end-to-end test exercises for Claude; no product fault is claimed.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer record `sup-agent-kind-1/f2`. Source and contract analysis only, unless the text says
otherwise.

Location: `crates/farhelm-supervisor/src/agent_kind/mod.rs:4730`.

grok_restart_with_permission_uses_replacement_resume_template (agent_kind/mod.rs:4724-4770) says it 'pins the
supervisor's template resolution and identity fill for a default-to-YOLO restart-with'. It builds both snapshots by hand
with test_snapshot, never from a launch through IntegrationSnapshot::of, and never calls the Restart with path that
picks the replacement (service/core.rs, the restart_with branch before relaunch_argv, around 13474-13508). What it does
check is that filled_resume_argv puts the id into the template the test itself wrote, which
grok_resume_argv_fills_only_the_verified_uuid already checks. Its last assertion compares two literals from the same
test and can never fail. Neighboring coverage: crates/farhelm-helm/src/launches.rs:3582-3588 pins the Grok Build YOLO
command, and restart_with_claude_yolo_updates_live_and_future_restarts
(crates/farhelm/tests/e2e/restart_with_resume.rs:624) drives the shared path for Claude. In restart_with_resume.rs the
reviewer found no Grok case; the reviewer did not search every e2e file. A fix: derive both snapshots with
IntegrationSnapshot::of from two stored Grok Build launches that differ only in permission, or delete the test and rely
on the Claude end-to-end case.

Suggested bucket: other, because it is a test gap over shared code that is exercised for Claude. Confidence: confirmed
by reading the test; not executed.
