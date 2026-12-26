## What this was about

An SSH address can start pointing to a different machine. One click on Adopt used to remove the old sessions from
Farhelm's list and reset the host's settings even if the sessions were still running elsewhere. The maintainer chose to
ask first wherever a user accepts a changed host identity.

## Things you should know

The Hosts row and the host avatar now open the same confirmation. It shows the previous and new IDs and starts on
Cancel. It explains that sessions disappear from the list and may keep running on the old host. All five permissions
reset to asking. For SSH hosts, the warning also covers lost credential choices and outbound tunnels. You can open Host
settings instead to correct the SSH destination. Accepting a new ID doesn't erase files on an unreachable machine.

If the ID changes again, Farhelm still checks the ID you saw. A refusal stays in the question. Cancel and reopen the
menu to see the current ID.

## Open questions and possible follow-ups

None for adoption. The website's host guide still omits the lost listings. Website pages are reserved for a docs
refresh.

## PRs

- [#6906](https://github.com/scode/farhelm/pull/6906/changes) asks before adopting a changed host identity.

## Checks run, reused and skipped

- Recorded Linux `cargo nextest run --locked -p farhelm-gui --lib -E <hosts and unavailable sessions>`. All 494 passed
  on the final wording (a2963588-c09f-4fcb-8c6d-d286bddf8ab7). An earlier test expected focus to move after intervening
  Escape (78cb0afb-4d4b-41a8-9905-4686c99c9b81). Separating the pending Escape and refusal focus checks passed the
  focused retest (69a18f73-542f-4080-bb4e-364457d4d911) and affected suite (a18957c6-23c3-485e-adca-0edb8a56d360).
- Full `python3 scripts/check-gui-goldens.py --jobs 16 --update` runs before and after wording review
  (3c042e3c-75b3-4568-92d2-03f8b2c04931, 54db93c6-015a-443e-8044-91843f915c73). Inspected both changed
  unavailable-session pictures. The warning fits.
- Rust formatting, test delay checks, spec structure and instruction checks passed. Markdown formatting passed for
  changed text. The full triage archive still fails on unrelated frozen entries. Reused GUI all-target Clippy from
  17b53025 and changelog validation from 1525d4f5. Subsequent edits only changed wording, expected strings, pictures and
  the archive link. Skipped broader runtime suites because the helm's adoption operation is unchanged.

## Review gate

Opus High found no blocking bug. Addressed notice handling, refusal guidance, test gaps, stale comments and screenshots.
Neon High reviewed wording. Revised the warning, ID labels and failures, keeping the explicit count of five permissions.
Spec review deferred to landing (#6855). The work follows the approved plan, so the maintainer chose one full review
after rebase for this batch.

### Landing

#### What else landed

Nineteen plans landed together in this round, this one eighth. The others are `late-action-bell-notifications`,
`ready-checkout-and-cache-follow-ups`, `delete-jobs`, `confirm-trash-row`, `confirm-old-template`,
`confirm-tensorlake-key`, `import-losses`, `confirm-takeover`, `forget-host`, `uninstall-local-loss`, `voice-send`,
`claude-endpoint`, `expired-signin`, `new-tab-focus`, `sandbox-origin`, `linux-survivors`, `checkout-lifetime` and
`close-restart-screen`.

Since this plan was started, main had also gained these, besides the bookkeeping of the plans:

- The round before this one: `session-activity-and-status-follow-ups` (#6865, #6871, #6879 and #6890),
  `close-and-delete-frozen-shell-tabs` (#6851 and #6867), `guarded-advice` (#6880), `preserve-isolation` (#6881),
  `edit-hidden-command` (#6883), `mac-uninstall-list` (#6882), `fresh-template-base` (#6884), `grant-reach` (#6893),
  `settings-consent` (#6888), `interrupt-jobs` (#6895), `suspend-limits` (#6885), `restart-jobs` (#6886),
  `tab-job-lifetime` (#6891) and `replace-history` (#6894).
- Changes to the instructions for agents and to their tools (#6917, #6918 and #6931).
- Corrections to the written rules (#6914), records of the product council's opinions (#6912), and TODO entries and
  follow-up plans (#6915, #6920, #6921 and #6928).

`confirm-takeover`, the next plan, changes the same menu code. The landing joined the two (#6902). Both questions now
show a refusal in the same way.

#### The landing's review

This plan had left its check against the written rules to the landing, as you allowed (#6855). Two reviewers shared the
written rules between them, checked this plan against them, and read its code and tests for bugs. One more read all
nineteen plans of the round against each other and against what main gained. They found one thing to fix and nothing
that needs a decision from you. The explanation of a written rule still said that the old installation is gone when a
host's identity changes. It may still be running elsewhere, which is what this question warns about. The landing
corrected it, and a code comment that said the same. The landing also reworded the refusal in the question, after a
wording review (#6902). It now gives the reason first and then says: "If the host ID or state changed, cancel and reopen
the host menu." More reviewers, who hadn't seen the first review, then read all the landing's fixes.

#### What changed in the report

- The commits and test results in the report are from before the landing's rebase. The results below are from after it.
- The PR is no longer a draft.
- The rest still holds.

#### Leftovers

From the report, left by the executor:

- The website's page on managing hosts doesn't say that Adopt removes the old sessions from the list. Only a docs
  refresh may edit it, so the plan and the landing left it. No note tracks it.

From the landing's review:

- Adopt also forgets the old host's recent launches and folders. The question doesn't say so. The plan lists what the
  question must name, and these aren't on that list, so the landing left it. The open report
  `adopt-breaks-templates-and-recents` tracks what Adopt does to them.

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
