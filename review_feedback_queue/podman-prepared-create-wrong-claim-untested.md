# No test tries to record a container for a host whose claim names another machine or account

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

Before creating a container, Farhelm checks that the host still owns the exact machine and account that was approved.
The test that says it covers this only tries a host with no recorded ownership at all, so a check that accepted
ownership of the wrong account would still pass.

## Details

Bucket: `other`. A test gap; the shipped check is correct and a second identity check guards each command.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer record `helm-config-2/f3`. Source and contract analysis only, unless the text says
otherwise.

Location: `crates/farhelm-helm/src/store/podman.rs:1140`.

`pending_login_and_selected_facts_are_admitted_atomically_before_send` says the write must reject 'a place without the
selected machine and account'. Its only such case (`store/podman.rs:1140-1146`) runs before any claim exists. The next
call uses the matching claim, and the third is refused for its stale binding. Dropping 'claim.machine_id = ?15 AND
claim.uid = ?16' from the EXISTS in `set_podman_prepared_create` (`store/podman.rs:567-570`) leaves all three outcomes
the same. No other test calls it with a differing claim (the only other test caller, `environment/podman/tests.rs:615`,
uses the matching one), and none asserts the caller's refusal 'the container binding changed before create'
(`environment/podman.rs:1528`). In production the engine-side identity proof on each command is a second guard, so this
is not the only protection. The code is correct today.

Fix: claim the place for another uid first and expect false for the selected identity.

Confidence: confirmed from source; nothing was run.

Possible cover: none.
