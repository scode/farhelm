# Grok’s slow-start test passes even if startup consumes the entire version budget

Reviewed commit: 0d704affa92ad02eedced26e91c65767cde98348

## TLDR

The regression test can miss a return of refusals after a slow login.

## Details

Source and contract review through `a0074f6bfa0191327f5153bc9e35a56e26375e58`. Check the location there as well as at
the cited change. The line numbers can differ.

Reviewer record `resume-1/l5` at `crates/farhelm-supervisor/src/launch.rs:6086-6089`.

crates/farhelm-supervisor/src/launch.rs:6051,6086-6089 gives the only slow shell a hanging version command, expecting
VersionTimedOut. If bounded_command.rs:282 used the instant of spawn plus limits.program, that deadline would already
have expired, producing the expected result. Normal successes use long limits. Add a successful version after startup
longer than its allowance for the program, or assert the fresh deadline with a controlled clock. R-XQKAZ requires
independent limits.

Suggested bucket: other, test gap only.

Confidence: confirmed by source inspection.

Possible cover: none

Proposed drop: none
