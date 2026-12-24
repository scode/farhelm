# No test checks that What's new stays closed when the user has already started typing

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

Farhelm promises that What's new never pops up over someone who has already started working. The code does this today,
but no test would notice if it stopped.

## Details

Bucket: `other`. A test gap; the behavior is correct at this commit.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer record `gui-shell-5/f2`. Source and contract analysis only, unless the text says
otherwise.

Coverage check when recorded: a_layer_does_not_open_once_the_user_moved_on (`layers_tests.rs`) covers the generic
refusal, not that this caller passes the right mark.

Location: `crates/gui/farhelm-gui/src/whats_new/tests.rs:256`.

R-8863Y (`CONTRACT/app-updates.md`) says 'If the user starts working or another prompt takes focus before highlights
arrive, the app does not show the dialog over it'. It cites
`a_late_highlights_answer_leaves_a_newly_focused_prompt_alone` and
`a_late_highlights_answer_stays_hidden_after_the_prompt_closes`. Both run `late_answer_after_prompt`
(`whats_new/tests.rs:256`), which opens a prompt with no key or click and, in the closing case, asserts !`has_moved_on`
as a premise. They therefore exercise only the `focus_layer_open` / `last_focus_layer` guard (`whats_new.rs:79-80`). The
'starts working' half depends on the mark given to `whats_new::check` (`welcome.rs`, `remaining_dialogs`) being carried
into open(.., &mark, ..) (`whats_new.rs:82`) and refused by `layers::open`. If that mark were replaced by
`Mark::take`(cx) at answer time, every test in `whats_new/tests.rs` should still pass, since none presses anything while
a lookup is pending. `welcome/tests.rs` `a_press_before_the_open_refuses_the_batch_until_a_reset` presses a key but
installs no upgrade-notes host, so no highlights lookup runs there. How to verify: read those tests, and grep
`UpgradeNotes::Show` in the crate. Fix: a third variant that sends a key while the answer is held, then asserts the
dialog stays closed and no command is sent.

Confidence: confirmed from source; the mutation was not run.

Possible cover: `a_layer_does_not_open_once_the_user_moved_on` (`layers_tests.rs`) covers the generic refusal, not that
this caller passes the right mark.
