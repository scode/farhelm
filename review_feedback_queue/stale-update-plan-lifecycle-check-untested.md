# No test confirms an earlier Update plan after the host was suspended, stopped or marked for deletion

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

Farhelm promises that an Update planned while a sandbox or container was running is refused if the environment has since
been suspended, stopped or marked for deletion. The code does this today, but no test would notice if that second check
disappeared; Farhelm would then try to contact and update a machine that cannot answer or that is being deleted.

## Details

Bucket: `other`. The shipped behavior is correct; this is missing coverage of a claimed guard.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer record `helm-provisioning-4/f6`. Source and contract analysis only, unless the text says
otherwise.

Location: `crates/farhelm-helm/src/provisioning.rs:5608`

The check is `require_provisionable_lifecycle` in the Update branch of revalidate
(`crates/farhelm-helm/src/provisioning/service.rs:3405`). R-C4QBW
(`crates/farhelm-helm/src/provisioning/CONTRACT.md:282`) says Update and setup are refused 'before probing and again
before a confirmed run's preflight'. R-WP8W5 (`CONTRACT.md:284`) says both refuse a deleting environment 'including when
rechecking a plan made before the seal'.

- `stopped_or_changing_environments_refuse_update_setup_and_confirmation` (`provisioning.rs:5608`) says no 'earlier plan
  may bypass' the state. The only earlier plan it confirms is a setup plan (`start_add`); for Update it only makes a
  fresh plan.
- `a_plan_made_while_running_does_not_run_once_suspended` (`provisioning.rs`, about 5780) confirms only a setup plan.
- `a_deleting_environment_refuses_update_and_setup_before_dialing` (`provisioning.rs`, about 5707), the only test
  R-WP8W5 cites, makes fresh requests only.
- Setup is covered elsewhere: `tensorlake_add_tests.rs` `a_setup_confirmation_refuses_before_replacing_failed_progress`
  and `setup_of_a_sealed_sandbox_is_refused_before_it_takes_the_host` confirm earlier setup plans in the suspended and
  deleting states. There is no Update counterpart.

How to verify: list the callers of `start_update` and `start_automatic_update` in crates/farhelm-helm/src, plus the HTTP
update confirmations in tests; none puts the host in a Suspended, Stopped, `EnvironmentChanging` or Deleting state
between planning and confirming.

Fix: in the tests above, also plan an Update while the host is connected, change the state, confirm it, and assert that
the run fails with the remedy, with no further probe and no operations.

Confidence: confirmed by source; not demonstrated by removing the check and running the tests.
