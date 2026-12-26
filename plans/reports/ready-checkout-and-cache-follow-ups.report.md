## What this was about

A host could keep a ready checkout that a launch declined until the supervisor restarted. A failed attempt to prepare
one could also skip maintenance of the shared cache that ordinary clones use. Settings mentioned only the ready
checkout, and neither copy had a way to free the disk space on demand.

Farhelm now sets declined copies aside for background deletion, normally just after the launch, even if the ordinary
clone fails. Failed preparation or building still gets a cache maintenance pass within the original time budget unless
cancelled. Each host checks for copies unused for over 30 days at startup and about every day it spends awake.

## Things you should know

- Settings → Checkouts has the agreed **Cached repositories** card below the switch. **Clear cache** removes both copies
  on one connected host without asking again, even with the switch on. It cancels outstanding ready builds. Busy
  repositories are skipped. A later checkout can take longer and prepare a new copy. Session-owned hosts are omitted. No
  host is woken up.
- Working checkouts and Trash are outside cleanup. One old exception matters. A working checkout made by an older build
  inside a ready checkout can be deleted with it. New checkouts there are already refused (R-B9MTB). A launch that might
  have moved files keeps its claim for startup cleanup, as does a copy that couldn't be opened or renamed. Runtime
  cleanup leaves those alone.
- Turning the switch off asks connected hosts to discard ready checkouts without waiting. A busy repository or offline
  host can keep one until that repository's next checkout or expiry. Reconnecting sends no reminder. Importing an off
  setting sends no request. A quick switch back on can race a discard already sent. Ordinary clones still use the shared
  cache.
- A clear reports counts and the first error. One repository can count as both cleared and failed when only part was
  removed. If the host disappears, the result stays in Settings without a button. After 20 seconds without a reply,
  Settings reports uncertainty. The clear can still finish. Closing Settings drops the result and does not cancel the
  clear. Late failures go to logs, without a notification. A closing save leaves Settings open during a clear, and
  import waits for the user to retry.
- Hosts need an update for the new protocol. The stack took version 121 and main has already reached 122. Renumber at
  landing per the careful rebase instructions.

## Open questions and possible follow-ups

No decision needed. The next docs refresh should explain both copies, timing and the new button on the session and
Settings pages. A note records this because code plans leave those pages to the docs flow. The original feedback about
the hidden cache moved to the user experience effort before execution. Its entry there is now removed along with the
other feedback item and all three covered TODOs.

## PRs

