# No test checks that explicit YOLO is dropped by switching through a default-YOLO agent and back

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

Farhelm promises that choosing YOLO on one agent, switching to an agent that is always or by default YOLO, and switching
back shows the first agent's guarded default again. The test listed as guarding this never tries it, so a change that
brought YOLO back silently could pass that test. The behavior is correct today.

## Details

Bucket: `other`. A test gap; the behavior is correct.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer record `proto-launch-1/l5`. Source and contract analysis only, unless the text says
otherwise.

Coverage check when recorded: R-05AM3 states the behavior and names the test; it does not cover the gap.
(crates/farhelm-proto/src/launch/CONTRACT.md R-05AM3)

Location: `crates/farhelm-proto/src/launcher.rs:1733`.

R-05AM3 (`crates/farhelm-proto/src/launch/CONTRACT.md`) has one `enforced_by` entry,
`custom_templates_and_harness_switches_preserve_the_permission_contract`
(`crates/farhelm-proto/src/launcher.rs:1733-1793`). It starts from Claude with Custom and makes single switches to
Codex, Goose and Grok Build, asserting only that Custom and its words are gone. No step holds YOLO and nothing switches
back. The nearest coverage is the GUI's `a_default_yolo_does_not_follow_to_the_next_agent`
(`crates/gui/farhelm-gui/src/launcher/draft_tests.rs:460`), which covers only the second leg, from a fresh draft with no
earlier explicit YOLO. The code is `launcher.rs:178-182`.

Fix: add Codex with explicit YOLO -> Goose/Pi/OpenCode -> Codex expecting Guarded, and name it in the rule.

Confidence: confirmed from source for the named test; other tests were searched only in `draft_tests.rs` and
`launcher.rs`.

Possible cover: none.
