# A failed process lookup can pass the new Codex helper cleanup test

Reviewed commit: 4ef2ac63c64b516487d49fa5fc4c1cd44dff5372

## TLDR

A failed inspection can hide a helper left running by a failed Codex launch in the regression suite.

## Details

### Source from `agent-setup/f1`

Change under review: f98524fcd461dafabb9dc396ef95ab2dce732bee

Location: `crates/farhelm-supervisor/src/bounded_command.rs:1090`

crates/farhelm-supervisor/src/bounded_command.rs:1063-1090 reads the pid from the wrapper, then uses wait_terminated
(831-841). The existing terminated helper (820-827) accepts empty stdout from ps without checking diagnostics or status.
An invocation error with empty stdout therefore satisfies the new test even if cleanup did nothing. The PID file proves
the shell issued the background command, not that ps works. Require a positive control for the process lookup and reject
diagnostic failures while accounting for ps returning nonzero for no match.

Suggested bucket: other, test evidence only. Confidence: confirmed from source, no observed tool failure.

Possible cover: none

Proposed drop: none
