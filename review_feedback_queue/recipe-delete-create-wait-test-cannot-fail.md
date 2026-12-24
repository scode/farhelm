# The test that recipe deletion waits for an outstanding sandbox create would pass without the wait

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

Nothing goes wrong for the user today. A safeguard against losing track of a billed sandbox while a recipe is being
deleted has a test that cannot notice its removal.

## Details

Bucket: `other`. Test gap; the shipped code keeps the create.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer record `helm-tensorlake-3/l8`. Source and contract analysis only, unless the text says
otherwise.

Location: `crates/farhelm-helm/src/tensorlake/prepared_tests.rs:616`.

`delete_waits_for_preparer_create_and_durable_record` claims 'Cancellation cannot drop create while Tensorlake has
already committed the resource'. The safeguard is that `create_preparer` awaits `create_sandbox` directly instead of
through `prepare_remote`, which stops on cancellation (`crates/farhelm-helm/src/tensorlake/build.rs`, `prepare_remote`
and `create_preparer`). Suppose the create did go through `prepare_remote`. (1) assert!(!`deletion.is_finished()`) runs
as soon as the test sees the cancellation signal. `clean_tensorlake` sends that signal before it awaits the task and
then still has store reads and API calls to do, so on this single-threaded paused runtime the deletion cannot be
finished yet in either case. (2) The rest passes too. The fake commits the sandbox before it holds the reply
(`MemoryApi::create_sandbox`, `build_tests.rs`), and the pending marker is already stored, so the deletion's
`reconcile_preparer` looks the sandbox up by name, records and sweeps it. The waiter gets an error, the preparer was
never called, `needs_cleanup` is false and every sandbox is terminated. The marker assertions before the deletion cover
only that the marker is written first.

How to verify: wrap that `create_sandbox` call in `prepare_remote`; by source reading, every assertion still holds.

Fix: while the create is held, let the deletion run as far as it can (for example a store round trip or advanced time),
then assert that it is unfinished, the marker is still stored, and no `get_sandbox` or `terminate_sandbox` call followed
the create.

Confidence: confirmed by source reading; the changed code was not run.
