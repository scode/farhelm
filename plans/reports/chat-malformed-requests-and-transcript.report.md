# Chat permission choices, damaged messages and replies

## What this was about

Two choices on a permission request could send the same answer. Even Reject could send Allow. Farhelm now cancels the
request and explains why if a choice has no name or its answer is missing, empty or shared. This also applies to
requests saved before an update. The conversation stays open.

A damaged permission request or question could look like an ordinary update when its ID came after the damage. Farhelm
now recognizes those request types ahead of the body, always warns and lets one press of Interrupt end the affected turn
locally. Ordinary damaged updates still just warn.

Chat now renders and copies code between matching tilde fences like code between backtick fences. A one-line
`~~~cargo test~~~` stays visible. When a new prompt overtakes a turn, the earlier turn keeps its work counts without a
misleading “Worked for” time. Running tools stay active and their results update the same rows, even after a reconnect.

## Things you should know

- A bad saved request stays hidden while the supervisor catches up. It doesn't put the session in Waiting. If the agent
  isn't reading, new input can briefly be refused. Cancellation releases queued prompts in order once nothing else holds
  them back.
- As agreed, extra text after a complete update on the same line counts as lost output. That can fail a reload or
  Guarded clear. Past 4 MiB only the first 512 bytes survive, so Farhelm can miss trailing text.
- Older conversations recorded overtaken turns as finished and keep their times. An empty turn immediately followed by a
  prompt still shows no completion row. Overtaking alone doesn't cancel tools. The supervisor still cancels outstanding
  calls at the next normal end. A viewer receiving no such result keeps showing them as active.
- The wire protocol moves from 120 to 121 in this stack because older viewers cannot decode the new ending. No database
  or checkpoint format change.

## Open questions and possible follow-ups

The Antigravity guide still describes the earlier turn as finished. Update it at the next docs refresh. Regular code
plans leave the published guide alone.

## PRs

- [#6845](https://github.com/scode/farhelm/pull/6845/changes) cancels unusable permission requests.
- [#6848](https://github.com/scode/farhelm/pull/6848/changes) recognizes damaged requests regardless of ID order.
- [#6850](https://github.com/scode/farhelm/pull/6850/changes) recognizes tilde code fences.
- [#6857](https://github.com/scode/farhelm/pull/6857/changes) distinguishes overtaken turns from finished ones.

## Checks run, reused and skipped

- On Linux, recorded `cargo nextest run --locked` with four slots and no retries. The final supervisor
  `--lib -E 'test(direct_agent::)'` run passed 521 tests including restored requests and warning text
  (e92f2461-0706-4290-88d9-64c5fd31f13b).
- Reused the combined GUI, supervisor, proto and farhelm library and e2e run at f4918d5a, selecting `direct_agent::`,
  `direct_agents::` and the version pin (b85117f1-5dd5-48c6-89fe-435077c1ba71). All 1,796 selected tests reported a
  pass. The login zsh pre-step skipped because zsh was absent. The chat screenshot comparison
  `check-gui-goldens.py --scene 'direct-agent-*'` matched (0806ee2c-640f-440e-b2da-256e19796234). Only supervisor
  warning copy, corresponding assertions and comments changed afterwards. The supervisor rerun covers them.
- An early retry fixture closed its output prematurely. Keeping it open fixed the test. A stale queued-prompt assertion
  reproduced alone and now checks the new ending and event order. A clean build without incremental compilation
  succeeded after a compiler crash and a missing dependency artifact.
- Checked touched Rust and Markdown formatting, whitespace, spec structure, instruction links, changelog format, test
  delays and TODO assignments. No errors. Skipped unrelated suites and opt-in live agents. The recorded fixtures
  exercise the changed protocol and view without vendor turns.

## Review gate

Opus at high effort reviewed each PR. All findings addressed. The first spec review caught a case where a queued prompt
could go to the old run after Restart closed it. The correction and the fourth PR's queued-prompt test were verified by
delta reviews. The other two PRs reviewed clean. The whole stack was reviewed, then corrected locally for two stale
comments. Antigravity's Gemini 4 Neon High review led to three warning edits, removing redundant titles and explaining
what choices would send.

### Landing

#### What else landed

Nine plans landed together in this round, this one fourth. The others are `active-downloads-list`,
`background-file-uploads`, `menu-escape-focus-and-waiting-forms`, `chat-shortened-file-edits`, `recipe-reconnect`,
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

`chat-restart-and-helper-cleanup` changed how the chat reads conversation IDs it can't use and what it remembers for a
Restart (#6830 and #6849), in the same code that this plan changes for damaged messages. The two fit together. A damaged
permission request during a start now fails the start, as the newer rule says.

`chat-shortened-file-edits`, next in this round, also changes what the host sends to the app. This plan takes protocol
121 as the report says, and that one takes 122.

#### The landing's review

Three reviewers shared the written rules between them, checked this plan against them, and read its code and tests for
bugs. One more read all nine plans of the round against each other and against what main gained. They found no bug in
what the plan does and nothing that needs a decision from you.

The landing then changed two things in #6857, neither in what the app does:

- The finding `overtaken-prompt-shows-turn-complete` was still in the feedback queue, although this plan fixes it. It is
  gone now.
- A comment in a test said that a turn overtaken by a newer prompt ends as finished. It now says what happens.

Two more reviewers, who hadn't seen the first review, read these changes and found nothing wrong with them.

#### What changed in the report

- The commits and test results in the report are from before the landing's rebase. The results below are from after it.
- The PRs are no longer drafts.
- The report's runs are also from before #6830 and #6849 changed the same code. The runs below cover both together.
- When this whole round is in, the protocol number is 122, not 121.
- The rest still holds.

#### Leftovers

From the report, all left by the executor:

- The guide for Antigravity still says that a prompt sent during a turn ends that turn as finished. Only a docs refresh
  may edit it, so the plan and the landing left it. No note tracks it.
- Conversations from before this change keep "Worked for" on turns that were overtaken. The old records don't say which
  ones were.
- When a damaged message is longer than 4 MiB, Farhelm keeps only its first 512 bytes, so it can miss that more text
  followed it. You accepted this at planning.

From the landing's review:

- The code that reads a damaged message looks at it up to three times. The third time only matters for a message that
  names its type twice, one of them garbled, and no known agent sends that. All three reviewers called it more than the
  plan needs, and none found harm in it. The landing left it, because taking it out would change tested code for no
  visible gain. Nothing tracks it.
- Nobody tried this with a real agent. The tests replay recorded messages.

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
