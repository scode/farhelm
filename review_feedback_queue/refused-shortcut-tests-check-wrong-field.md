# Tests that a refused template shortcut changes nothing check a field that template never sets

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

Nothing is wrong for users today. Farhelm promises that a template that cannot be applied changes nothing. Three tests
for the quick-launch shortcut and the number keys would still pass if the refused template's command had been put into
the New form.

## Details

Bucket: `other`. Test defect; the code is correct today.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer record `gui-templates-2/f2`. Source and contract analysis only, unless the text says
otherwise.

Location: `crates/gui/farhelm-gui/src/templates/dispatch_tests.rs:570`

The refused template `nowhere` (dispatch_tests.rs:213-219) is runs_true() plus an unknown host: it sets the kind, the
command `true`, a YOLO answer and the host, never a folder. (1) a_refused_mark_opens_new_unchanged_with_the_refusal
(561-574) says New opens 'on its prefill (the folder untouched)' and asserts !text.contains("/srv") (570-573), which
only `partial` could ever paint. (2) presses_apply_to_the_open_launcher_in_order, 'the refused press changed nothing'
(1365-1375), checks only that partial's folder is still there. (3) The number-key twin (2406-2427) checks the same
folder. What a partial application would change (the Command tab, the command text, YOLO) is looked at in none of them.
R-2CBD0 names the first as its enforcement ('all or nothing'), and R-QR5S8 says a refused batch changes nothing. The
fold itself is covered by apply_tests.rs::a_refusal_anywhere_in_the_batch_leaves_the_draft_unchanged, so what is
unchecked is the dispatcher's own path (dispatch.rs:423-441 and Launcher::apply_now). check_retired_shortcut in the same
file shows the right check: shown_draft(cx).command.command.is_empty().

Fix: assert on shown_draft (tab, command, host) in all three.

Confidence: confirmed by source.
