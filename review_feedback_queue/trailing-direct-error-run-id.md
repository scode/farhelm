# Protocol contract overstates when a retained direct Error supplies a run ID

Reviewed commit: 5e205d6e7f36279112bf3c00f8369996956f95ec

## TLDR

A consumer expecting an ID on every failed direct session would reject valid rows.

## Details

Source and contract review through `a0074f6bfa0191327f5153bc9e35a56e26375e58`. Check the location there as well as at
the cited change. The line numbers can differ.

Reviewer record `create-2/l10` at `crates/farhelm-proto/CONTRACT.md:530`.

R-399SH lines 530–540 state that a direct Error carries and keeps a hexadecimal identity. The new
crates/farhelm-supervisor/src/service/core/tests/failed_creates.rs:411–412 requires none on a retained direct error,
even though agent_ended is true. service/status.rs:352–353 derives it only from a runtime. Clarify the existing optional
case in R-399SH and crates/farhelm-proto/src/lib.rs:1012–1015, preserving an ID when known and explaining the no-runtime
case. This preexisting overstatement now applies to the newly retained rows. Additional contract evidence:
crates/farhelm-supervisor/src/service/sweep/CONTRACT.md R-JGQCF explicitly says retained refusals without a host have no
run to identify. Align R-399SH with this exception.

Suggested bucket: other, contract inconsistency only

Confidence: confirmed by source inspection

Possible cover: none

Proposed drop: none
