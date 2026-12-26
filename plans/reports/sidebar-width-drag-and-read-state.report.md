## What this was about

A wide sidebar could hide part of the terminal or a permission request when you moved the window to a smaller screen.
With a saved width of 656 px in a 720 px window, the sidebar now takes 398 px and leaves 322 px for the session.
Widening the window restores the saved width. Dragging and keyboard resizing start from the narrowed width. Trying to
widen at the limit leaves the larger preference alone.

New output could briefly turn the session you were reading blue and close its menu. Farhelm now shows it as read while
the helm records the change. If the helm refuses, the unread indication comes back. Choosing Mark unread during the wait
still works.

A reconnect or a line of output could swallow a click in a host menu, a session menu or the open session's header. The
click now goes through when the target, wording, availability and consequences still match what you saw. The Remove host
question shows the current connection and build when it opens.

Shift-dragging could add enough buttons to wrap the heading and push rows out from under the pointer. The heading now
keeps its height. If you started without marks, you see just the changing count. Otherwise the buttons stay in place.
They accept input once the full bar appears after release.

## Things you should know

- Scrolling or a new notice can still move rows during a drag. The selection follows the rows under the pointer,
  including a row you already passed. Escape restores the old marks.
- The quick switcher reads its own list. If it fetched a row before the helm saved the mark, that row can look unread
  again after a successful save. The switcher needs sessions outside the sidebar's filtered list. Refreshing that
  separate list on every successful mark was outside this display fix. The shared hover help rule keeps an open
  tooltip's words fixed until the next hover. Changing that rule would affect controls throughout the app.
- Sideways scrolling remains below 616 px, where even the two minimum widths no longer fit. The permission button
  visibility check remains in place.

## Open questions and possible follow-ups

- With host names expanded, dragging left can still change the saved width without moving the edge. At 800 px with the
  default width, the first 82 px of movement can disappear. The plan left that feedback open because changing how
  expansion affects dragging is a separate decision.
- The host menu's Delete action for a sandbox or container still asks for confirmation but lacks the initial check that
  the target matches the displayed menu. This predates the work and the plan excluded it.
- The session list guide needs the open-session exception to new work becoming unread and the temporary heading during
  Shift-drag. The dedicated docs refresh owns those pages.

## The PRs

