# A process-cleanup test's agent never carries the marker the test is about

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

One test says it checks that Stop ends an agent that carries another terminal tab's marker, which happens when Farhelm
is run inside a Farhelm tab. The launch removes that marker before the agent starts, so the test cannot fail for the
reason it gives. A second test says it checks that Stop follows a wrapper script down to the agent, but the agent would
be found without that too.

## Details

Bucket: `other`. Test gap only. No product defect is shown.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer records `e2e-hosts-3/l3` and `e2e-sessions-3/f3`. Source and contract analysis only,
unless the text says otherwise.

Narrowed by plan `require-systemd-linux`. The finding also covered several tests that left systemd scopes on, so the
process sweep they describe never ran on a machine with a user manager. The end-to-end harness now runs without scopes
unless a test asks for them, which settles that part.

### Stop of an agent with an ambient tab marker (`marker_model.rs`)

`an_agent_wearing_an_ambient_tab_marker_and_its_own_tab_are_stopped` sets `FARHELM_TAB_ID` through `launch_env` and says
it would catch a return to the exclusion-based design, under which a process with a tab marker escaped Stop. The launch
shim builds the agent command with `launch_child_command` -> `preparation_child_command` ->
`scrub_preparation_authority`, which calls `env_remove`(TAB_ID_ENV_VAR) (`crates/farhelm-supervisor/src/launch.rs`). The
agent and its reparented daemon therefore carry only the session and agent markers, and an exclusion-based sweep would
claim them too. Only the process before that exec carries the ambient marker, and the test waits for FAKE-AGENT READY
before Stop. The test does not assert the agent's environment.

How to verify: read those paths.

Fix: either test a process that really carries this session's agent marker plus a foreign tab marker (a MarkedDecoy
variant), or assert the scrub itself on the running agent's environment and correct the docs. Source conclusion only;
nothing was executed.

Confidence: confirmed by source reading. `sweep.rs` has unit tests of marker parsing and target selection, so the
selection rule is not wholly untested. `crates/farhelm-supervisor/src/service/sweep/INTERNALS.md` cites this test as
enforcing R-2YZEB (marker selection per operation), beside the `sweep.rs` unit test. The agent-side scrub itself is
asserted by a unit test, `launch.rs` `agent_command_injects_the_spawn_contract`.

### Stop of a wrapper session (`wrapper_launch.rs`)

`stopping_a_wrapper_session_reaps_the_wrapper_and_the_agent` says it asserts four levels because checking fewer 'would
let a sweep that stopped descending' pass. The sweep finds these processes by their marker as well as by walking down
from the terminal's process, so a sweep that stopped descending may still pass.

Fix: give one level an environment without the marker, or correct the docs.

Confidence: likely. The reviewer said only that the test may not isolate the walk; nothing was executed.

Possible cover: none.
