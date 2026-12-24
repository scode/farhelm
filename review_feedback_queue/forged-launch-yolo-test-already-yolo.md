# The YOLO guard's test for forged command lines never reaches the command-line comparison

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

One test is meant to prove that an agent cannot copy a session whose harmless-looking choices hide a command that skips
permission prompts. Its example already counts as skipping them by its choices, so the test would not notice if that
protection were removed. The protection works today.

## Details

Bucket: `other`. A test gap; the behavior is covered by two other tests.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer record `helm-sessions-1/f3`. Source and contract analysis only, unless the text says
otherwise.

Location: `crates/farhelm-helm/src/yolo_guard.rs:360`

`the_agent_rule_vouches_only_for_launches_farhelm_composed` (`crates/farhelm-helm/src/yolo_guard.rs`, the test that
starts at about line 360) says it refuses a launch 'with the same choices but different command lines'. It compiles a
Claude selection with permissions: None, and compiling records Guarded in the composed launch. The forged launch is then
built from the original, uncompiled selection, still permissions: None. `LaunchHarness::stored_permission`
(`crates/farhelm-proto/src/launch.rs:695-704`) reads a missing permission as YOLO, so forged.yolo() is Some(true), and
`check_agent_wrapper`'s first condition, launch.yolo() == Some(false), already refuses it. The recompose comparison
after it is never reached, and the asserted text 'may not start a YOLO launch' is the same for both refusals.
`old_no_flag_launches_and_their_copies_require_confirmation` in the same file pins that reading of a missing permission.

How to verify: by reading; or drop the recompose comparison and see that this test still passes (not done here).

Fix: take the forged selection from the composed launch (or set permissions: Some(Guarded)) and assert forged.yolo() ==
Some(false) as a premise. The comparison is covered by other tests:
`a_guarded_codex_copy_needs_current_start_and_resume_commands` in the same file and
`agent_clone_checks_forged_source_before_trust_normalization` in `agent_requests.rs`, both for Codex and both with an
explicit Guarded choice. R-6HYAQ and the approvals rule for R-8C1PK name this vacuous test as their enforcement.

Confidence: confirmed by source.
