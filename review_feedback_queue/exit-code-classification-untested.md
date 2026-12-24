# The test that exit codes 126 and 127 are not launch errors never runs the classifier

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

Farhelm promises that a program that ran and exited with code 126 or 127 shows as exited, not as a failed launch. The
test the spec cites for this checks the session list before the only code that could get it wrong has run, so such a
mistake could ship unnoticed.

## Details

Bucket: `other`. Test gap only: the product code is correct today, and test defects are `other`.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer record `e2e-sessions-3/f4`. Source and contract analysis only, unless the text says
otherwise.

Location: `crates/farhelm/tests/e2e/launch_sentinel_error_status.rs:226`.

`exec_that_succeeds_and_exits_126_or_127_is_exited_never_error` (`launch_sentinel_error_status.rs:225-256`) creates
`sh -c 'exit <code>'` under harness() and calls only `wait_for_exit_code`, which polls `list_sessions` and returns at
the first matching Exited (`crates/farhelm/tests/e2e/harness.rs:1826-1862`). Listings never read launch artifacts or
classify launch errors (`crates/farhelm-supervisor/src/service/listing.rs`, `list_all` docs: 'launch-error
classification ... may therefore lag'). That classification runs in `observe_entry` (`service/status.rs:856`), called by
the ticker, by Stop, or by reload. In-process harnesses start no ticker and must call `reconcile_for_test`
(`service/core.rs:17230-17245`); this test never does, nor restarts the supervisor. So a classifier that turned code 126
or 127 into Error would not be seen. The sibling `command_shell.rs` test for a missing program reconciles first and says
why ('so an unread sentinel cannot masquerade as a plain dead terminal'), and
`missing_opencode_only_exits_once_the_model_guard_runs` (`structured_launches.rs:2290`) also checks a 127 after
reconciling, through `failed_launch` (2237). Both are 127 from a shell that could not find a program. A text search for
126 and 127 found no test that classifies a 126, or a program that ran and chose either code. Related weaker case: in
`restart_under_concurrency.rs` `a_stale_generation_zero_sentinel_cannot_taint_generation_one`, the first of its two
checks (`live_read`) also lists without reconciling, so it proves nothing about sentinels; its second check, after a
reload, is real.

How to verify: read those paths.

Fix: call `reconcile_for_test` after `wait_for_dead_agent`, then assert the listed status and the stored outcome; add
the same call before `live_read`. Source conclusion only; nothing was executed.

Reviewer's suggested bucket: other. Test gap; the current classifier does not use exit codes to decide
(`service/launch_artifacts.rs:188` onward), so no product defect is shown.

Confidence: confirmed by source reading.

Possible cover: none. R-158VX, R-0WZW2 (`CONTRACT/session-creation.md:720-740`) and R-HWJTJ
(`crates/farhelm-supervisor/src/launch/CONTRACT.md`) cite this test as enforcement.
