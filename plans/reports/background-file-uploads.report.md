# Uploads across session switches

## What this was about

Leaving a session cancelled the upload in progress and every file waiting behind it. You can now switch sessions or tabs
while files finish in order. In a chat the file joins the draft as a removable chip, even if Farhelm has since dropped
the view. In a terminal, if you get back before the upload finishes the usual typing rules still apply. If it finishes
while you're away, the path waits in the strip and Farhelm never types it later.

## Things you should know

- The decision after planning kept Copy and Dismiss on waiting paths. Copy is unavailable while the terminal is dimmed.
  There's no Insert button.
- A file upload that fails while its terminal or chat is hidden or dimmed gets its own dismissible notice. Dictation
  keeps its own reporting.
- As before, an interruption banner names up to three files and counts the rest. The spec describes naming each file.
  Changing how Farhelm groups interruptions is outside this plan. Separate failure notices have no such limit.
- Resetting the connection, deleting, replacing or retiring the session, or losing its shell tab still interrupts
  uploads. The recovery card cuts off the main upload but leaves listed shell tabs alone. Farhelm reports interruptions
  once and distinguishes a request it sent from a file still in the queue. Quit stops everything without waiting or
  reporting. Nothing resumes after a restart.

## Open questions and possible follow-ups

No open product decisions. The next docs refresh should cover waiting paths and background failures in Work in a session
and the Antigravity guide. This plan leaves page edits to that process. The page mapping in `website/CONTRACT.md` now
includes attachments.

## PRs

[#6875](https://github.com/scode/farhelm/pull/6875/changes) keeps uploads running across session switches.

## Checks run, reused and skipped

- Linux x86-64, Ubuntu 24.04. Recorded `cargo nextest run --locked -p farhelm-gui --lib` with four slots and no retries,
  selecting uploads, attachments, recording and voice, session pane and list, terminal, chat, notices, drafts, session
  and main view. On `8491b1be`, all 3,178 passed (`cbd16601-bc1c-4662-aafd-3ca9ef63a595`). The additional open-session
  retirement test passed separately on `7934fb02` (`c1485a48-3205-447d-a7ef-444064d2dcd8`). No runtime skips. Reused for
  unaffected behavior. Subsequent changes were the extra test, spec text and routing, and the wording covered below.
- An earlier run (`66b55108-37bc-41ec-9685-489df8feae3e`) and isolated reproduction
  (`cc509f67-54e7-4d7b-85e5-5e06889bdd4e`) exposed a missing notice when a shell disappeared in the same update that
  opened the recovery card. The disappearing terminal was taking the notice. The unchanged test passed after the fix in
  the 3,176-test run (`6e4e187b-52be-473e-b45b-12eb4b91d64b`) and in the later selection.
- `cargo clippy --locked -p farhelm-gui --all-targets -- -D warnings` passed on `7934fb02` and again after the wording
  changes.
- After the wording changes, 1,694 tests passed on `124ba4b5` with the same runner, covering uploads, attachments, chat,
  notices, main view and terminal tabs (`a585c11a-f55f-44ad-beb9-6f1861006340`). No runtime skips.
- All 820 screenshot comparisons (`python3 scripts/check-gui-goldens.py --jobs 16`) matched on `25f5e1fe`
  (`19f5fee7-f53b-41e2-aefb-e88671d0d438`). Reused because the later wording edits affect failure messages outside the
  captured scenes. Rustfmt, dprint, whitespace, changelog and test-delay checks passed. The spec and instruction checks
  reported no errors and 386 and 15 warnings respectively.
- Skipped the workspace suite, live agents, macOS and CI. The changes are confined to desktop upload ownership and
  reporting. Deterministic GUI tests can place replies on either side of the switch and inspect exactly which requests
  survived.

## Review gate

Opus High identified a filtered chat that could reopen as a terminal and cancel its upload, and a late paste refusal
that could disappear into a hidden tab. Both fixes have regression tests. The reviewer confirmed the repairs, including
reuse of the existing stream kind, and suggested the added retirement test.

The combined PR and stack spec review found two omissions in the upload summaries and two missing links between specs.
Both reviewers on the independent delta pass found the corrections clean at `25f5e1fe`. Gemini 4 Neon High through
Antigravity suggested naming the destination inline and explaining chat failures in terms of the draft. Both wording
fixes were verified locally after that review.

### Landing

#### What else landed

Nine plans landed together in this round, this one second. The others are `active-downloads-list`,
`menu-escape-focus-and-waiting-forms`, `chat-malformed-requests-and-transcript`, `chat-shortened-file-edits`,
`recipe-reconnect`, `close-chat-speech`, `close-dialog-scroll` and `close-request-length`.

Since this plan was started, main had also gained these, besides the bookkeeping of the plans:

- `delete-trash-and-bell-notices` (#6816, #6820, #6825, #6834, #6837 and #6843) and `chat-restart-and-helper-cleanup`
  (#6830, #6836, #6838 and #6849).
- A TODO entry (#6858).
- Changes to the instructions for agents, to the tool that checks them and to a tool that counts review costs (#6859,
  #6866, #6874 and #6876), and plans for 59 of your review decisions (#6863).

`active-downloads-list`, just before this plan, changes the same rules about notices and about what ends when the
window's connection starts over. The landing joined the two in #6875. When the window loses its connection to the helm
and starts over, it now ends all running downloads first and then the uploads. The uploads are reported by file name.
The downloads are covered only by the general notice about the lost connection. Deleting a session ends its uploads but
not its downloads. The two don't affect each other otherwise.

#### The landing's review

Two reviewers shared the written rules between them, checked this plan against them, and read its code and tests for
bugs. One more read all nine plans of the round against each other and against what main gained. They found nothing to
fix and nothing that needs a decision from you. The landing changed nothing after the review.

#### What changed in the report

- The commits and test results in the report are from before the landing's rebase. The results below are from after it.
- The PR is no longer a draft.
- The rest still holds.

#### Leftovers

From the report, all left by the executor:

- When an interruption stops several uploads, its banner names up to three files and counts the rest. Two of the written
  rules say that it names the files. It has worked this way since well before this plan. The executor left it because
  how interruptions are grouped is outside the plan. The code and the rules still disagree for more than three files,
  and nothing tracks it.
- The website's page on working in a session and the guide for Antigravity don't describe paths that wait for you or
  notices about uploads that failed out of view. Only a docs refresh may edit them, so the plan and the landing left
  them. The page list that a refresh works from now includes attachments, but no note tracks this one.

From the plan and the review:

- Quitting Farhelm stops uploads without a warning, as before. The plan left it that way.
- A waiting path has Copy and Dismiss but no Insert. The plan had said no Copy either. The executor asked about it, and
  the landing monitor answered for you and kept Copy, because every other path in that strip has it. TODO.md lists this
  under "Plan decisions to revisit".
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
