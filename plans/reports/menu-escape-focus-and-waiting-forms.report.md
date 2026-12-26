## What this was about

An Enter meant for a control that just disappeared could launch or discard a draft, delete a container or reach an
agent. When **Keep sessions running** goes away with focus, Enter now goes to **More options** on the Agent tab, **Save
as template** on the Command tab or **Refresh** in Settings → Containers. Moving focus elsewhere first wins.

After a session, group, marked-session or host menu closes itself, including a right-click menu, a session that gets
focus back ignores plain Escape and Enter for half a second. A caught press stays caught while held. Another key, a
click or input from an input method ends the interval. Closing the menu yourself works as before.

Reopening a waiting form while another launch starts used to let a press wipe out a pending question. The form now keeps
the question about running without permission checks or creating a billed sandbox. Cancel works, and the other answers
say why they are disabled. A refused launch shows the reason even in a small window. Once the answers are enabled on
screen, it takes a fresh press to start. Editing the draft still retires the question.

## Things you should know

Replace and Restart show the original session's current title. If it leaves the list, they use its title when the form
opened. Long titles can be shortened on screen so the explanation of what Replace deletes stays visible. Assistive
technology gets the full title.

Each waiting notice names the newest form it opens, when a name is available, and counts the others behind it. A
question or an incomplete quick launch gets its own explanation. A restart whose answer was lost might have succeeded,
so the notice reports trouble restarting without claiming the session stopped. Opening a form or renaming a session
updates the notice in place. Dismissed notices stay dismissed until new work needs attention.

## Open questions and possible follow-ups

The executor left one possible Mac focus issue for separate investigation. With **Keep sessions running** focused,
clicking an agent can open a setup question. If the warning disappears while that question holds focus, Escape followed
by Enter might still activate a nearby button such as Launch or Cancel. A reviewer identified this from source. I
haven't reproduced it on a Mac. The plan explicitly excludes the inline setup question.

The keyboard shortcuts guide still says Enter and Escape go straight to a focused terminal. The next docs refresh should
mention the half-second exception. Code plans leave those pages to the docs flow.

## PRs

