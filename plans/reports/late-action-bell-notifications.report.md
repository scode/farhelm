### What this was about

After 20 seconds a slow host could leave a red message on a session for hours, even after a successful restart. If the
action failed later, the reason often went only to a log. Farhelm now says it's still waiting. Once it gets the result
it clears the waiting line. Each notification distinguishes a failure from an answer Farhelm couldn't confirm and names
the action, host, session and reason.

### Things you should know

As agreed, only problems that arrive after Farhelm's 20-second wait go to Notifications. A timeout reported by the host
itself still shows as an error where you acted. Each failed launch gets a separate entry. Rename also shows the reason
in the open editor. Saving the same title twice exposed a gap in the proposed title check. An earlier success could
close the editor while the second Save was still pending. The editor now checks which Save finished, even if both finish
before the window updates. It closes only on its own success with a matching title and unchanged draft.

A terminal tab that opens late appears without taking focus. Two closes on one session settle independently. A tab
that's already gone counts as closed and adds no notice.

The agreed limits still apply. If Farhelm couldn't save the notice or a filter hid the session during a success, the
line can stay until the session's next action or a window reset. Repeating an action before the first finishes can clear
the second line early. Its own late failure still reaches Notifications.

### Open questions and possible follow-ups

No decision needed. The launcher can still offer another launch after a slow one succeeds. The plan left that separate
because matching a new session to its launch is outside this change. The existing feedback about that risk stays open.
The guide still describes errors staying on the row. I left a pointer for the docs refresh because code plans leave
guide edits to that separate pass.

As agreed, if a success arrives just after the helm removes a host or adopts a new identity, one small record can remain
in memory until the helm restarts. The plan accepted that cost to keep cleanup simple.

### PRs

