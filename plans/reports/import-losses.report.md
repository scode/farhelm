## What this was about

Importing a configuration recreates remote host entries. Even importing your own export loses the way you organized
remote sessions. The maintainer chose to keep replacement and warn about the loss before you confirm.

## Things you should know

Export help now explains what the file leaves out. The import question warns that remote sessions lose their group
memberships, pins and pin order, mutes and read marks. The list of recent remote folders goes away too, even if you
import the same hosts. Groups left empty disappear. Local sessions keep their organization. Remote sessions and files
stay on their hosts. On small windows you may have to scroll for the details about what stays.

## Open questions and possible follow-ups

The question still doesn't list which hosts will disappear or explicitly say their agents keep running. I left that
separate request in the feedback queue because naming missing hosts needs more information from the helm and this
decision covered session organization.

## PRs

- [#6901](https://github.com/scode/farhelm/pull/6901/changes) explains export omissions and warns before import.

## Checks run, reused and skipped

- On Ubuntu 24.04 x86_64, recorded `cargo nextest run --locked -p farhelm-gui --lib` for settings search, transfer,
  import and export with four slots and no retries. All 103 passed on each run, with no runtime skips
  (`2e4dbad6-a4ee-4d32-9be8-7936947ea66a`, `bd992f52-6468-43c7-924b-aa54debaf83e`,
  `c8848a8f-cc2a-4cd4-9802-09d09e6d690c`). This covers accessible wording and visibility at minimum window size with
  matching and mismatched versions.
- Recorded `python3 scripts/check-gui-goldens.py --jobs 16 --update` on the same platform before and after review
  (`a84f8b91-d81f-4048-90a4-31e92b90be7b`, `413c1f17-0518-4188-b488-75f36fe6edbb`,
  `b5441d1c-17ec-42b0-abcb-75c1add141d4`). Inspected and updated the six changed images out of 822, covering export and
  both import dialogs in light and dark mode.
- Reused the latest tests and renders at `ef90c092` because only the reference list and a test comment changed
  afterwards. Rust formatting, Markdown formatting of changed material, instruction, changelog, test sleep and
  whitespace checks passed. Spec checks found no errors and 386 warnings unrelated to the changed rules.
- Skipped live imports, macOS, the workspace suite and CI. Only the displayed text changed in the app. The tests and
  captures exercise the affected screens directly.

## Review gate

Opus High flagged the risk of clipping, missing context and references. I shortened the warning, added a visibility
check, restored the export explanation and corrected the references and changelog. Spec review deferred to landing
(#6855). The work follows the approved plan, so the landing monitor reviews the rebased change. Antigravity (Gemini 4
Neon High) identified three wording issues. I grouped the export omissions, moved the warning about empty groups next to
the other losses and clarified what stays.

### Landing

#### What else landed

Nineteen plans landed together in this round, this one seventh. The others are `late-action-bell-notifications`,
`ready-checkout-and-cache-follow-ups`, `delete-jobs`, `confirm-trash-row`, `confirm-old-template`,
`confirm-tensorlake-key`, `confirm-adopt`, `confirm-takeover`, `forget-host`, `uninstall-local-loss`, `voice-send`,
`claude-endpoint`, `expired-signin`, `new-tab-focus`, `sandbox-origin`, `linux-survivors`, `checkout-lifetime` and
`close-restart-screen`.

Since this plan was started, main had also gained these, besides the bookkeeping of the plans:

- `chat-shortened-file-edits` (#6852) and `recipe-reconnect` (#6872).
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

None of them changes what an import removes. `ready-checkout-and-cache-follow-ups`, earlier in this round, refuses an
import while a **Clear cache** started from the open Settings window is still running. This plan's question is unchanged
by that.

#### The landing's review

This plan had left its check against the written rules to the landing, as you allowed (#6855). Three reviewers shared
the written rules between them, checked this plan against them, and read its code and tests for bugs. One more read all
nineteen plans of the round against each other and against what main gained. They found nothing to fix and nothing that
needs a decision from you. The landing changed nothing after the review.

#### What changed in the report

- The commits and test results in the report are from before the landing's rebase. The results below are from after it.
- The PR is no longer a draft.
- The rest still holds.

#### Leftovers

From the report, left by the executor:

- The question still doesn't list the hosts that will disappear, and doesn't say that their agents keep running. That
  needs more information from the helm. The open report `import-question-hides-lost-hosts` tracks it.

From the landing's review:

- An import also clears the recent setups of the remote hosts, and the question doesn't say so. The plan lists what the
  question must name. Recent folders are on that list and recent setups aren't, so the landing left it. Nothing tracks
  it.
- In the smallest window, no test checks that the new warning shows without scrolling when you also have unsaved changes
  in Settings and the file comes from another version. You can still scroll to it, and no rule promises more, so the
  landing left it. Nothing tracks it.
- The website's Settings page describes import without these losses. Only a docs refresh may edit it, so the landing
  left it. No note tracks it.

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
