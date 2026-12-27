# Spawn test rejects the permitted waiting notice if the mock takes two seconds

Reviewed commit: 4a567706fb8dc330142b5ad4aae9cba29337d1ae

## TLDR

On a slow test machine the CLI can behave exactly as promised yet fail the new test for ignoring --parent.

## Details

Source and contract review through `a0074f6bfa0191327f5153bc9e35a56e26375e58`. Check the location there as well as at
the cited change. The line numbers can differ.

Reviewer record `create-1/l3` at `crates/farhelm/tests/spawn_cli.rs:450`.

crates/farhelm/tests/spawn_cli.rs:363–451 runs a real child and mock and now demands empty stderr.
crates/farhelm/src/agent_client.rs:471–477,530–557 races the entire exchange against a two-second timer. A delayed mock
thread can therefore cause the required approval notice before a successful response. Further source verification
confirms the timing window. crates/farhelm/src/agent_client.rs:413–431 sends Create, which
crates/farhelm-proto/src/lib.rs:2903–2925 classifies as able to wait. The mock allows six seconds
(crates/farhelm/tests/cli_support/mock_supervisor.rs:52–55) and the child ten (cli_support/mod.rs:17–19). The analogous
check at spawn_cli.rs:547–550 predates this change. Compare spawn_cli.rs:455–493, which explicitly expects this line.
Check by tracing the timer and mock response. Allow only empty stderr or exactly the single normal notice, retaining the
request and stdout assertions, or test flag-specific silence separately from the timed exchange.

Suggested bucket: other, test-only false failure.

Confidence: confirmed by source for that schedule, no observed flake or execution.

Possible cover: R-B227N requires the notice. None for the test failure.

Proposed drop: none.