- [#6887](https://github.com/scode/farhelm/pull/6887/changes) Report late problems with session actions and launches.
- [#6889](https://github.com/scode/farhelm/pull/6889/changes) Clear waiting messages and protect edits made during a
  slow rename.
- [#6892](https://github.com/scode/farhelm/pull/6892/changes) Report late terminal tab outcomes across disconnects.

### Checks run, reused and skipped

On Linux, the recorded Rust test runs used four slots, no retries and selections from
`cargo nextest run --locked -p farhelm-helm -p farhelm-proto -p farhelm-helm-client -p farhelm-gui --lib -E 'test(/…/)'`.

- Session routes, notices and list updates passed 935 tests on `c789c18d` (run `6d19fccc-a623-4c17-a52f-58c784280a70`).
  An initial warm build caught a partial edit. Run `2c953d80-eb9b-4228-9471-6d4b35890665` then caught a missing field in
  a test fixture. Neither reached runtime.
- Operations, session list, launcher, notices, main view and drafts passed 2,020 tests on `b092f433` (run
  `9405d45a-74b9-4d96-92b4-0996c622ef58`).
- Tab and related tests on `3c26027e` passed 725 of 727 (run `a3fc507a-548c-4c55-aae7-9a58e9b603d1`). Two new tests sent
  notices without installing the initial feed. I corrected both fixtures.

  All five focused checks passed on `13a4ae52` (run `f43b912f-1e88-40d7-84f6-52cd3afc7f16`), including both failures.
- The Rename dialog, tab strip, terminal tabs, session rows, Stop notices and launcher passed the screenshot comparison
  on `13a4ae52` (`scripts/check-gui-goldens.py`, run `bdb95b0b-9db2-45cf-b4ce-91a88ad43e67`). The later edits to Save
  handling and notice wording didn't change the scenes. I reused this comparison.
- Intermediate checks on overlapping Saves passed 838 tests on `d8a9d23e` (run `ba32526f-a44f-4417-b996-f06f855cbdbe`)
  and one cleanup test on `1664e71e` (run `a72372a9-1d32-4d9f-86da-421d951159cd`). These covered an earlier design that
  kept the result on the session row. Review found that a filter could hide the row while two failures arrived together.
  The editor now gets its answer even without the row.
- Two builds stopped during compilation with exit 143 (runs `85f95d95-854d-4f73-898f-5bf54646439e` and
  `edaa1076-bd24-48f2-b321-a02bb962b9c5`). Neither ran tests. Splitting the builds reduced peak demand. The helm passed
  196 tests on `7684f90a` (run `15e40c61-7e67-47f6-9322-902c726d3f67`), including both reply orders, filtered sessions
  and tab IDs containing colons. The GUI, client and protocol passed 759 on `94d6e5a1` (run
  `3130a1a4-0faf-4ac3-8452-11542babe15a`), including a host disconnecting after Save.
- On `e5df8fd8`, the same tree as `05a5c037`, I reran the affected checks after the wording review. The helm passed 118
  (run `8c2ec322-a4fc-44f7-8710-9ba8e1b1641c`) and the GUI passed 192 (run `4db01cf0-3874-4e15-981d-053fcea5369f`). The
  other checks above still cover the unchanged behavior. No runtime skips in the passing selections.
- Rust formatting, dprint on changed Markdown, changelog format, instruction links, test delays, TODO references and the
  spec checker passed. The spec checker reported 383 warnings and no errors. I skipped the full workspace and real agent
  runs because the tests above exercise the slow host replies and UI updates directly.

### Review gate

Opus High reviewed each PR. I addressed the findings, including the cases where a host reconnects or the editor outlives
the session row. The whole stack went through spec review and independent reviews of the corrections. I verified the
last summary clarification and wording changes locally. No decision remains open.

Gemini 4 Neon High found four wording issues. I revised the waiting message, identified the launch or restart in the
window banner, clarified what happens when a host changes and named terminal tabs explicitly in Notifications.

### Landing

#### What else landed

Nineteen plans landed together in this round, this one first. The others are `ready-checkout-and-cache-follow-ups`,
`delete-jobs`, `confirm-trash-row`, `confirm-old-template`, `confirm-tensorlake-key`, `import-losses`, `confirm-adopt`,
`confirm-takeover`, `forget-host`, `uninstall-local-loss`, `voice-send`, `claude-endpoint`, `expired-signin`,
`new-tab-focus`, `sandbox-origin`, `linux-survivors`, `checkout-lifetime` and `close-restart-screen`.

Since this plan was started, main had also gained these, besides the bookkeeping of the plans:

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
- Changes to the instructions for agents and to their tools (#6917, #6918 and #6931).
- Corrections to the written rules (#6914), records of the product council's opinions (#6912), and TODO entries and
  follow-up plans (#6915, #6920, #6921 and #6928).

Two plans changed the same code as this one.

- `menu-escape-focus-and-waiting-forms` (#6868) had made the message about a waiting launch name its session. The
  landing fitted this plan's "still waiting" message into it (#6889). The banner now names the session and says what the
  host has yet to confirm: that it was started, replaced or restarted.
- `new-tab-focus`, later in this round, selects the opening tab at once. If the host takes more than 20 seconds, that
  tab says that the open is delayed and keeps discarding what you type until you dismiss it or switch. If the shell
  opens later, it appears as a separate tab, as this plan intends.

#### The landing's review

Four reviewers shared the written rules between them, checked this plan against them, and read its code and tests for
bugs. One more read all nineteen plans of the round against each other and against what main gained. They found nothing
that needs a decision from you and nothing to fix in this plan's code. A separate wording review found that the banner
about a slow launch said only that "the request" may fail. It now names the launch, Replace or Restart (#6889). More
reviewers, who hadn't seen the first review, then read all the landing's fixes.

#### What changed in the report

- The commits and test results in the report are from before the landing's rebase. The results below are from after it.
- The PRs are no longer drafts.
- The report says that the launch or restart is identified in the window banner. That holds, with the newer words
  described above.
- A terminal tab that opens late still appears without taking focus. But the keyboard is then on the opening tab, not on
  the agent, unless you moved away.
- The rest still holds.

#### Leftovers

From the report, left by the executor:

- After a slow launch succeeds, the launcher can still offer to launch again. That was outside this plan. The open
  report `slow-launch-warning-outlives-success` tracks it.
- The website still says that errors stay on the session's row. Only a docs refresh may edit it, so the plan left a note
  for that (`late-session-actions`).
- If a success arrives just after a host is removed, a small record can stay in memory until Farhelm restarts. The plan
  accepted this.

From the landing's review:

- If Farhelm can't read its list of notifications when you start an action, an older notification for the same session
  and action can clear the waiting line too early. The late failure still reaches Notifications. It is rare and nothing
  is lost, so the landing left it. Nothing tracks it.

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
