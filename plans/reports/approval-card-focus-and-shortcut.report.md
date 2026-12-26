## What this was about

An approval could time out while you were typing in a terminal because no key reached it. After answering one request,
the next Enter could go to the agent or even to Delete in a dialog underneath.

Shift+Cmd+A on a Mac or Ctrl+Shift+A on Linux now moves focus to Copy ID without closing a dialog or losing a draft.
Enter there copies the ID and answers nothing. Over a dialog, Tab and Shift+Tab stay in the approvals. A keyboard
answer, expiry or withdrawal moves focus on to the next waiting request if you were working through them by keyboard.
Escape leaves without answering. On return to a confirmation, Cancel takes over if the previous control was destructive
or disappeared.

Restart now says when resuming depends on a saved conversation. Add host stops telling you to wait when the other dialog
closes or the host change ends, even if it failed.

## Things you should know

- The shortcut belongs to Farhelm even when nothing waits. It leaves an input method's composition alone and cannot
  reach behind the SSH tunnel warning. As agreed, dictation falls back to Right Option if it used this shortcut. Import
  refuses a configuration that assigns the shortcut to dictation.
- I expect the Mac binding to win over the Services shortcut “Search man Page Index in Terminal”. Focused bindings run
  before the menu and Farhelm has no Services menu. That comes from reading the source. This slot and its test worker
  both run Linux, so I couldn't check Services on a Mac.
- A mouse answer doesn't move focus to the next approval. The safe return applies when an approval held focus, including
  when a warning opened from that focused control.
- This stack and the menu Escape plan both edit the rule for repeated Escape presses (R-B6QNX). Keep both changes when
  landing the second stack.

## Open questions and possible follow-ups

If Delete has focus and you click Tunnel and open, the approval never takes keyboard focus. When the request expires the
warning closes and focus returns to Delete. An Enter meant for the warning's Cancel could then delete a session. I kept
the confirmed rule for clicks that leave focus where it was (R-DK175). The approved exception covers a focused approval
control. I recommend a separate exception for automatic dismissal in this mouse case so Cancel gets focus instead, at
the cost of leaving the control the user had selected.

The website's shortcuts and approval instructions will lag until the next docs refresh. Code plans leave those pages to
that separate review.

## PRs

- #6815 corrects Restart headings and clears stale Add host messages.
- #6824 returns focus safely from approvals over dialogs and menus.
- #6833 adds the shortcut and keyboard navigation between requests.

## Checks run, reused and skipped

Linux x86_64, recorded nextest runs with four slots and no retries.

- The approvals suite passed 139 tests at 6bd4df133 (2fc29090-ea3d-432e-898e-7c35bd56d9bc). The focus, dialog, prompt,
  component and approval selection passed 524 at ee28be536 (d4505774-7854-492a-8204-198b1a6fdf62). Only wording changed
  before those drafts.
- The expanded GUI selection found a held-Enter test that entered from the sidebar but expected a terminal return
  (2c69dd7b-14b5-4936-93a5-74c0de75fd9e). It now enters from the terminal and still checks that repeats never reach the
  agent. The exact test passed (a52931d1-c067-45be-9433-d9907f0cb552). All 848 selected tests passed at 8d1795223
  (912c2d5c-4681-42d7-8062-a728aff16101), covering those earlier suites plus terminal keys, shortcut dispatch, Settings
  and dictation. Later edits only touched prose and the shortcut label and its fixtures.
- All ten shortcut tests passed after the label change at f3212748f (526164e8-3dd7-4ec2-aa4e-fe8795772387).
- Reused the voice reservation test (f1d342fc-b780-4450-9846-4d7455136d89) at d8e0fbc9b. The validator hasn't changed.
- Full GUI golden updates passed at d8e0fbc9b (27851d56-7ed3-431f-a51f-f8e537b0cfaa) and f3212748f
  (d43a6cf4-be76-41fb-9052-e5b4afef8310). I inspected and published 18 changed images, then both themes of Keyboard
  shortcuts again after the wording change.
- Formatting, changelog, test-delay, TODO, agent instruction and spec checks passed with existing warnings. I skipped
  unrelated workspace and provisioning tests because no service or installation behavior changed.

The recorder ran these commands. For the GUI tests I used `cargo nextest run --locked -p farhelm-gui --lib -E` with the
following filters, in order of the runs above.

```text
test(approvals::)
test(approvals::) | test(focus_tests::) | test(layers_tests::) | test(prompt::) | test(components::)
test(approvals::) | test(focus_tests::) | test(layers_tests::) | test(prompt::) | test(components::) | test(approval_shortcut) | test(voice_escape_on) | test(actions::) | test(shortcuts::) | test(settings::voice_tests) | test(session_pane::tests::voice) | test(terminal::set::tests::)
test(=terminal::set::tests::enter_held_on_a_control_that_vanishes_reaches_nothing)
test(shortcuts::)
```

The 848-test rerun used the third filter again. The other commands were
`cargo nextest run --locked -p farhelm-proto --lib -E 'test(shortcuts_preserve_typing_and_fixed_bindings)'` and
`python3 scripts/check-gui-goldens.py --jobs 16 --update`.

## Review gate

Opus high reviewed each PR. I addressed the findings within the approved scope and kept the mouse behavior above. I
corrected spec summaries and comments locally after the first and third reviews. The second had a clean delta review
followed by a local comment and diagnostic correction. The whole stack passed all three spec reviews at dd363471a. Neon
high suggested one change, “Focus approval dialog”, to distinguish it from an agent's own prompts. I applied it and
verified the wording change locally.
