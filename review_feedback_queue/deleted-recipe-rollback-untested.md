# The test for a recipe deleted while adding a sandbox never reaches the rollback it claims to guard

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

Farhelm registers a new sandbox host, checks once more that its recipe still exists, and removes the host if it does
not. The test that says it protects this check would still pass if the check and the cleanup were deleted. A regression
could leave a host for a missing recipe in the list and go on to billed work.

## Details

Bucket: `other`. Test gap; the shipped code does the check and the rollback.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer record `helm-tensorlake-5/f3`. Source and contract analysis only, unless the text says
otherwise.

Location: `crates/farhelm-helm/src/provisioning/tensorlake_add_tests.rs:4350`.

`a_recipe_deleted_while_its_creation_plan_is_offered_refuses_and_registers_nothing`
(`tensorlake_add_tests.rs:4350-4409`) says 'The helm registers the new host before it checks the recipe again, so
without that check (or its rollback) Create sandbox would register a host'. It deletes the recipe before calling
`start_add`. `start_tensorlake_add` reads the recipe row before registering and refuses there
(`crates/farhelm-helm/src/provisioning/tensorlake_add.rs:1062-1067`). Registration, the second check and the rollback
(`remove_host_row`, `stop_actor`, `forget_cache_lock`) at `tensorlake_add.rs:1089-1106` are never reached. Both refusals
use the same sentence, so the text assertion cannot tell them apart. The other user of this path,
`recipe_cleanup_excludes_add_registration`, stops at the earlier `is_deleting` check. R-QTTKZ (a failed registry handoff
rolls the row back) is enforced by review only. Verify: remove the second check and its rollback; by reading, the test
still passes. Fix: a test gate between the first read and registration that deletes the recipe there, plus a failing
registry sync case, and a corrected docstring.

Confidence: confirmed from source; the test was not run.
