# Setup navigation test drains build and launch requests before checking for them

Reviewed commit: 6e5b37ca5b6423183ab08235e0dab403db733fc2

## TLDR

The test intended to ensure a visit to Settings cannot start billed work would miss an extra snapshot build during that
visit.

## Details

Source and contract review through `a0074f6bfa0191327f5153bc9e35a56e26375e58`. Check the location there as well as at
the cited change. The line numbers can differ.

Reviewer record `templates-1/l2` at `crates/gui/farhelm-gui/src/launcher/recipe_build_tests.rs:467`.

Source inspection resolves l2. In crates/gui/farhelm-gui/src/launcher/recipe_build_tests.rs:462-487 both navigation
steps call answer_with with |_| false (467,479). launcher/environment_launch_tests.rs:213-219,243-272 takes every queued
command, replies 200 even to POSTs and repeats until quiet. The billed check at 487 (helper at 135-140) only sees what
remains after that. Trace a build POST alongside the account reread. Its reply does not have to change focus or the
draft being asserted. Use billed at each drain and assert no billed commands there, or explicitly track build/create
paths while answering other commands.

Suggested bucket: other, test coverage only.

Confidence: confirmed by source, no runtime billing observed.

Possible cover: none

Proposed drop: none
