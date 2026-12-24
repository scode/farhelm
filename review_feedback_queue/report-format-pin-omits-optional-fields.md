# The test that pins the report file format leaves out three optional fields

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

Nothing is wrong for users today. Report files are exchanged between different Farhelm versions during an update, and
the test meant to keep their format fixed does not cover three of the fields. A rename could ship unnoticed, and reports
that cross the update could then lose their transcript evidence or their mark that they came from a sub-agent.

## Details

Bucket: `other`. A test gap; the format is correct today.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer record `sup-status-2/f3`. Source and contract analysis only, unless the text says
otherwise.

Location: `crates/farhelm-supervisor/src/hook_report.rs:1017`.

the_report_file_shape_is_pinned (crates/farhelm-supervisor/src/hook_report.rs:1017-1045) says the JSON shape, field
names included, 'is exactly this', and R-HP63B and R-1Q22S name it as their enforcement. Its fixture comes from report()
(906-918), which sets transcript_path, agent_id and ancestry_ended to None; all three are skip_serializing_if =
Option::is_none (hook_report.rs:147-160), so the expected JSON never contains them. They are also serde(default) and
HookReport has no deny_unknown_fields, so after a rename the reader silently takes an older writer's value as absent
instead of failing. For agent_id that means check_hook_report (service/report_files.rs) sees None and does not refuse a
marked sub-agent report on that check. The hook already refuses such payloads itself, so this is a second line of
defense. For transcript_path, Codex and Antigravity admission loses the exact file it verifies. A search of crates/ for
these names in raw report-file JSON found no other test pinning them; the other uses are vendor payloads given to the
hook, or HookReport values built in Rust, which follow a rename. The pin also checks serialization only, not that a
stored version-1 document still decodes.

Fix: give the pinned fixture values for every field, and add a literal version-1 document that must decode to the same
values.

Suggested bucket: other, a test gap; the format is correct today. Confidence: confirmed from source; not executed.
