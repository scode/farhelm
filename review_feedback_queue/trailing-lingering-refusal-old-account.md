# A refusal can reappear beside a new warning for another account on the same host entry

Reviewed commit: be0ae95235d55dc8931d12e6512b2c0927355b5f

## TLDR

A refusal can reappear beside a new warning for another account on the same host entry.

## Details

Source and contract review through `a0074f6bfa0191327f5153bc9e35a56e26375e58`. Check the location there as well as at
the cited change. The line numbers can differ.

Reviewer record `systemd-3/l3` at `crates/gui/farhelm-gui/src/settings/containers/lingering.rs:186`.

Confirmed the stale display route. In crates/gui/farhelm-gui/src/operations.rs:1202,1385 a refusal is stored at
completion and forget only removes a recorded failure. In settings/containers/lingering.rs:73-81,171-173,201-214 only
the numeric host matters. If an old request remains pending while a push clears the warning and another restores it
(including an unused entry retargeted to a different account), the first push forgets nothing and the old refusal
arrives beside the new command. Even a direct change between two warning commands never clears the refusal. Compare
settings/containers_tests.rs:1258, where the warning returns only after the reply. Reverse those last two events. Track
the warning instance or place across completion, suppress obsolete failures and discard entries absent from a complete
list.

Suggested bucket: other, misleading diagnostics. No new action is taken by the refusal.

Confidence: confirmed by source, no execution.

Possible cover: none

Proposed drop: none
