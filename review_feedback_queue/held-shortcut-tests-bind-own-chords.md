# The held Delete and Rename shortcut tests bind the chords themselves, so a wrong binding passes

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

Tests cited as proof that the Delete and Rename shortcuts work from a terminal and act once per press would still pass
if the app bound the wrong chord, or none. No user-visible fault exists today.

## Details

Bucket: `other`. Test quality; no fault visible to users.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer record `gui-shell-2/l4`. Source and contract analysis only, unless the text says
otherwise.

Location: `crates/gui/farhelm-gui/src/actions_tests.rs:337`.

`session_shortcuts` (`actions_tests.rs`, about 334-352) says its chords are spelled out 'so a chord changed there
[`actions.rs`] by mistake fails these tests'. `bind_session_shortcuts` (324) then binds exactly those chords to
DeleteSession, RenameSession and QuickSwitcher in Farhelm's context, on top of the app's whole keymap that
`test_support::install` has already bound. Its doc still says 'as the session list will', from before `actions::install`
bound them (now `actions.rs`, the DELETE_SESSION_CHORD, RENAME_SESSION_CHORD and QUICK_SWITCHER_CHORD bindings in
install). With install's Delete binding on another chord, or removed, the test's own binding still runs the action once
per press, so `a_held_session_shortcut_runs_once_and_again_after_a_release` and
`a_held_session_shortcut_in_a_terminal_runs_once_and_never_reaches_it` pass. They do still test the repeat guard, which
is keyed on the action. `terminal/attached/tests.rs:3140-3155` binds Delete itself in the same way. R-SSWX3 and R-17VXP
cite the two tests as enforcement.

What does catch a changed chord: `shortcuts/tests.rs` pins the dialog's labels as literals (166 for Delete) and
`check_chord` requires the installed keymap to bind each to its action in Farhelm's root context;
`voice_reservations_cover_fixed_shortcuts_on_both_platforms` compares the key table with a literal list. So the gap is
the false claim, plus no direct check that the installed binding runs from a focused terminal;
`the_launch_chords_run_once_per_press_from_a_terminal` shows the right form by using the installed bindings.

Verify by reading, or by removing the DELETE_SESSION_CHORD line in install and running the two tests.

Fix: delete `bind_session_shortcuts`' binding step and press the installed chords.

Confidence: confirmed from source; the mutation was not run.
