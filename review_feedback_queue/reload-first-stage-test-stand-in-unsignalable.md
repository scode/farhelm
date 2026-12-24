# The test that a supervisor start ends no running launch uses a process the code never signals

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

One rule says that starting the supervisor must not wait for, or end, a session launch that is still in progress. The
test for that rule would keep passing if a change broke it. Nothing is wrong for users today.

## Details

Bucket: `other`. A test that cannot fail for its stated reason; the production code is correct.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer record `sup-core-direct-3/l7`. Source and contract analysis only, unless the text says
otherwise.

Location: `crates/farhelm-supervisor/src/service/core/tests/direct_agents.rs:7032`. From reading the source; nothing was
executed.

`a_reload_leaves_an_unconfirmed_launch_whose_first_stage_still_runs` records a plain `sleep 600` as the first stage,
then asserts that the launch was not adopted and that the process still runs ('the start signalled nothing', R-7NVTN).
The reload gets this right by passing `end_starter` = false (`service/core/direct_agents.rs:532`). Suppose it passed
true. `fence_starter` (`service/core/host_launch.rs:1073`) would wait out `STARTER_WAIT` and call `terminate_verified`,
which refuses with NotThisHost any process whose command line does not end in `--socket <the recorded socket>`
(`hosts/process.rs:166`, 529). `sleep 600` never matches, so it would survive, the lookup would be Unresolved, and the
launch would stay unadopted: both assertions still pass. The added wait would not fail the test either, since nothing in
it bounds the start or watches the `launch_starter_waiting` seam. The sibling test
`a_restart_with_no_runtime_settles_the_rows_own_launch_first` explains this check and builds its stand-in to match it.

The test does still catch a reload that adopts the host while the first stage runs.

How to verify: compare the stand-in's arguments with `names_socket`. A mutation of line 532 to true would show it; I did
not run one.

Fix: use the sibling's stand-in, a shell loop whose arguments end in `--socket <socket>`, and assert through the
`launch_starter_waiting` seam that the start waited for nothing.

Suggested bucket: other; a gap in a test, with correct production code. Confidence: confirmed from source, not by
mutation.

Possible cover: none
