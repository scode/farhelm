# Downloads

## What this was about

You could switch sessions or close a tab while a download ran, but then you couldn't tell whether it was making progress
or stop it. Even in the open session, a result could fade while you were in another app, or another result could replace
it.

Open Downloads below the bell from any session with the keyboard or pointer. Each row shows the file, session title if
any, bytes received and, when the size is known, a total and progress bar. Cancel stops that download immediately and
silently. Once the whole file arrives, “Saving…” replaces Cancel. The running count gives way to a red failure count on
the narrow rail when failures are waiting. On the wide rail you see both. The button goes away when the list is empty
and closed.

## Things you should know

- As agreed, a download that finishes out of view or under the unreachable-host card still gets a banner. It doesn't
  also wait in the list. In the open terminal or chat, failures now name the file.
- For results without a banner, if the window was inactive, a dialog was open, or another result hid or replaced the
  message, Downloads keeps the result. You get the actual saved path, including any number added to avoid a collision,
  or the file and failure reason. A saved file that couldn't be opened counts as saved and says what went wrong.
- Closing the list clears results shown while it was open. Results below the fold stay until brought into view. For a
  row taller than the panel, reaching the last line counts. A reconnect preserves waiting results and ends running
  downloads. Quitting clears both.
- A file can grow during the read. The bar stops at full even if the byte count goes higher. Cancel just as the last
  bytes arrive can leave a complete file in Downloads without a message. Once the helm starts putting it in place, the
  app can still be a moment behind. No partial file is published.
- Progress alone causes no redraw with the list closed. With it open, progress can redraw other visible parts of the
  window up to ten times a second. Caching those views would risk losing accessibility information.
- The change that keeps recent chats open landed after this stack's base. At landing, check that a download finishing in
  a hidden chat still produces its banner.

## Open questions and possible follow-ups

No decision needed to use the list. I left opening or revealing a saved file and copying its path from a result for
separate work. The agreed list only reports the outcome. Copying file contents is a separate operation, so its progress
and failure messages still omit the file name. A stalled network mount still has no read deadline. Choosing a timeout
would change how long a slow download can run. These remaining issues stay in the feedback queue or the user experience
effort, where two of the original reports moved.

On Linux a configured Downloads path containing invalid UTF-8 can still display replacement characters. That's an
existing limit of how the helm reports paths. Changing the representation would need a separate decision.

## PRs

