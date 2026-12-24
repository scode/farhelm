# The test that a restarted session drops "stopped by user" never records the new run's exit

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

After a user stops a session, restarts it and lets the new run finish by itself, Farhelm must not say the user stopped
the new run. The test's last step, which it describes as the previously untested part, does not run the code that could
get this wrong.

## Details

Bucket: `other`. Test gap only: the product code is correct today, and test defects are `other`.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer record `e2e-sessions-3/f7`. Source and contract analysis only, unless the text says
otherwise.

Location: `crates/farhelm/tests/e2e/restart_under_concurrency.rs:490`.

`stop_then_restart_then_natural_exit_carries_no_stale_annotation` (`restart_under_concurrency.rs:490-554`) names the
risk as a stale-generation observation: generation 0's exit or annotation reported late and restored onto generation 1.
Observations are recorded only by the ticker, Stop or reload (`crates/farhelm-supervisor/src/service/ticker.rs`
`observe_entries`; `service/listing.rs` `list_all` commits nothing). This harness runs no ticker, and after generation 1
exits the test only polls listings through `wait_for_exit_code`. It never calls `reconcile_for_test` or reloads. A
listing of a dead terminal whose recorded outcome is still Running always returns no annotation
(`service/status.rs:359-374`, the `_ => (None, None)` arm). So the last assertion can fail only if the restarted entry
already held the old annotation in memory, which the earlier `restarted.annotation == None` assertion checks. Two other
tests share this root cause (no ticker and no reconcile):
`exec_that_succeeds_and_exits_126_or_127_is_exited_never_error` and
`a_list_polling_through_a_stop_never_erases_the_annotation`. Coverage elsewhere: the generation fence is unit-tested by
`store.rs:17984` `a_stale_generations_observation_is_dropped`, and the clearing of the annotation by `store.rs:17670`.

How to verify: read those paths.

Fix: call `reconcile_for_test` after generation 1's agent is dead, then assert the listing and the stored outcome. That
covers the ordinary recording; a late generation-0 observation still needs the store test. Source conclusion only;
nothing was executed.

Reviewer's suggested bucket: other, at the low end.

Confidence: confirmed by source reading.

Possible cover: none; no spec rule cites this test.
