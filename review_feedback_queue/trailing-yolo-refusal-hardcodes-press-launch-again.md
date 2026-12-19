# Stale YOLO refusal notes hardcode "Press Launch again" in Replace with and Restart with modes

Reviewed commit: 6add9ae0fa3031f713300ec3e064f2615a818e5d

## TLDR

When a YOLO confirmation becomes stale after host or session settings change while using Replace with or Restart with,
the refusal tells you to "Press Launch again" even though the dialog's button is "Replace", "Restart", or "Stop and
restart".

## Details

Bucket: `other`. From the trailing review of
`ff174b181d8687e1419254ed7cbb20aa3cbde200..9236782a9d43bff28bef935e336314d2cd6887aa` (run
`d6fcea25-f091-4dd0-8001-ae8a724576c1`, Antigravity CLI `agy -p`, `gemini-4-neon` at high effort under
`persistent-review`). Source and contract analysis only.

### YOLO refusal notes hardcode 'Press Launch again' even in Replace with and Restart with modes

Reviewer record `copy-launcher-and-templates/l9` (finding, log line 23); location:
`crates/gui/farhelm-gui/src/launcher/view/yolo_question.rs:382`.

- Reviewed commit: `6add9ae0fa3031f713300ec3e064f2615a818e5d` (verified present at pinned tip
  `9236782a9d43bff28bef935e336314d2cd6887aa`)
- Suggested bucket: other
- Confidence: confirmed
- `proposed_drop`: none
- `possible_cover`: none

In commit 6add9ae0fa3031f713300ec3e064f2615a818e5d, crates/gui/farhelm-gui/src/launcher/view/yolo_question.rs changed
two stale-YOLO notes to name the 'Launch' button explicitly:

1. Line 382 (`yolo_installation_refusal`): "Couldn't verify that this is still the same host. Press Launch again to
   confirm."
2. Line 501 (`Owner::stale_permanent_answer`): "Your session settings changed. Review them and press Launch again." Both
   paths are shared across all launcher modes, including Replace with (whose main button is "Replace") and Restart with
   (whose main button is "Restart" or "Stop and restart", per Launcher::verb in
   crates/gui/farhelm-gui/src/launcher/view.rs:2051-2058 and R-V600X); wake_tests.rs:637
   (`source_refusal_after_retarget`) explicitly exercises `yolo_installation_refusal` on both Replace with and Restart
   with. By contrast, hook_setup_saved in crates/gui/farhelm-gui/src/launcher/view.rs:3108-3111 interpolates
   `let action = self.verb(cx);` into `"... press {action} again."`. Verify by comparing yolo_question.rs:382,501 with
   view.rs:2051-2058,3108-3111 and wake_tests.rs:637. Fix by passing/interpolating `launcher.verb(cx)` into both notes
   (and updating matching test assertions in yolo_tests.rs).

### Provenance

Trailing code review of `ff174b181d8687e1419254ed7cbb20aa3cbde200..9236782a9d43bff28bef935e336314d2cd6887aa` (run
`d6fcea25-f091-4dd0-8001-ae8a724576c1`), Antigravity CLI `agy -p` (`gemini-4-neon` at high effort) under
`persistent-review`.

- `copy-launcher-and-templates/l9` (finding), group `copy-launcher-and-templates`, findings log line 23
