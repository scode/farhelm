# Failed-create cleanup omits the shell hangup required by the sweep contract

Reviewed commit: 5e205d6e7f36279112bf3c00f8369996956f95ec

## TLDR

A failed Bash or Zsh start can escalate to a forced kill without first giving the shell its usual hangup.

## Details

Source and contract review through `a0074f6bfa0191327f5153bc9e35a56e26375e58`. Check the location there as well as at
the cited change. The line numbers can differ.

Reviewer record `create-2/l12` at `crates/farhelm-supervisor/src/service/core.rs:17072`.

Under crates/farhelm-supervisor/src/service, core.rs:17051–17095 builds ScopeUnits::recorded without with_main_launch.
sweep.rs:1302–1314 defaults hangup_main to false, so the AgentOnly sweep (1187–1196) and scope (1860) omit the
main-shell signal. The host is ended only after that sweep (core.rs:17016–17019). Compare R-W2K13
sweep/INTERNALS.md:24–25. Pass the launch to rollback or narrow the module rule if unpublished starts are intentionally
exempt. This is a preexisting omission preserved in the refactored path.

Suggested bucket: other, internal signal policy discrepancy, no established user input before publication

Confidence: confirmed by source

Possible cover: R-VZ9N7 names only Stop, Stop and suspend, Delete and Replace. R-W2K13 makes the broader claim.

Proposed drop: none
