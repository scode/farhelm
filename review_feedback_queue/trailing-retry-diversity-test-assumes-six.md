# The retry diversity test assumes six different clock readings in a tight loop

Reviewed commit: 898326a6fe487101fd8163479bc446f3a873c01b

## TLDR

The records tests can fail on a coarse clock even if the command samples the clock afresh every time.

## Details

Review agent-4/l3 at 898326a6fe487101fd8163479bc446f3a873c01b

xtask/src/records/retry.rs:115-118,141-145,236-248. The callback only inserts into a set. No lower bound on elapsed time
guarantees six distinct clock values across 50 calls. Repeated timestamps necessarily yield identical waits. Inject a
deterministic time source and assert one draw per temporary failure, retaining the deterministic range test at 251-260.

Suggested bucket: other, test reliability. Confidence: likely, no occurrence on a supported worker established. Static
analysis only.

Possible coverage: none