- [#6860](https://github.com/scode/farhelm/pull/6860/changes) Delete declined copies after launch.
- [#6862](https://github.com/scode/farhelm/pull/6862/changes) Maintain the cache after preparation fails.
- [#6878](https://github.com/scode/farhelm/pull/6878/changes) Clean up daily, on switch-off and on request.
- [#6900](https://github.com/scode/farhelm/pull/6900/changes) Clear both copies per host from Settings.

## Checks run, reused and skipped

Recorded Linux x86-64 runs used `cargo nextest run --locked` with four slots and no retries.

- Reused 46 launch, take and cleanup tests at a407dffd (a8cbb465-d898-45c7-be7d-a2f61c9f8c3b) and 33 builder and
  consolidation tests at 2fd12431 (0688d028-e9d8-4742-9c9b-870d8c0ce7fa) for the first two PRs. Only comments and specs
  changed before submission. Later worker changes got their own runs below.
- The first route test build lacked a qualified name (52c485b1-0e06-4c40-a885-52360b2da841). After repair, 121 passed
  across the wire, supervisor, helm and checkout end-to-end tests at a7994dc1. One dispatch test failed after the new
  assertions (3410d975-9f46-42ac-9a1c-723420e2402a), matching the known host disappearance race. An interrupted retry
  gave no evidence. The isolated case passed at 812fd4d3 (8a213226-215b-4ae8-87e4-20c6e17b045f). Reused those
  observations because later edits left dispatch and the wire unchanged.
- Four Settings failures (6931f72a-d392-4c5b-b609-53dd2c8adbd6) included a clipped error and clicks outside the visible
  area. Two reproduced before the new card (0639936b-cbd8-41b2-869e-a7b2bdb77bce). Shortened the help and scrolled
  before test clicks. With the final wording, 642 Settings and supervisor cache tests passed at c842ea3d
  (bc707476-6652-4121-9eb7-eb976e8eb8e3) and 588 Settings tests passed with the card at 0ed81d7a
  (975e8fb8-82da-4c27-8203-1d5e51efb58d), including lost-host focus and failures.
- Full `check-gui-goldens.py --update` renders at those revisions passed (9bebd3c6-08fa-4c84-aa62-5c52e3b460f8,
  7357c657-07db-46a3-9591-6ab49013caad). Inspected and published the changed Checkouts pictures. Only picture IDs
  changed afterwards. One interrupted capture produced no evidence.
- Formatting, sleep, instruction, spec, TODO and changelog checks passed with existing warnings. All-target Clippy
  passed at 5d4b3139 before the final focus assertion, comments, wording and pictures. No full workspace or platform
  matrix run. The focused runs cover the affected launch, host and GUI paths.

## Review gate

Opus High reviewed each PR and the later test and host-row fixes. The spec reviews included independent delta
verification on the last two PRs. The four-part stack review at 5a0bcb48 was followed by local corrections to comments
on late replies and old nested checkouts. Gemini 4 Neon High reviewed the whole stack. Addressed six wording findings,
including a timeout that sounded like a definite failure. Verified the copy locally against the rules and reran affected
tests. No new routing or unresolved review findings.

### Landing

#### What else landed

Nineteen plans landed together in this round, this one second. The others are `late-action-bell-notifications`,
`delete-jobs`, `confirm-trash-row`, `confirm-old-template`, `confirm-tensorlake-key`, `import-losses`, `confirm-adopt`,
`confirm-takeover`, `forget-host`, `uninstall-local-loss`, `voice-send`, `claude-endpoint`, `expired-signin`,
`new-tab-focus`, `sandbox-origin`, `linux-survivors`, `checkout-lifetime` and `close-restart-screen`.

Since this plan was started, main had also gained these, besides the bookkeeping of the plans:

- `approval-card-focus-and-shortcut` (#6815, #6824 and #6833), `sidebar-width-drag-and-read-state` (#6822, #6828, #6832
  and #6841), `bulk-action-prompts-and-marks` (#6827, #6831 and #6839), `delete-trash-and-bell-notices` (#6816, #6820,
  #6825, #6834, #6837 and #6843) and `chat-restart-and-helper-cleanup` (#6830, #6836, #6838 and #6849).
- `active-downloads-list` (#6842, #6853 and #6864), `background-file-uploads` (#6875),
  `menu-escape-focus-and-waiting-forms` (#6847, #6856, #6861 and #6868), `chat-malformed-requests-and-transcript`
  (#6845, #6848, #6850 and #6857), `chat-shortened-file-edits` (#6844, #6846 and #6852) and `recipe-reconnect` (#6872).
- The round before this one: `session-activity-and-status-follow-ups` (#6865, #6871, #6879 and #6890),
  `close-and-delete-frozen-shell-tabs` (#6851 and #6867), `guarded-advice` (#6880), `preserve-isolation` (#6881),
  `edit-hidden-command` (#6883), `mac-uninstall-list` (#6882), `fresh-template-base` (#6884), `grant-reach` (#6893),
  `settings-consent` (#6888), `interrupt-jobs` (#6895), `suspend-limits` (#6885), `restart-jobs` (#6886),
  `tab-job-lifetime` (#6891) and `replace-history` (#6894).
- Small plans that only record that you closed a finding: `close-chat-speech` (#6869), `close-dialog-scroll` (#6870) and
  `close-request-length` (#6873).
- A TODO entry (#6858) and plans for 59 of your review decisions (#6863).
- Changes to the instructions for agents and to their tools (#6859, #6866, #6874, #6876, #6917, #6918 and #6931).
- Corrections to the written rules (#6914), records of the product council's opinions (#6912), and TODO entries and
  follow-up plans (#6915, #6920, #6921 and #6928).

None of them changes how ready checkouts or cached repositories work. Main had taken protocol version 122, so this
plan's version moved from 121 to 123 (#6878). `checkout-lifetime`, later in this round, only describes who looks after
things outside a checkout.

#### The landing's review

Four reviewers shared the written rules between them, checked this plan against them, and read its code and tests for
bugs. One more read all nineteen plans of the round against each other and against what main gained. They found one bug
to fix and nothing that needs a decision from you.

If you stopped a session while Git was still cloning, the new daily cleanup kept skipping that repository, however old
its copies were. That ended only when you checked it out again, used **Clear cache** or deleted the session, or when the
supervisor restarted. The cleanup now stops waiting for such an attempt after a day (#6878). A clone that is still
running is protected in other ways. The first version of the landing's test for this didn't work, and the second one
does. More reviewers, who hadn't seen the first review, then read all the landing's fixes.

#### What changed in the report

- The commits and test results in the report are from before the landing's rebase. The results below are from after it.
- The PRs are no longer drafts.
- The report says that the stack took version 121 and must be renumbered. That is done. Hosts need an update for
  protocol version 123.
- The rest still holds.

#### Leftovers

From the report, left by the executor:

- The website's pages on sessions and Settings don't describe the two copies, their timing and the new button. Only a
  docs refresh may edit them, so the plan left a note for that (`ready-checkout-limits`).

From the landing's review:

- If a declined copy can't be renamed for deletion, the log line leaves out the reason that the system gave. The copy
  still goes at the next startup. It is a detail of a log, so the landing left it. Nothing tracks it.

The landing leaves nothing else.

#### Checks

Checks run now, on the nineteen plans of this round together. The first reviewers read commit 3bf864ec, the second group
57d3fd54 and the third a3634a00. After a3634a00 the landing changed only two code comments, the names of two tests in a
written rule, and the list of reference pictures. It also moved the round onto what main had gained meanwhile (#6921,
#6928 and #6931), which changes only planning tools, agent instructions, TODO entries and queued plans. That made commit
ffa689b2. The landing checked those changes itself. Merging gives the commits new ids.

On the test worker (Linux on arm64), at a3634a00:

- All unit tests of the desktop app, `cargo nextest run --locked -p farhelm-gui --lib`; all 6835 passed, 19 more are
  ignored by design (run 2787c40f-d37e-4f02-bfb0-2ce81699cca7).
  `cargo clippy --locked --workspace --all-targets --keep-going -- -D warnings` passed.
- The two suites that drive the real app, `scripts/test-worker/test-worker.sh gui smoke lifecycle`. Of 49 tests in the
  first, 48 passed, and the one that pastes is always skipped on Linux (run 520fe1cd-d019-4bf0-9509-8fdae503ef65). Every
  step of the second passed (run c57e979e-e000-4909-9708-7564955f754e).

On two rented cloud machines (Linux on x86_64):

- All tests except the app's, `cargo nextest run --locked --workspace --exclude farhelm-gui`, at cb3630d8; all 8103
  passed, 180 more are ignored by design (run a3bbd1eb-6b16-4007-a6b0-61782a3eccec). One of them,
  `the_protocol_survives_a_login_zsh`, passes without checking anything where zsh is not installed, as here.
- After cb3630d8 the landing changed the daily cleanup of cached repositories and the text about Uninstall outside the
  app. The tests of those two and of the helm's channel to the window,
  `cargo nextest run --locked -p farhelm-supervisor -p farhelm-helm --lib` with a filter for them, ran on the final
  version of that code; all 136 passed (run b56d47b4-e7a8-415e-9823-ed106e6fca3b).
- The app's reference pictures, `python3 scripts/check-gui-goldens.py --update`, on the final version of the app's code
  (run 43084733-ac51-4b0e-92f4-35ee89b7abe7). Compared with the pictures that the plans had recorded, only the Uninstall
  question differed, in the light and the dark theme, because the landing made its text longer (#6904). The landing
  looked at both and published them.

On the development machine, at a3634a00, these passed: `python3 -B scripts/test-gui-agent.py` (98 tests of the tool with
which agents drive the app, run 5a333f39-47da-43c7-858e-406d05df7452), `python3 -B scripts/check-gui-lints.py`,
`python3 scripts/check-crate-layering.py`, and `python3 -B scripts/spec-for check` at each of the round's 24 commits.
These passed at ffa689b2: `python3 -B scripts/spec-for check` (0 errors), `cargo fmt --all --check`,
`python3 scripts/check-agents-md.py`, `python3 releasing/check-changelog.py format`,
`python3 -B scripts/todo-picker.py check`, `dprint check` (Markdown formatting) on the changed files, and
`python -B scripts/check-test-sleeps.py` with the isolated interpreter.

Earlier runs that failed, and why:

- The first build didn't compile, because plans of this round and main meet in the same code (run
  05c0a143-14c5-43b6-a2a0-a7551bf449d5). The landing fixed it.
- One app test then failed, because two plans of this round treat a tab that opens late differently (run
  2f3d504d-9102-4c66-b713-4151175d616a). The landing joined them (#6913).
- After the first fixes, three app tests failed (run 75131f3b-f1d7-46bc-8122-c07745099d23), and after the second fixes
  two (run 6c5ee3b1-f956-4198-b392-14b5475ba5eb). They expected the earlier words or steps. The landing updated them.
- The first version of the landing's new test for the daily cleanup failed, because the test itself was wrong (run
  ed4f4826-dc79-4b65-8ec0-e5ffb8d5df7e).

Reused: nothing from the reports. Their runs are from before the rebase.

Skipped:

- A Mac, a real agent, a real screen reader and a real cloud sandbox. The tests use stand-ins.
- The project's own on-demand CI. Landing does not require it.
