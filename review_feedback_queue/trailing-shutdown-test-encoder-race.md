# The shutdown timeout test races the snapshot encoder

Reviewed commit: 5e205d6e7f36279112bf3c00f8369996956f95ec

## TLDR

Likely, based on source inspection. The test may fail because shutdown won the race, or pass on a slow machine without
blocking an encode.

## Details

Source and contract review through `a0074f6bfa0191327f5153bc9e35a56e26375e58`. Check the location there as well as at
the cited change. The line numbers can differ.

Reviewer record `create-2/f3` at `crates/farhelm-supervisor/src/service/core/tests/failed_creates.rs:1496–1528`.

The fixture at 158–166,201–219 waits for the agent report after echoing output but not for the terminal runtime to
consume it and enter EncodeGate. If shutdown runs first, the 15 s assertion can fail despite correct behavior. Elapsed
create time and !expired do not establish entry (hosts/terminal.rs:1072–1085). Hold confirmation until the gate reports
entry and time the wait from there. Confirmed the missing ordering at hosts/terminal.rs:3262–3269 where the runtime
selects between output and control. EncodeGate::wait_entered at 1119 provides the necessary observation.

Suggested bucket: other, test reliability

Confidence: likely, dependent on scheduling, not observed

Possible cover: none

Proposed drop: none
