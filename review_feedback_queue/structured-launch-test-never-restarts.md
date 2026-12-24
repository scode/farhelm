# The test that launch choices survive a restart never restarts anything

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

A test whose name and description say an agent's chosen model, effort and permissions are kept across a restart never
restarts anything successfully, so it cannot catch a restart that loses them.

## Details

Bucket: `other`. Test gap only: the product code is correct today, and test defects are `other`.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer record `e2e-sessions-2/f2`. Source and contract analysis only, unless the text says
otherwise.

Location: `crates/farhelm/tests/e2e/structured_launches.rs:1078`.

`structured_launches_forward_to_ready_processes_and_survive_a_fresh_generation` (line 1078) is documented as 'A
structured choice remains one intent across process generations' (line 1068), and the module header (lines 3-9) says the
module 'starts a later process generation from the same frozen bundle when Restart is available'. The body, which ends
just after line 1235, creates default and explicit sessions, and its only Restart calls are `assert_restart_refused`.
The generation 2 it reads for explicit cases is the fixture wrapper's launch counter across two sessions (comment at
line 1181). Successful restarts with structured choices exist elsewhere for Claude (`wrapper_launch.rs`,
`a_structured_agent_wrapper_forwards_start_resume_and_environment`; `restart_with_resume.rs`,
`restart_with_claude_yolo_updates_live_and_future_restarts`) and Codex (this file's effort/trust and Guarded profile
tests). `hook_identity.rs` does restart Muse (`two_level_resident_wrapper_captures_and_resumes`, line 1134), Antigravity
(`antigravity_manual_hook_captures_and_restart_passes_the_conversation`, line 1239) and Grok Build
(`grok_build_restart_keeps_same_folder_sessions_independent`, line 4059), but every one is a command launch built with
`declared_command`, whose resume text the test itself writes, so none exercises a stored model, effort or permission
choice.

Fix: bind a conversation as `restart_onto_codex_thread` (line 1362) does and restart the explicit Muse, Grok Build and
Antigravity sessions, or rename and re-document the test.

Reviewer's suggested bucket: other; a coverage claim, no product defect established.

Confidence: confirmed for what this test does; likely for the per-agent gap across the suite (remaining files were
searched by name, not read).

Possible cover: none known.
