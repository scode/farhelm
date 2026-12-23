# The retired-run test cannot tell one status change from two

Reviewed commit: e734645f07093eba5de0e895f525f62ace42e65b

## TLDR

No user effect today. A test promises to catch a brief moment in which the session is shown as ended with outdated
details, but it cannot catch that.

## Details

Bucket: `other`. A test gap over correct code.

From the trailing review of `02a74e952997cc98d1e886eb6f45f1ea7fd79321..e734645f07093eba5de0e895f525f62ace42e65b` (run
`49f55b64-44ef-47fe-afb9-c8dfd78b50e8`, Claude Code `claude -p`, `claude-opus-5-6` at medium effort under
`persistent-review`). Source and contract analysis only. Line numbers are at the reviewed commit.

### Reviewer record `direct-restart/f4`

The test that a retired run's final status and its gone link arrive in one change would also pass if they arrived in two

Location: `crates/farhelm-supervisor/src/direct_agent/runtime/tests.rs:2760` (findings log line 9).

Commit: cd184f7cad57d324c0ff3b4d7e866057acf0e2c5

Details: retiring_a_run_publishes_its_final_status_with_the_link specifies 'One change of the status then carries both
the gone link and the run's final status'. It subscribes, calls retire(), asserts has_changed() and compares the value
read afterwards. A watch channel keeps only the latest value, so a retire() that published the link first and the core
status in a second update would pass. a_reader_woken_by_a_gone_host_never_finds_its_run (tests.rs:2831) does not cover
it: its waker looks only at state.core, and under the state lock it reads as out of reach. DirectAgentHandle::status()
takes no state lock, so readers that use only the status (session list, ticker) could see such an intermediate value.
The current code is right: retire() (runtime.rs, one send_modify) sets both together. The test does fail for the other
half of its claim, a final status that is not published at all.

Verify: read the test with two send_modify calls in mind.

Fix: record the status inside a waker, as SeenWhenWoken does, and assert that the first wake already shows both; or drop
'one change' from the specification.

Suggested bucket: other. A test gap over correct code. Confidence: confirmed by source.

possible_cover: none.

proposed_drop: none