- [#6842](https://github.com/scode/farhelm/pull/6842/changes) lets the helm report progress while saving.
- [#6853](https://github.com/scode/farhelm/pull/6853/changes) adds Downloads, Cancel and file names on failures.
- [#6864](https://github.com/scode/farhelm/pull/6864/changes) keeps missed results until seen.

## Checks run, reused and skipped

Runtime checks used `python3 scripts/record-test-run.py` on Ubuntu 24.04 x86-64. Selected tests ran under
`cargo nextest run --locked` with four slots and no retries. No runtime skips in the selected tests.

- At 907908dc, 55 client transfer and Downloads panel tests passed after wording changes
  (241c3066-08ba-4d5c-bde4-437bcb4669c9).
- Reused 6751609f for the shared row width. All 281 selected download, notice and rail tests passed
  (b04fa3fd-ad30-4ae6-ad15-b123e62f6375), as did the full `python3 scripts/check-gui-goldens.py` comparison
  (740576e5-ea71-43b0-beea-a12ce17b12a4). The later copy changes affect no captured scene.
- Reused 50010b8e for the wider terminal, chat, session, transfer, focus and layer interactions, 1,496 passed
  (d44d7f23-61bf-40c3-b025-dd1ed6f00446). Later panel timing, width and text changes had focused coverage above. An
  earlier chat click test failed (392a5da5-a9c6-4144-9d02-a93ed93ad3ed) because the center of a two-line message fell
  between links. The corrected test checks a covered link directly and passed alone
  (0b28b0f9-fcdc-484d-ae20-00f61e820a2c) and in the wider selection. Interrupted syncs produced no test evidence.
- Reused 611786a8 for 74 helm, client and protocol tests including a real helm (3f7c6a04-6778-4b22-a6c9-9d62c27bb5c1)
  and e2b1eebb for the added progress interval test (1edf9373-05cb-4706-ab11-a890f766ffc7). The save and cancellation
  logic is unchanged. The client message changes were retested above.
- Rust formatting, whitespace, test delay and spec checks passed. Reran dprint, instruction links, TODO and changelog
  checks at 907908dc. They passed. No native macOS run on the Linux worker. Skipped unrelated workspace and installer
  suites because the change is confined to desktop downloads and their presentation.

## Review gate

Opus at high effort reviewed each PR. I addressed its findings, including double-click handling and keeping covered
results. The first PR's spec review had local wording corrections. The other two and the whole stack were reviewed and
then verified by independent delta reviews. The final stack review led to a fixed width for repeated text and a more
precise description of the progress bar and Cancel. Neon at high effort suggested four wording fixes. I applied and
verified them locally, including the Close tooltip and the error when the helm never confirmed whether the file was
saved.

### Landing

#### What else landed

Nine plans landed together in this round, this one first. The others are `background-file-uploads`,
`menu-escape-focus-and-waiting-forms`, `chat-malformed-requests-and-transcript`, `chat-shortened-file-edits`,
`recipe-reconnect`, `close-chat-speech`, `close-dialog-scroll` and `close-request-length`.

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

Several of these changed the same rules and the same part of the window as this plan: the bell and its notices, the
lists beside the host rail, and what happens to the keyboard around approval cards. The landing joined the rule texts
and the code of the bell in #6853. `recent-agent-views` is the change that the report asks the landing to check, see
below. `background-file-uploads`, next in this round, also reports failures from sessions out of view. It uses notices
of its own and changes nothing about downloads.

#### The landing's review

Three reviewers shared the written rules between them, checked this plan against them, and read its code and tests for
bugs. One more read all nine plans of the round against each other and against what main gained. They found nothing to
fix and nothing that needs a decision from you.

One reviewer suspected that leaving an approval card while Downloads is open could put the keyboard on a download's
Cancel. The landing tried it with a test. It can't happen, because going to a card closes the list. So nothing was
changed. What lands is the version that the reviewers read.

#### What changed in the report

- The commits and test results in the report are from before the landing's rebase. The results below are from after it.
- The PRs are no longer drafts.
- The report asks the landing to check that a download that finishes in a chat kept open out of view still shows its
  banner. It does. All three reviewers followed it through the code, and a test covers it
  (`a_save_that_ends_in_a_parked_chat_reports_in_a_notice`).
- The rest still holds.

#### Leftovers

From the report, all left by the executor:

- A result can't open the file, show it in its folder or copy its path. You agreed at planning that the list only
  reports the outcome. The user experience effort tracks this (`download-result-fades-unseen`).
- Copying a file's contents still says "Copying…" and, on failure, gives the reason without the file name. It is a
  separate operation that this plan doesn't cover. The effort (`download-failure-names-no-file`) and the feedback queue
  (`download-has-no-progress-or-cancel`) track it.
- A download from a network drive that stopped answering can wait without end. You can now see that and cancel it. A
  time limit would also cut off slow downloads, so it needs a decision first. The same finding in the queue tracks it.
- On Linux, if the path of the Downloads folder isn't valid UTF-8, it can be shown with replacement characters. Farhelm
  did this before. Nothing tracks it.

From the landing's review:

- Suppose the message of a successfully saved download is on screen in the open session, and the unreachable-host card
  goes up within its five seconds. (A failure moves to a banner instead.) The message then fades behind the card, with
  no banner and no entry in the list. The rules don't cover this case, and it takes both within five seconds, so the
  landing left it. Nothing tracks it.
- Nobody tried this on a Mac. The executor and the landing had only Linux.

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
