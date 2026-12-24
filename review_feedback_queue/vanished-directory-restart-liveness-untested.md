# No test checks that a Restart refused for a missing folder leaves the agent running

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

If a session's folder is deleted or now leads somewhere else, Restart must refuse and leave the running agent alone.
Today it does. If a later change moved that check to after the agent is stopped, the user would lose a running agent
that then could not be started again, and no test would fail.

## Details

Bucket: `other`. Test gap only: the product code is correct today, and test defects are `other`. The regression it would
miss is ending a running agent that then cannot be started again.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer record `e2e-sessions-3/f8`. Source and contract analysis only, unless the text says
otherwise.

Coverage check when recorded: `R-2S528` lists `review` beside its tests, but does not accept the gap.

Location: `crates/farhelm/tests/e2e/restart_with_resume.rs:1083`.

Restart checks the directory (`ensure_cwd_usable`, `ensure_cwd_identity`,
`crates/farhelm-supervisor/src/service/core.rs:13565-13577`) before the consent check and the stop. The two end-to-end
tests of those refusals, `a_vanished_working_directory_refuses_the_restart_and_keeps_the_annotation`
(`restart_with_resume.rs:1083`) and `a_repointed_working_directory_refuses_the_restart` (`restart_under_concurrency.rs`,
around line 283), both stop the session first and restart with `stop_if_running` false. Moved to just after the stop or
leftover reap, the checks would still give the same error, Exited status and 'stopped by user' annotation, because
nothing is alive and no generation has been opened. The first test's docstring says the session survives untouched, and
R-2S528 (`CONTRACT/process-cleanup.md:144-151`), which cites it, says the session itself remains. One other test
restarts with consent after the directory changed: `checkout_restart_requires_ready_only_for_origin` (`core.rs:40760`,
the swap at 40934). It does not cover this. The folder is a Farhelm-made checkout replaced by a different one, so the
refusal comes from the earlier checkout identity check (`recover_checkout_destination`, `core.rs:10766`), not from the
two checks above; the launch program does not exist (`dummy_exe`, `core.rs:19645`), so no agent is running; and it
asserts the generation, not that anything stayed alive. No other test in tests/e2e or the supervisor's service tests
restarts a session after its directory was removed, renamed, repointed or made unenterable; the remaining unit tests
call `ensure_cwd_identity` directly or go through create. Other live refusals are checked (an invalid edited launch at
`restart_with_resume.rs:851`, missing Grok records at `hook_identity.rs:4229`), but they do not fix where the directory
check sits. Directly integrated agents have their own copy of the checks (`core/direct_agents.rs:3356-3360`), and no
test of that refusal was found either. The same rule says Delete still works; no cited test deletes after the directory
vanished, though the non-test Delete code in `service/teardown.rs` does not mention the working directory, so that half
is low risk.

Verify: read the two tests and the order in `restart_session_named`.

Fix: with a live agent and stop consent, remove (and separately repoint) the directory, expect the refusal, and assert
the same agent pid is alive and the generation unchanged; then Delete the session in the vanished case. All from source;
nothing was run.

Reviewer's suggested bucket: other, a test gap with no product defect today.

Confidence: confirmed.

Possible cover: R-2S528 lists 'review' beside its tests. The Restart with refusals for a launch kind, agent type or
missing conversation have the same kind of gap in different tests (`assert_restart_with_refused`,
`restart_with_resume.rs:588`).
