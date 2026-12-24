# Enter on a refused recent setup or template in the side column does nothing and shows no reason

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

In Replace with or Restart with, a keyboard user moves onto a grayed recent setup or template and presses Enter. Nothing
happens and nothing on screen says why. Choosing the same row through typed search explains the refusal below the field.

## Details

Bucket: `other`. Nothing is lost or launched. The reason is available as hover help.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer record `gui-launcher-search-2/f2`. Source and contract analysis only, unless the text
says otherwise.

Coverage check when recorded: R-NY78N asks for the disabled row to show the reason; it does not say how for a keyboard.

Location: `crates/gui/farhelm-gui/src/launcher/view/search/start.rs:143`

step_start_choice (start.rs:91-109) highlights disabled rows. take_start_row returns at once when row_disabled gives a
reason (start.rs:143-145) and drops that reason. take_search_row (view/search.rs:447-458) stores the same reason in
search_box.refusal and shows it. In the side column the words exist only as the row's hover help (start.rs:324-329,
361-367), which a keyboard highlight does not open; the missing Enter cap is the only visible hint. RecentRefusal::Held
at start.rs:165 is swallowed the same way.

Route: open Replace with or Restart with, press Down onto a recent setup, press Enter. A template that sets a different
host behaves the same in those modes.

Why wrong: the module docs for the field (view/search.rs:24-29) say a refusal shows below the field, and the two paths
to one choice disagree. R-NY78N asks for the reason to be shown with the disabled row but does not say how for a
keyboard.

Verify: replace_and_restart_show_recent_setups_disabled (recents_view_tests.rs:752-820) presses down enter and asserts
only that the draft is unchanged, so it neither requires nor forbids a message.

Fix: set search_box.refusal from the row_disabled reason before returning, keeping the highlight.

Confidence: confirmed from source, not run.

Possible cover: R-NY78N (recent setups shown disabled with the reason).
