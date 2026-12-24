# A slow Restart's spinner on the sidebar row stands still

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

When a Restart takes more than two seconds, the session's sidebar row says it is restarting and counts the seconds, but
its spinner does not turn. A slow Replace's spinner does.

## Details

Bucket: `other`. Cosmetic: the spinner stands still while the elapsed seconds keep counting.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer record `gui-list-actions-1/f3`. Source and contract analysis only, unless the text says
otherwise.

Location: `crates/gui/farhelm-gui/src/session_list.rs:978`

`outcome::row_wait_line` (`outcome.rs:413-433`) draws the shared wait line for both Replace and Restart, at the spinner
step the list passes (`row.rs:618` `steps.spinner`; `session_list.rs:1013` `self.spinner.as_ref().map_or(0, ...)`). The
list holds that spinner only while `any_spinner` is true, and `any_spinner` (`session_list.rs:975-980`) asks
`waited_seconds` only for `Work::Replace`, next to Delete, Stop and environment work. `Work::Restart` is missing, so
with nothing else pending self.spinner is None and the row's icon stays at step 0; it moves only when another row
happens to hold the spinner. The field's docs (`session_list.rs:344-346`) and `row.rs:210` also name only Replace.
R-N3XXK (`CONTRACT/sessions-restart.md`): 'the sidebar row, session header and interrupted-session card share a spinner,
the host and elapsed seconds until the reply'. `restart.rs` module docs promise the row's wait 'as Replace's does'.
Verify by reading; a test would start a slow Restart from the header and check the row icon's step moves.

Fix: include `Work::Restart` in `any_spinner` (or ask whether outcome shows any wait line).

Reviewer's suggested bucket: other (cosmetic; the seconds still count).

Confidence: confirmed by source, not observed.

Possible cover: none.
