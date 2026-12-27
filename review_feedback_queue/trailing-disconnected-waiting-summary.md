# Waiting summary would show a pending form as Waiting even after losing the host

Reviewed commit: bfea031de4981811edc7542549eb7e87f08886fb

## TLDR

Following the product summary literally could show a disconnected session as waiting for an answer that the user cannot
deliver.

## Details

Source and contract review through `a0074f6bfa0191327f5153bc9e35a56e26375e58`. Check the location there as well as at
the cited change. The line numbers can differ.

Reviewer record `questions-3/l12` at `CONTRACT/harness-antigravity.md:63`.

R-CGZ9J at CONTRACT/harness-antigravity.md:63-64 says “exactly while” the form waits.
CONTRACT/notifications-alerts.md:130-131 repeats it. But the same commit’s R-CGZ9J detail at :217-220 expressly gives an
unreachable agent precedence. A reconnecting host can still have an unanswered form in its retained state.
crates/farhelm-supervisor/src/direct_agent/runtime/tests.rs:3817-3824 checks precisely this situation, and
runtime.rs:2755-2768 returns Unknown before considering waiting. Qualify the summary and sound description with the
live, reachable condition and precedence of terminal statuses per R-N0Z5E.

Suggested bucket: other, spec contradiction. Runtime already honors the detail.

Confidence: confirmed by source.

Possible cover: The absolute was inherited for permissions, extended to forms in this commit.

Proposed drop: none