- [#6822](https://github.com/scode/farhelm/pull/6822/changes) Keep the session pane visible in narrow windows.
- [#6828](https://github.com/scode/farhelm/pull/6828/changes) Keep the open session read while the write is pending.
- [#6832](https://github.com/scode/farhelm/pull/6832/changes) Keep unrelated updates from cancelling a press.
- [#6841](https://github.com/scode/farhelm/pull/6841/changes) Keep the heading steady while marking a range.

## Checks run, reused and skipped

Ran `python3 scripts/record-test-run.py … -- cargo nextest run --locked -p farhelm-gui -E …` on Linux x86-64 with four
test slots and no retries. Each selection below passed without runtime skips.

- Sidebar, host rail, narrow window and permission visibility, 62 tests on #6822
  (`afb8874d-40c8-42a6-ace0-8f435dad4cbc`). The menu hold check also passed at its revised narrow width
  (`b6c21a34-5ca9-4ef9-956f-67f19a225e99`).
- Session list, pane and store, 1,277 tests on #6828 (`86ecee4e-05ff-4028-950a-fd1bab6393b1`). The first run
  (`7e035072-2b9c-445b-8565-243084014c98`) assumed an already visible tooltip would change and a slash would prevent
  dispatch. The rerun (`18d5e493-baa3-4654-85a1-4891972078b0`) overlooked the search field's own tooltip. The corrected
  tests hover again and use a rejected dot segment.
- Prompts, host menus and removal, session menus and pane, 532 tests on #6832 (`ef741a7f-9f53-4f95-b969-c20413b069cd`).
  Rechecked changed consent after tightening the test setup (`abed5197-1ae3-4337-ad16-c64eb0622a6e`).
- Session list and sidebar, 932 tests on #6841 (`c496a599-0782-4722-8c67-903f5d370cb3`). Early Enter cleared the marks
  before the bar appeared (`8660dd29-c383-4d15-9846-c369e8218817`). That case passed after the guard changed
  (`8600bd2e-2257-423b-a171-a16b191b4dd9`). A layout test also needed to show the bar before clicking Clear in setup
  (`a87fc22f-18c2-477b-a750-78282d39e0f0`, then `848ef01e-82dd-49a4-bbdf-5ff118eaeb39` passed).

Ran `cargo clippy --locked -p farhelm-gui --all-targets -- -D warnings`, `cargo fmt --all -- --check`, `dprint check` on
formatted Markdown, `git diff --check`, `scripts/spec-for check`, `python3 scripts/check-agents-md.py`,
`python3 releasing/check-changelog.py format`, `python -B scripts/check-test-sleeps.py` and
`python3 -B scripts/todo-picker.py check`. All passed. Existing manifest and reference warnings remain.

Kept the per-PR results for unchanged behavior. Later changes to the same controls got the focused reruns above. No
earlier plan's runs were reused. Skipped the full battery because the changes are confined to desktop interaction. No
rendered golden scene exercises the changed states.

## Review gate

An independent Opus review at high effort covered each PR. Fixes included keeping lost mouse presses from firing later
and adding checks for the Suspend question and marked menu. Spec review verified #6822 and #6828 by follow-up reviews
and found #6832 clean. For #6841 it caught the early Enter case, verified the fix by follow-up review, and the layout
fixture correction was verified locally. The full stack reviewed clean at `aa670f004`. Skipped the separate wording
review because no in-app wording changed.

### Landing

#### What else landed

Four plans landed together in this round, this one third. The others are:

- `dictation-kept-recording-follow-ups` (#6813, #6819, #6829, #6835 and #6840)
- `approval-card-focus-and-shortcut` (#6815, #6824 and #6833)
- `bulk-action-prompts-and-marks` (#6827, #6831 and #6839)

Since this plan was started, main had also gained these, besides the bookkeeping of the plans:

- `slash-menu-keeps-the-pick` (#6812 and #6821), `returned-prompt-missing-file-row` (#6823), `recent-agent-views`
  (#6818) and `launcher-and-template-form-polish` (#6811, #6814, #6817 and #6826).
- `container-host-and-lifecycle-follow-ups` (#6788, #6795, #6798 and #6808), `config-transfer-follow-ups` (#6780, #6793
  and #6804), `file-transfer-errors-and-banners` (#6785, #6794, #6803 and #6806), `template-validation-and-stacking`
  (#6801, #6807 and #6810) and `atomic-template-rename` (#6805 and #6809).
- `tensorlake-snapshot-and-setup-follow-ups` (#6777, #6783 and #6802).

`bulk-action-prompts-and-marks` works on the same rows and the same heading. The landing joined the two in that plan's
changes. The heading that stays still during a Shift-drag also keeps that plan's new explanations of disabled buttons.
The questions for marked sessions also show the open session as read while the mark is being saved. That plan makes
Replace ask when a session's status is lost for good, and the check on clicks compares exactly that, so a click on an
older picture of the row can't skip the question.

#### The landing's review

Three reviewers shared the written rules between them, checked this plan against them, and read its code and tests for
bugs. One more read the four plans against each other and against what main gained. They found no bug that this plan
added and nothing that needs a decision from you.

The landing changed no code of this plan. One rule said that the sidebar shows the width you set. It now adds that a
small window can narrow it (#6822). I checked this change of text myself, and nobody else reviewed it.

#### What changed in the report

- The commits and test results in the report are from before the landing's rebase. The results below are from after it.
- The PRs are no longer drafts.
- The rest still holds.

#### Leftovers

From the report:

- With host names showing in a small window, dragging the divider to the left, or pressing the Left key on it, can save
  a new width without moving the edge. The plan left this out because how the two should work together is a decision of
  its own. A finding that waits for triage (`sidebar-drag-dead-when-rail-expanded`) now describes exactly this.
- In the menu of a host, Delete sandbox and Delete container still don't check that what you clicked is what you saw.
  They always ask first, and the question starts on **Cancel**. Main already did this and the plan left it out. Nothing
  tracks it.
- The quick switcher can show the open session as unread after it was marked as read, because it has its own list. The
  executor left it because refreshing that list on every mark goes beyond this plan. A note for the docs refresh
  mentions it, and nothing else tracks it.
- A tooltip that is already open keeps its old words until you point at the control again. The executor left it because
  that rule holds for the whole app. A finding that waits for triage (`shown-hover-help-goes-stale`) proposes to change
  it.
- The website's page on the session list doesn't say that the open session stays read, or that the heading holds still
  during a Shift-drag. Only a docs refresh may edit it, so the plan and the landing left it. A note for the next refresh
  covers the first. Nothing tracks the second.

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
