# A notification's full time reads 'Last activity', although it is when the notice was recorded

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

Hover a notification's age in a session's notification list, or read it with a screen reader, and it says 'Last activity
2025-07-02 01:57:58'. That is the time the notification was recorded. The session may have been active since, so the
words state something false about it. For the screen reader this label replaces the visible '2m ago'.

## Details

Bucket: `other`. Misleading wording that no action depends on.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer record `gui-misc-2/f2`. Source and contract analysis only, unless the text says
otherwise.

Coverage check when recorded: R-ACM8Z (`CONTRACT/notifications-notices.md`): 'The full time is available on the entry
the same way the row's activity age has it.' That covers how the time is reached, not calling it the session's last
activity.

Location: `crates/gui/farhelm-gui/src/notices_bell.rs:636`.

entry() calls `age::of`(notification.at, ...) and uses age.full as both the StatusMark's accessible name and its hover
help (`notices_bell.rs`, the .children(`age::of`(...)) block). `age::of` is the session row's helper and always formats
'Last activity {stamp}' (`crates/gui/farhelm-gui/src/session_list/age.rs:51-52`). `age.rs` already splits out relative()
'so other views can supply their own wording', which this list does not use. The test
`entries_are_newest_first_with_new_ones_set_apart_and_resolved_greyed` asserts the wrong words ('Last activity
2025-07-02 01:57:58' for entry 5), so it pins the defect.

Verify: read the two places above. Fix: build the entry's help from `local_time::stamp` with words such as 'Recorded
`<time>`' or the bare time, and update the test.

Confidence: confirmed from source.

Possible cover: R-ACM8Z (`CONTRACT/notifications-notices.md`): 'The full time is available on the entry the same way the
row's activity age has it.' That covers how the time is reached, not calling it the session's last activity.
