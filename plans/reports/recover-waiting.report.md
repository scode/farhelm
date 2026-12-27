### What this was about

After a host reboot, Farhelm could show an interrupted chat without any sign of the messages that had been waiting. The
decision was to keep their text available while the app stays open, without saving it to disk or sending it again.

### Things you should know

The interrupted chat now shows how many messages Farhelm last saw waiting. Copy gets the full text of one message. The
card counts files to add again. Copy before restarting or replacing the session, since that closes the card. Quitting or
resetting the app's connection to the helm clears the in-memory copy.

Delivery is unknown. For example, while you were looking at other sessions, the agent might have received a message
after Farhelm stopped watching that chat. A complete update replaces the old list, even when the new list is empty.

### Open questions and possible follow-ups

A message the host already returned to you leaves this list. If the host then reboots, its own record of the return can
disappear too. Keeping returned messages separately would go beyond this decision to recover the waiting queue.

### PRs

- [#6951](https://github.com/scode/farhelm/pull/6951/changes) lets you copy waiting messages after a host reboot.

### Checks run, reused and skipped

- Recorded Linux runs used four slots and `cargo nextest run --locked -p farhelm-gui --lib -E 'FILTER'`.
  - `test(reboot_queue)` passed both original tests on `802ac5e1799f` (4377c07a-d7ce-4d13-a310-b4ba534bbdc2). After
    review, all three passed on `42a417669284` (cb6c85e0-011b-48b7-9195-61a900071d57). They cover switching sessions,
    reconnect, an empty queue, Copy, file counts, identical messages, UI reset and no resend on restart.
  - `test(direct_agent::) | test(terminal::set::tests::)` passed all 1,315 on `42a417669284`
    (012f4d45-e698-4b3f-9995-dd4104595a33). After wording changes all 1,315 passed again on `e547db6e0c41`
    (2fb78ddd-f5c4-46f2-bdab-cd05a59cb80d), identical in content to `23efe39f4612`. No earlier run was reused.
- Rust and Markdown formatting for the changed material, whitespace, test delay rationales, instruction links, changelog
  format and spec structure passed with 382 spec warnings.
- Skipped an actual host reboot and unrelated suites. The desktop tests drive the interrupted session and the
  replacement agent stream directly. The host and its protocol are unchanged.

### Review

Opus High prompted the warning before Restart, clearer wording about the last observation, file counts, simpler queue
updates and stronger tests. Applied the four Antigravity wording findings, including giving Copy and Restart
instructions only when those actions are available. Spec review deferred to landing (#6855).

### Landing

#### What else landed

Five plans landed together in this round, this one first. The others are `ended-drafts`, `mac-activation`,
`invalid-template-keys` and `preserve-final-screen`.

Since this plan was started, main had also gained these, besides the bookkeeping of the plans:

- Two rounds ago: `invisible-chars-and-undo` (#6936), `ssh-signin-service-wait` (#6933), `hooks-quiet-after-uninstall`
  (#6929), `startup-duplicate-and-version-recovery` (#6939), `mac-moved-app-and-retry-schedule` (#6932 and #6938),
  `mac-release-test-evidence` (#6934, #6935 and #6941), `recipe-delete-keeps-snapshots` (#6940),
  `chat-restart-missing-folder-test` (#6942), `mac-dictation-activation-modifiers` (#6944) and
  `delete-empty-tensorlake-without-key` (#6943).
- The round before this one: `uninstall-retained-keys` (#6949), `attachment-lifetime` (#6950) and
  `slow-host-remove-and-forget` (#6945).

`ended-drafts` puts your unsent draft on the same card, below the waiting messages. Each has its own Copy button.
Nothing else that landed touches this.

#### The landing's review

This plan had left its check against the written rules to the landing, as you allowed (#6855). Two reviewers shared the
written rules between them, and read the code and tests for bugs. One more read the five plans of the round against each
other and against what main gained. Nothing needs a decision from you. The landing fixed three things. The wording on
screen stays the same:

- A screen reader didn't read the advice to copy before you restart or replace the session, and it could miss how many
  files a message had. It now gets both.
- With two interrupted chats, the first message on one card counted as the same item as the first message on the other.
  A Copy button could have kept the look of the other one when you switched. Each message now has its own identity.
- A value that nothing used is gone.

Three more reviewers then checked the landing's fixes across the round, and two more checked the corrections that
followed. The last corrections changed only comments and an open review finding, so the landing compared them with the
code itself.

#### What changed in the report

- The commits and test results in the report are from before the landing's rebase. The results below are from after it.
- The PR is no longer a draft.
- The rest still holds.

#### Leftovers

From the report, left by the executor:

- A message the host already returned to you leaves the list. If the host then reboots, its own record of the return can
  disappear too. In an orderly reboot the host may return waiting messages just before it goes down, and then the card
  has nothing to copy. The executor left it because keeping returned messages goes beyond what you decided. Both
  reviewers noted the orderly reboot. Nothing tracks it.

From the landing's review:

- With Skip session confirmations on, Replace doesn't ask when only waiting messages would be lost. The card does say to
  copy them first. The reviewer of the whole round noted it. The landing left it because the pending plan `quit-drafts`
  covers it.
- If you restart the chat from another copy of the app and the host reboots again before this app opens the chat, the
  card shows the older messages. It says that these are the ones Farhelm last saw, which stays true. One reviewer noted
  it. It is rare, so the landing left it. Nothing tracks it.
- The docs page on what survives what says that a host reboot loses queued prompts. The page on stopping, restarting and
  resuming says something similar. An open app now shows them. Both reviewers named the first page and one the second.
  Only a docs refresh may edit those pages, so the landing left them. No note tracks it.

The landing leaves nothing else.

#### Checks

Checks run now, on the five plans of this round together. Most of them ran on more than one version, because the landing
made fixes in between. The first reviewers read commit 927186bb. The first fixes gave 0a4db1fb, the next gave 45017c4f,
and the last ones, which only change comments and an open review finding, gave the final version fe84d96e. The landing's
fixes change only the desktop app, documents and written rules. So the results from outside the app still count at
927186bb, and all app results at 45017c4f still count. Merging gives the commits new ids.

On the test worker (Linux on arm64):

- All unit tests of the desktop app, `cargo nextest run --locked -p farhelm-gui --lib`, at 45017c4f; all 6931 passed, 19
  more are ignored by design (run ee9d37da-ce64-453a-9f25-1f4c1601f51c). They also passed at 927186bb (run
  73685681-26d1-4d3e-a289-7f90c17e960e) and 0a4db1fb (run 89c5e78e-8a88-4262-8800-82afa69516c3).
  `cargo clippy --locked --workspace --all-targets -- -D warnings` passed at 45017c4f too.
- The first of the two suites that drive the real app, `scripts/test-worker/test-worker.sh gui smoke`, at 45017c4f. Of
  49 tests, 48 passed, and the one that pastes is always skipped on Linux (run 389d3472-0efa-4471-87b8-9206efd95cb7).
  Earlier runs gave the same result at 927186bb (run bd5570ca-9f32-465f-9095-aa30993dbf55) and 0a4db1fb (run
  33d1c3b6-a667-47f8-926b-8d0b0c628ce2).
- The second, `scripts/test-worker/test-worker.sh gui lifecycle`, at 45017c4f; every step passed (run
  d389fb25-b6c6-4305-83e3-0609f16e2dc6). It also passed at 927186bb (run b0e3270f-7389-4205-8a5a-69e407b920fb) and
  0a4db1fb (run 61b39a4d-0ddd-4895-988b-120feb9dcaaa).
- The tests the landing added or changed, on their own. They passed (runs efc80058-a405-487a-b294-232b923351f2,
  5cec1614-0f0a-4e50-90b1-2ce74ae15a45 and 82d61881-69e7-4b44-aef4-fc39ea17110e). Two were also tried with their fix
  taken out, and failed as they should: the one for the Control-click (run 652f7fce-987e-4e13-be8f-87be6189b167) and the
  one for the accent in New's text fields (run 07e6f807-b73e-48fe-a428-312fdbfd6ccb).

On two rented cloud machines (Linux on x86_64):

- Everything else in the workspace, `cargo nextest run --locked --workspace --exclude farhelm-gui`, at 927186bb; all
  8160 passed, 182 more are ignored by design (run f6bb4fea-0c4d-4bc6-9981-926fc19857d2). One of the 8160 skipped
  itself, because the machine has no zsh.
- The reference pictures of the app, `scripts/boat/boat-tests.ts goldens`; all match, so none had to change. They ran at
  927186bb (run 31ca3af4-2bc9-45d4-b5a1-40d5341fa711) and one line of a test before 0a4db1fb (run
  5480d911-f088-4f39-a7ea-0c85480c2084). The later fixes draw nothing differently.

On the development machine these passed at fe84d96e: `python3 -B scripts/spec-for check` at each of the round's five
commits (0 errors and 385 warnings at the last), `cargo fmt --all --check`, `python3 scripts/check-agents-md.py`,
`python3 releasing/check-changelog.py format`, `python3 -B scripts/todo-picker.py check`,
`python3 -B scripts/test-gui-agent.py`, `python -B scripts/check-test-sleeps.py` with the isolated interpreter,
`python3 scripts/check-gui-lints.py`, `python3 scripts/check-crate-layering.py`, and `dprint check` (Markdown
formatting) on the changed files, except the triage archive, which main already had unformatted.

Earlier runs that failed, and why:

- A run of the changed tests after the first fixes didn't compile, because a new test used a private name (run
  5017d05f-e1d0-481e-993f-634f878de4a3). The landing corrected the test.
- The first run of the app's unit tests at 45017c4f failed only the new test for New's text fields (run
  d3747a51-4a40-4493-af5a-1a4612e24a82). The worker had reused the build with the fix taken out. After a rebuild all
  passed.

Reused: nothing from the reports. Their runs are from before the rebase.

Skipped:

- A Mac, a real agent and a real host reboot. The tests use stand-ins.
- The project's own on-demand CI. Landing does not require it.