- [#6847](https://github.com/scode/farhelm/pull/6847/changes) Safe focus after the logout warning disappears.
- [#6856](https://github.com/scode/farhelm/pull/6856/changes) Guard Enter and Escape after a menu closes itself.
- [#6861](https://github.com/scode/farhelm/pull/6861/changes) Keep pending confirmations while another launch starts.
- [#6868](https://github.com/scode/farhelm/pull/6868/changes) Name the session and explain why a form is waiting.

## Checks run, reused and skipped

Recorded Linux Boat runs used `cargo nextest run --locked -p farhelm-gui --lib -E …` with four slots and no retries.

- Focus, launcher environments and Containers at b9b34b7f passed 60 tests (73a8c24c-5bab-403c-8dd4-edb6c8865577). Later
  changes leave the disappearance handling intact.
- Menu, focus, layer, attention and session pane tests at 8ac65ffb passed 701 (c4bb8410-9dab-4393-b73d-7c33811602f2).
  After a caught press was made to count as attention, 18 targeted tests passed at ce0549bf
  (06f530ce-2350-4184-ae7c-b42bf9092c52). Later changes to that guard were documentation only. Two earlier group-menu
  fixture failures (6fcb7170-33ce-4636-b3c4-6466080693c9 and 8827471b-a745-4e62-81c6-38843fb3f59f) led to checking the
  actual label and separating the Mac and Linux focus cases. Both passed (e6137a3f-fa69-4faa-b956-c314bdd55ac4).
- The sandbox Cancel test failed (dc304914-3b9e-4541-9d50-d0a4ec6de48a). The alert could move the button out of sight.
  After revealing the alert and scrolling back to a visible Cancel, the test passed on its own
  (275866ad-6d0f-4136-8bdd-08bbe09f7eb7), then all 149 launcher confirmation and dialog tests passed at dde728e5
  (5a90ce05-18f7-4643-bcb9-425d37fa237e). The dialog mechanism hasn't changed since.
- Launcher, main view, template and quick switcher tests at dce5e29c passed 1,508
  (85ddfa8d-5f3b-4128-811e-99477a79bd33). Full `scripts/check-gui-goldens.py --update` at that revision
  (e3983fdf-b870-41e1-aa36-ce50abcc5f56) matched the earlier inspected update (761ddc5d-a667-40d1-a5b2-d3e9b4ee1a21).
  Published the ten intended light and dark launcher pictures.
- After the wording review, the same 1,508 tests passed again at 6e00f96c (d92e36c8-bb9e-4c90-afa3-9a69169a65bd). I
  inspected the full screenshot update (d2771e99-c6e6-4f67-afce-68c7d7d2dad7) and published the ten revised pictures.
  Only the screenshot manifest changed after those checks.
- Changed-file rustfmt and dprint, diff whitespace, changelog format, test delay, instruction, TODO picker and spec
  checks passed with existing citation warnings. The change stays in the desktop UI. I skipped unrelated suites and
  exercised both click-focus policies in process on Linux, without native Mac input.

## Review gate

Opus at high effort reviewed each PR. The fixes included covered focus changes, held keys, showing the wait message in a
small window, and keeping the deletion explanation visible with a long title.

The first three PRs were reviewed against the specs and verified through delta reviews. I corrected the fourth PR's
summaries locally to match the detailed rules on accessible names and uncertain outcomes. All three parts of the
independent whole-stack spec review passed at d4760c19.

I applied all three suggestions from the Gemini 4 Neon High text review. Titles are quoted, the explanation under a long
title stands alone, and notices ask the user to answer a question or finish choosing settings. I verified these wording
changes locally against the reviewed rules at 30301b01. No spec or behavior changed.

### Landing

#### What else landed

Nine plans landed together in this round, this one third. The others are `active-downloads-list`,
`background-file-uploads`, `chat-malformed-requests-and-transcript`, `chat-shortened-file-edits`, `recipe-reconnect`,
`close-chat-speech`, `close-dialog-scroll` and `close-request-length`.

Since this plan was started, main had also gained these, besides the bookkeeping of the plans:

- `slash-menu-keeps-the-pick` (#6812 and #6821), `returned-prompt-missing-file-row` (#6823), `recent-agent-views`
  (#6818) and `launcher-and-template-form-polish` (#6811, #6814, #6817 and #6826).
- `dictation-kept-recording-follow-ups` (#6813, #6819, #6829, #6835 and #6840), `approval-card-focus-and-shortcut`
  (#6815, #6824 and #6833), `sidebar-width-drag-and-read-state` (#6822, #6828, #6832 and #6841) and
  `bulk-action-prompts-and-marks` (#6827, #6831 and #6839).
- `delete-trash-and-bell-notices` (#6816, #6820, #6825, #6834, #6837 and #6843) and `chat-restart-and-helper-cleanup`
  (#6830, #6836, #6838 and #6849).
- Records of the product council's advice and of your decisions on findings (#6854 and #6855) and a TODO entry (#6858).
- Changes to the instructions for agents, to the tool that checks them and to a tool that counts review costs (#6859,
  #6866, #6874 and #6876), and plans for 59 of your review decisions (#6863).

`approval-card-focus-and-shortcut` rewrote how the keyboard comes back from an approval card, in the same functions
where this plan ignores Enter and Escape for half a second after a menu closes itself. The landing joined the two in
#6856. Leaving a card with Escape ignores only a second Escape for half a second, as main already did, and Enter goes
through. Only a menu that closes itself makes a session ignore both, and only when no other dialog or menu that holds
the keyboard is open. All three reviewers read the joined code.

`background-file-uploads`, just before this plan, adds notices of its own beside the waiting notice that this plan
rewords. The landing kept both (#6868).

#### The landing's review

Three reviewers shared the written rules between them, checked this plan against them, and read its code and tests for
bugs. One more read all nine plans of the round against each other and against what main gained. They found nothing
wrong with what the plan does and nothing that needs a decision from you.

The landing then changed two things in #6868, neither in the app:

- The test that drives the real app expected the old words of the Replace form, so it failed on this plan. It now
  expects the new ones.
- Three findings that wait for triage referred to the old notices. `failed-restart-hides-stopped-agent` and
  `launch-lost-host-answer-says-not-launched` now quote the new words. In `slow-launch-warning-outlives-success` only
  the notice's name in the code was updated. That finding still says that the banner reports a timeout and proposes to
  mention the session list, which the banner already does. The problem it reports, that the banner stays after the
  session starts, is still there.

Two more reviewers, who hadn't seen the first review, read these changes and found nothing wrong with them.

#### What changed in the report

- The commits and test results in the report are from before the landing's rebase. The results below are from after it.
- The PRs are no longer drafts.
- The report says that later changes to the half-second guard were documentation only. That was true before the rebase.
  The landing's joining of the code came after it, and the runs below cover it.
- The rest still holds.

#### Leftovers

From the report, all left by the executor:

- On a Mac, there may be a way to press **Launch** or **Cancel** by accident. With **Keep sessions running** focused,
  you click an agent, its setup question opens, and the logout warning goes away meanwhile. Escape and then Enter could
  then press the button nearby. A reviewer found it by reading and nobody has reproduced it. The plan excludes the setup
  question, so the executor left it for a separate look. Nothing tracks it.
- The website's page on keyboard shortcuts says that Enter and Escape go straight to a focused terminal. It mentions the
  half second for a second Escape after a dialog closes, but not the new one after a menu closes itself. Only a docs
  refresh may edit it, so the plan and the landing left it. No note tracks it.
- When the answer to a Restart is lost, the notice says there was a problem restarting, although the restart may have
  worked. The plan made the words more careful but can't know the outcome. A finding in the queue tracks the rest
  (`launch-lost-host-answer-says-not-launched`).
- Nobody tried this on a Mac. The tests imitate a Mac's rules for focus on Linux.

The landing leaves nothing else.

#### Checks

Checks run now, on the nine plans of this round together, at commit 43815eae unless another is named. What lands is the
content of that commit. Merging gives the commits new ids. The first reviewers read commit 5cbf086e. After it, the
landing changed one test script, one comment in a test, three texts of rules or briefs and some findings, and nothing in
the app, the helm or the supervisor.

On the test worker (Linux on arm64):

- All unit tests of the desktop app, `cargo nextest run --locked -p farhelm-gui --lib`; 6753 passed, 19 are ignored by
  design (run 19950564-9bf0-450f-8a6f-abb05b82b36b).
  `cargo clippy --locked --workspace --all-targets --keep-going -- -D warnings` passed.
- The two suites that drive the real app, `scripts/test-worker/test-worker.sh gui smoke lifecycle`. Of 49 tests in the
  first, 48 passed, and the one that pastes is always skipped on Linux (run f08ff159-76e1-4b62-b410-89cf17b6bc02). Every
  step of the second passed (run 0ec4d8be-e7e5-429e-b172-9420c97f54f0).

On two rented cloud machines (Linux on x86_64):

- All tests except the app's, `cargo nextest run --locked --workspace --exclude farhelm-gui`; 7995 passed, 180 are
  ignored by design (run 20c38930-3f50-4d6a-8a07-ac84c200747c). One of them, `the_protocol_survives_a_login_zsh`, passes
  without checking anything where zsh is not installed, as here. This ran at ff2783a2, which differs only in a small
  change to the app that the landing took back, with its test, and in rule texts.
- The app's reference pictures, `python3 scripts/check-gui-goldens.py`; all match (run
  4e82851f-5cc4-45a8-81f5-8daec2d8b924). This ran at 5cbf086e. The app's code is the same.

On the development machine, these passed: `python3 -B scripts/spec-for check` (0 errors) at each of the round's 19
commits, `python3 -B scripts/test-gui-agent.py` (98 tests of the tool with which agents drive the app, run
20408762-c765-417d-9949-be6e349e62c1), `cargo fmt --all --check`, `python3 -B scripts/check-gui-lints.py`,
`python3 scripts/check-crate-layering.py`, `python3 scripts/check-agents-md.py`,
`python3 releasing/check-changelog.py format`, `python3 -B scripts/todo-picker.py check`, `dprint check` (Markdown
formatting) on the changed files except the triage archive, which already failed it on main, and
`python -B scripts/check-test-sleeps.py` with the isolated interpreter.

Earlier runs that failed, and why:

- The first clippy run, at edf7fe7f, stopped at a test that didn't compile because two of the plans meet in it. The
  landing fixed it (#6844).
- At 5cbf086e, one test of the first suite that drives the app failed because it expected the old words of the Replace
  form (run b4edd777-e263-4510-a930-8e208e87e4b0). The landing changed the test (#6868). The app's unit tests passed
  there (run 20509e5f-77ff-4aba-85cd-b36014d049f5), and so did the second suite (run
  e147a8d5-61e5-4333-a005-500d46c20aca) and the 98 tests (run 612fe103-b61b-494f-a8d4-b960d4ea1f3e).
- A build on a rented machine ran out of memory before any test started (run 48d344c0-c778-4ddf-973d-5d8d59ccaa98). It
  was repeated in smaller steps.
- The landing tried a small change to Downloads. Its own test first didn't compile (run
  3e1ac6d2-a7f6-4351-bb68-d6464eaf2919) and then failed, because the case it was for can't happen (run
  d7276e73-fd64-4471-8dfb-442443859eb4, the other 6753 passed). The landing took the change back.
- One of the 98 tests, `test_stop_tree_stops_every_process_under_a_matching_root`, failed once in a pass that wasn't
  recorded, on a very busy machine, and passed seconds later in the run above. It expects a stopped process to be gone
  at once. This round doesn't touch it, and TODO.md already lists the fix.

Reused: nothing from the reports. Their runs are from before the rebase.

Skipped:

- A Mac, a real agent, a real screen reader and a real cloud sandbox. The tests use stand-ins.
- The project's own on-demand CI. Landing does not require it.
