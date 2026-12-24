# The test that a second quick-launch press starts nothing would pass if it started another launch

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

Nothing is wrong for users today. While a quick launch is being prepared out of sight, pressing the shortcut again must
not start a second one. The test that says so would not notice if it did.

## Details

Bucket: `other`. Test defect; the guard works today.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer record `gui-templates-2/f4`. Source and contract analysis only, unless the text says
otherwise.

Location: `crates/gui/farhelm-gui/src/templates/dispatch_tests.rs:1125`

presses_during_a_preparation_wait_and_its_result_respects_the_moved_on_rule documents that 'another shortcut or the
sequence prefix must not start a second one'. For the second chord it asserts only !any_open (1125-1126), before the
catalog read is answered. A preparation draws nothing until that read answers, as the test's own first premise says, so
this holds whether or not a second one started. The later steps do not tell them apart either: `partial` sends no
create, and after the 'x' press a replacing preparation would also end behind the one LaunchNotStarted notice. The guard
itself is right today: on_page (dispatch.rs:400-404) and prepare_unseen (launcher/view.rs:365) both ask
quick_launch_available, which is false while the slot holds a launcher. The prefix, New and Replace with steps of the
same test do check their claims.

Fix: count the catalog reads (one after both presses), or move the mark to another template before the second press and
check which one the launcher holds.

Confidence: confirmed by source; not run.
