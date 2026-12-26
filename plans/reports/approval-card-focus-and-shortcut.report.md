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

### Landing

#### What else landed

Four plans landed together in this round, this one second. The others are:

- `dictation-kept-recording-follow-ups` (#6813, #6819, #6829, #6835 and #6840)
- `sidebar-width-drag-and-read-state` (#6822, #6828, #6832 and #6841)
- `bulk-action-prompts-and-marks` (#6827, #6831 and #6839)

Since this plan was started, main had also gained these, besides the bookkeeping of the plans:

- `slash-menu-keeps-the-pick` (#6812 and #6821), `returned-prompt-missing-file-row` (#6823), `recent-agent-views`
  (#6818) and `launcher-and-template-form-polish` (#6811, #6814, #6817 and #6826).
- `container-host-and-lifecycle-follow-ups` (#6788, #6795, #6798 and #6808), `config-transfer-follow-ups` (#6780, #6793
  and #6804), `file-transfer-errors-and-banners` (#6785, #6794, #6803 and #6806), `template-validation-and-stacking`
  (#6801, #6807 and #6810) and `atomic-template-rename` (#6805 and #6809).
- `ignore-remote-shell-startup-banners` (#6776, #6784, #6797 and #6800) and `tensorlake-snapshot-and-setup-follow-ups`
  (#6777, #6783 and #6802).

None of these changed how requests, dialogs or the keyboard work together. The confirmation questions that
`bulk-action-prompts-and-marks` changes use the same dialog as before, so focus goes to **Cancel** there too when it
can't safely return to where it was.

#### The landing's review

Three reviewers shared the written rules between them, checked this plan against them, and read its code and tests for
bugs. One more read the four plans against each other and against what main gained. They found no bug that this plan
added and nothing that you had to decide before the landing. One case from before this plan is yours to decide, the
first one under Leftovers.

The landing changed no code of this plan. The draft release note named the new shortcut only as it is on a Mac. It now
gives Ctrl+Shift+A for Linux too (#6833). Nobody else reviewed this change.

#### What changed in the report

- The commits and test results in the report are from before the landing's rebase. The results below are from after it.
- The PRs are no longer drafts.
- The plan about Escape in menus (`menu-escape-focus-and-waiting-forms`), which edits the same rule about repeated
  Escape presses, hasn't landed yet. The advice to keep both changes still stands for its landing.
- The rest still holds.

#### Leftovers

From the report:

- Suppose **Delete** has focus in a question and you click **Tunnel and open** on a request with the mouse. If the
  request then expires, its warning closes by itself and focus goes back to **Delete**. An Enter that you meant for the
  warning's **Cancel** could then delete the session. Main already did this. The executor left it because a rule says
  that focus goes back to where it was after a click, and recommends an exception that moves focus to **Cancel** here. I
  agree with that recommendation, but it changes a rule you confirmed, so the choice is yours. Nothing tracks it.
- On a Mac, the system's Services shortcut "Search man Page Index in Terminal" uses the same keys, Shift+Cmd+A. The
  executor expects Farhelm's to win, from reading the source. Nobody tried it, because the executor and the landing had
  only Linux.
- The website's pages on keyboard shortcuts and on approving requests don't mention the new shortcut. Only a docs
  refresh may edit them, so the plan and the landing left them. Nothing tracks it.

The landing leaves nothing else.

#### Checks

Checks run now, on the four plans of this round together. What lands is the content of commit 64bac07d. Merging gives
the commits new ids. Commit 2e8b20fb is the version the reviewers read. After it, the landing changed only the text of
rules and one draft release note, so the runs on it still count.

On the test worker (Linux on arm64), on 2e8b20fb:

- All unit tests of the desktop app, `cargo nextest run --locked -p farhelm-gui --lib`; 6629 passed, 19 are ignored by
  design (run afd4f6ca-6be8-4491-b596-93a54ff9ed5f).
  `cargo clippy --locked --workspace --all-targets --keep-going -- -D warnings` passed.
- The two suites that drive the real app, `scripts/test-worker/test-worker.sh gui smoke lifecycle`. Of 49 tests in the
  first, 48 passed, and the one that pastes is always skipped on Linux (run 5cd9b2fb-0913-4e91-b08e-48a5cf7a121d). Every
  step of the second passed (run 19adea8d-b5a2-47b6-867b-ccd652fe87e8).

On two rented cloud machines (Linux on x86_64), on 2e8b20fb:

- The app's reference pictures, `python3 scripts/check-gui-goldens.py`; all match (run
  734cb22c-24f5-4eed-85cc-05e895c80abd).
- All unit tests of the helm and of the messages between Farhelm's parts,
  `cargo nextest run --locked -p farhelm-proto -p farhelm-helm --lib`; 3244 passed, 3 are ignored by design (run
  391b0d56-31d6-4aff-99c2-860834ed7fb4).
- `cargo clippy --locked -p farhelm-gui --all-targets -- -D warnings` passed.

On the development machine, on 64bac07d, these passed: `python3 -B scripts/spec-for check` (0 errors) at each of the
round's 15 commits, `python3 -B scripts/test-gui-agent.py` (98 tests of the tool with which agents drive the app, run
54520e0f-2a56-49dc-ba8f-6a2f2677dbe4), `cargo fmt --all --check`, `python3 -B scripts/check-gui-lints.py`,
`python3 scripts/check-crate-layering.py`, `python3 scripts/check-agents-md.py`,
`python3 releasing/check-changelog.py format`, `python3 -B scripts/todo-picker.py check`, `dprint check` (Markdown
formatting) on the changed files, and `python -B scripts/check-test-sleeps.py` with the isolated interpreter. They had
also passed on 2e8b20fb and on a version in between (the 98 tests in runs e5356003-97e4-47e4-a25b-637617ecf3a3 and
46161f0a-1589-44ce-82e2-d71404b9212b).

Reused:

- All tests except the app's, `cargo nextest run --locked --workspace --exclude farhelm-gui`, from an earlier round, on
  commit 894dab9f (7928 passed, 180 are ignored by design, run 722e4c5f-7d41-4afa-a8fe-7f93f7578e60). One of those that
  passed checked nothing, because it needs zsh and the machine had none. The run still counts, because outside the app
  the only code that changed after that commit is the list of shortcuts that dictation can't use, and the new run of the
  helm's tests above covers that. The rest was comments.

While the round was landing, #6854 and #6855 also merged. The first only adds records of the product council's advice.
The second records your decisions on findings and closes four of them. Neither changes code or rules, and nothing in
them contradicts the four plans, so no check was repeated for them.

Skipped:

- A Mac, a real agent, a real microphone and a real screen reader. The tests use stand-ins.
- The project's own on-demand CI. Landing does not require it.
