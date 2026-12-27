### What this was about

When a directly integrated agent exited while you were typing, the editor disappeared. Restart could bring your draft
back, but you couldn't copy it if Restart was unavailable. Replace opened a fresh session without the draft.

### Things you should know

You chose to keep drafts in memory and warn about losing them even with Skip session confirmations on. Copy draft now
works on the ended conversation and the recovery card. It copies the original text, including characters spelled out on
screen. Restart restores the draft without sending it. Quitting the app still clears it.

Replace warns about unsent drafts even if the agent is still running. One question covers all marked replacements and
identifies which sessions have drafts. Replace with shows the warning on its form. An attachment alone counts. A draft
can appear while a replacement waits, for example when an upload finishes. If the user hasn't seen the warning, Farhelm
holds that replacement for a fresh decision.

### Open questions and possible follow-ups

None for this plan. Warnings on quit and recovery of messages already submitted are separate plans.

### PRs

- [#6955](https://github.com/scode/farhelm/pull/6955/changes) Keep unsent drafts available after an agent exits.

### Checks run, reused and skipped

The first GUI run passed 3,539 of 3,540 selected tests. A new test focused the notices panel instead of Replace. After
switching to the existing keyboard navigation helper, the focused rerun passed. All 3,543 tests in the session list,
pane, launcher, drafts, direct agent and Settings transfer selection then passed at `9754e743`
(`7910c654-f7e0-49d1-8074-a4408048e8a6`). The full screenshot update (`48263dc9-813b-4e34-8f18-00f7c44dd580`) changed
only four Settings pictures. Inspected both themes and updated the references. Rust and Markdown formatting, GUI lints,
test delays, instruction and changelog checks passed. Reused those results at `161a7ed3` because only the four reference
IDs changed afterward. The final spec check reported 382 warnings and no errors. Skipped the wider workspace suite
because the change is local to the desktop and leaves the supervisor and wire protocol untouched.

The initial failure was `d12eeb05-e5d2-40fd-8d62-0616d65b2291`, followed by the focused pass
`a4785e44-c6c3-4ffd-b2bf-2af5312faf84`. Before the final wording edits the broader rerun
`69ded0e7-6adb-42da-a646-553871b8c0a3` and screenshot update `9fce88d7-b8c6-4650-accb-fc0966dc6b76` also passed. The
recorded commands below omit worker and output locations.

```sh
python3 scripts/record-test-run.py --runner nextest --kind development --selection 'ended drafts' --concurrency '4 nextest slots; retries 0' -- cargo nextest run --locked -p farhelm-gui --lib -E 'test(/^(session_list|session_pane|launcher|drafts|direct_agent|settings::transfer_tests)::/)'
python3 scripts/record-test-run.py --runner nextest --kind development --selection 'draft warning focus' --concurrency '4 nextest slots; retries 0' -- cargo nextest run --locked -p farhelm-gui --lib -E 'test(/^launcher::replace_with_tests::replace_with_waits_for_the_draft_warning$/)'
scripts/boat/boat-tests.ts goldens --scratch <scratch> --lease <lease> --budget 1 --type large --out <output> --update
```

### Review gate

Opus High found that an invalid launch could show a draft warning instead of explaining why Replace was unavailable.
Fixed that and tested it. Also clarified the exception for live agents, identified attachments on recovery cards and
kept each card's draft scroll position separate. Applied Gemini 4 Neon High's suggestions to shorten warnings, count
attachments and explain hidden characters only where present. Spec review deferred to landing (#6855).

### Landing

#### What else landed

Five plans landed together in this round, this one second. The others are `recover-waiting`, `mac-activation`,
`invalid-template-keys` and `preserve-final-screen`.

Since this plan was started, main had also gained these, besides the bookkeeping of the plans:

- Two rounds ago: `ssh-signin-service-wait` (#6933), `hooks-quiet-after-uninstall` (#6929),
  `startup-duplicate-and-version-recovery` (#6939), `mac-moved-app-and-retry-schedule` (#6932 and #6938),
  `mac-release-test-evidence` (#6934, #6935 and #6941), `recipe-delete-keeps-snapshots` (#6940),
  `chat-restart-missing-folder-test` (#6942), `mac-dictation-activation-modifiers` (#6944) and
  `delete-empty-tensorlake-without-key` (#6943).
- The round before this one: `uninstall-retained-keys` (#6949), `attachment-lifetime` (#6950) and
  `slow-host-remove-and-forget` (#6945).

`attachment-lifetime` settled that Delete and Replace give no separate warning about attached files. This plan was built
before that, and its warning also counted a draft with nothing but files. The landing changed that, as described below.
`recover-waiting` puts the messages that were waiting on the same card, above the draft.

#### The landing's review

This plan had left its check against the written rules to the landing, as you allowed (#6855). Three reviewers shared
the written rules between them, and read the code and tests for bugs. One more read the five plans of the round against
each other and against what main gained. Nothing needs a decision from you. The landing fixed these:

- Replace warned about a draft that held only attached files, even with Skip session confirmations on, and the card
  counted those files. One of the three reviewers and the reviewer of the whole round found that this goes against your
  decision not to add warnings about attachments (R-80P3Q). Another of the three saw no conflict, because the question
  is about the draft and not the files. The landing followed your decision. A draft now counts only when it has text. A
  draft with both text and files still warns.
- Several written rules didn't mention the new warning yet, or said less than the app does. They now match it (among
  them R-2PHC8, R-HEN3Y, R-4B1FS and R-WCVME).
- The release note could read as if this worked for every agent. It now says which one.

Three more reviewers then checked the landing's fixes across the round, and two more checked the corrections that
followed. The last corrections changed only comments and an open review finding, so the landing compared them with the
code itself.

#### What changed in the report

- "An attachment alone counts" no longer holds. Only text counts.
- A draft can still appear while a replacement waits, but no longer because an upload finishes. The review section also
  says that the card names and counts attachments. It no longer does.
- The report calls recovery of messages already submitted a separate plan. It still is, but `recover-waiting` landed in
  this round, so an open app already shows the ones that were waiting when the host rebooted.
- The commits and test results in the report are from before the landing's rebase. The results below are from after it.
- The PR is no longer a draft.
- The rest still holds.

#### Leftovers

From the report, left by the executor:

- Quitting Farhelm still clears drafts without asking. The executor left it because the pending plan `quit-drafts`
  covers it.

From the landing's review:

- A draft of nothing but spaces or empty lines counts as a draft, so Replace asks and an ended chat shows a box that
  looks empty. One reviewer noticed. It costs one extra question and loses nothing, so the landing left it. Nothing
  tracks it.
- Three docs pages don't mention that you can copy the draft of an ended chat, or that Replace asks about a draft even
  with Skip session confirmations on: the ones on settings, on stopping, restarting and resuming, and on working in a
  session. All three reviewers of this plan raised it. Only a docs refresh may edit those pages, so the landing left
  them. No note tracks it.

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
