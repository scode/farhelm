### What this was about

Narrowing a terminal or enlarging its text could permanently erase earlier output. A hidden tab could lose history
before anyone looked at it. The maintainer chose to keep the same text through a resize, allow fewer long lines and say
when earlier output is gone.

### Things you should know

Scrollback now has room for 12,000 ordinary lines of up to 200 columns each. A blank line counts too. A line that wraps
still costs the same amount of space against the limit. For example, 6,000 full lines of 400 columns fill the same
allowance. Output beyond the limit pushes out the oldest content. Scroll to the top to see the notice.

**An update can shorten an existing terminal's history even before the program prints again.** The landing monitor chose
the same limit and notice for existing sessions. A recovery gap takes priority over the scrollback notice. The separate
16 MiB checkpoint limit still applies. Restart still carries history into a blank terminal. Direct agents keep their own
transcript limits.

The helm and supervisor need matching versions to agree on which lines the viewer should keep. The grid protocol is
now 123. Existing terminal hosts can stay running. Saved sessions use a new snapshot version to distinguish a resize
from an upgrade, and the old format remains readable.

### Open questions and possible follow-ups

None for this change.

### PRs

- [#6926](https://github.com/scode/farhelm/pull/6926/changes) Keep scrollback when the terminal changes size.

### Checks run, reused and skipped

Recorded Linux x86-64 runs used `python3 scripts/record-test-run.py` and `cargo nextest run --locked` with four slots
and no retries. At `41c48f33` the emulator passed 134 tests, the grid model 148, and the selected protocol, supervisor
and GUI tests 365. They cover 10,000 styled lines reflowed beyond 100,000 rows, blank lines, hidden terminals, text
size, reattachment, both upgrade outcomes and the two notices. All nine release memory cases passed. Both new wrapping
cases initially failed at 111 MiB each (run `22896446-7520-49c8-b1a7-bbe12401d78c`). Storing repeated default cells once
per row brought the resize to 57 MiB, with a 58 MiB peak on returning to 200 columns. Natural wrapping used 59 MiB.
Including restore, the two peaks were 66 and 64 MiB against an 80 MiB budget.

- `-p farhelm-terminal-emulator` — `b79d9030-91b5-4fbc-b251-4fe686514088`
- `-p farhelm-grid-model` — `6d847a98-9489-46b1-9133-e43e954a3053`
- `-p farhelm-proto -p farhelm-grid-model -p farhelm-supervisor -p farhelm-gui --lib` with grid, fixture, history,
  resize, replay and snapshot filters — `7cb0c417-be2c-48c1-9f18-e9a7c6bbd7a1`
- `-p farhelm-terminal-emulator --release --run-ignored only --test memory` — `b7cde1e9-4c88-49e6-a494-5f1085158b6d`

The vendor patch reproduced the source tree exactly. Recorded `cargo test --locked` runs with the vendor manifests
passed for Alacritty (168 tests, `da284818-65e8-46e3-bc42-b37ed94b0a36`) and the paired crates (3 tests,
`47ea81cf-4c8b-4b36-94b2-624ce6b412f3`). Reused the standalone vte run at `76604b30` (62 tests,
`93d9dba8-affc-43db-80b3-27ff145e5a42`) because it has no dependency on the changed grid. Reused
`python3 scripts/check-gui-goldens.py --jobs 16 --scene terminal-*` at the same revision
(`7bb6da54-c740-4af7-a2ca-e8f2f1d5beff`). Extracting element construction for the screen reader test left the painting
code and reference scenes unchanged. No selected test reported a runtime skip.

The only later code edit changed the notice text. The visible and screen reader notice test passed again at `c4fd7726`
(`-p farhelm-gui --lib -E 'test(/trimmed_history_shows_its_notice/)'`, `10da13a4-fafd-4a43-9c66-f778b6567d37`). The
fragment, agent instructions, spec structure, test delays, Rust formatting and edited spec and vendor Markdown checks
passed. The spec checker reported 384 warnings, including a wording warning in the approved upgrade text. Skipped the
full workspace, private recordings and extended stress runs because the targeted tests exercise the changed paths,
including saved sessions and hostile output. No live installation was used.

### Review outcome

Two Opus High reviews led to fixes for memory use, repeated allocation, checkpoint warnings, accessibility coverage and
documentation. Independent reviews checked the need for the new snapshot version and row storage. Spec review deferred
to landing (#6855). The work follows the plan and its upgrade decision. Gemini 4 Neon High suggested one wording fix.
The notice now says “Earlier output was dropped to fit the scrollback limit” so users know output is missing even if the
program has printed nothing new.

### Landing

#### What else landed

Twenty-one plans landed together in this round, this one tenth. The others are `sandbox-advice`, `visible-yolo`,
`template-mode-help`, `shared-job-lifetime`, `confirm-batch-replace`, `visible-template-undo`, `temporary-input`,
`mac-tab-away`, `busy-template-keys`, `hold-yolo-to-checkout`, `invisible-chars-and-undo`, `ssh-signin-service-wait`,
`hooks-quiet-after-uninstall`, `startup-duplicate-and-version-recovery`, `mac-moved-app-and-retry-schedule`,
`mac-release-test-evidence`, `recipe-delete-keeps-snapshots`, `chat-restart-missing-folder-test`,
`mac-dictation-activation-modifiers` and `delete-empty-tensorlake-without-key`.

Since this plan was started, main had also gained these, besides the bookkeeping of the plans:

- Two rounds ago: `session-activity-and-status-follow-ups` (#6865, #6871, #6879 and #6890),
  `close-and-delete-frozen-shell-tabs` (#6851 and #6867), `guarded-advice` (#6880), `preserve-isolation` (#6881),
  `edit-hidden-command` (#6883), `mac-uninstall-list` (#6882), `fresh-template-base` (#6884), `grant-reach` (#6893),
  `settings-consent` (#6888), `interrupt-jobs` (#6895), `suspend-limits` (#6885), `restart-jobs` (#6886),
  `tab-job-lifetime` (#6891) and `replace-history` (#6894).
- The round before this one: `late-action-bell-notifications` (#6887, #6889 and #6892),
  `ready-checkout-and-cache-follow-ups` (#6860, #6862, #6878 and #6900), `delete-jobs` (#6896), `confirm-trash-row`
  (#6897), `confirm-old-template` (#6898), `confirm-tensorlake-key` (#6899), `import-losses` (#6901), `confirm-adopt`
  (#6906), `confirm-takeover` (#6902), `forget-host` (#6903), `uninstall-local-loss` (#6904), `voice-send` (#6905),
  `claude-endpoint` (#6907), `expired-signin` (#6916), `new-tab-focus` (#6913), `sandbox-origin` (#6911),
  `linux-survivors` (#6910), `checkout-lifetime` (#6908) and `close-restart-screen` (#6909).
- Changes to the instructions for agents and to their tools (#6917, #6918 and #6931).
- TODO entries and follow-up plans (#6920, #6921 and #6928).

`ready-checkout-and-cache-follow-ups` (#6878) had taken the protocol number that this plan used. The landing moved this
plan to the next one, 124 (#6926). `session-activity-and-status-follow-ups` (#6865) had changed what Farhelm does right
after a resize. The two work together without a change.

#### The landing's review

This plan had left its check against the written rules to the landing, as you allowed (#6855). Three reviewers shared
the written rules between them, and read the code and tests for bugs. One more read all twenty-one plans of the round
against each other and against what main gained. They found nothing that needs a decision from you and nothing to fix in
the code. The short form of one written rule still gave the old condition for when the notice about earlier lost output
goes away. The landing corrected it, and two comments (#6926). Four more reviewers, who hadn't seen the first reviews,
then read the landing's fixes.

#### What changed in the report

- The commits and test results in the report are from before the landing's rebase. The results below are from after it.
- The PR is no longer a draft.
- The report says that the grid protocol is now 123. It is 124.
- The rest still holds.

#### Leftovers

From the report, left by the executor:

- An update can shorten the history that an existing terminal already has, if its lines are very long. With lines of 400
  columns, up to about half can go. The landing monitor allowed that on your behalf when the plan was blocked. You can
  still change it. TODO.md lists it under "Plan decisions to revisit".

From the landing's review:

- The website's page on working in a session promises "at least 10,000 lines of scrollback". That can now be untrue when
  many lines are longer than 200 columns. Only a docs refresh may edit it, so the landing left it. No note tracks it.
- A very narrow terminal can now keep many more rows than before. One reviewer estimated about 150 MB for a terminal one
  column wide. Nobody measured it. The rule on memory speaks only of 200 columns, so nothing is broken and the landing
  left it. Nothing tracks it.

The landing leaves nothing else.

#### Checks

Checks run now, on the twenty-one plans of this round together. The first reviewers read commit 343f098e. The landing
then made its fixes, which gave commit 747152d3, and the follow-up reviewers read that. Their findings led to two more
fixes in the session launcher, which made 41cb5ec4. Two more reviewers read those and found no bug. They pointed out two
wrong comments. The landing corrected them, which made 880f7b5b, the final version. No test ran again after that.
`cargo fmt --all --check` and `python3 -B scripts/spec-for check` passed on it. Merging gives the commits new ids.

On the test worker (Linux on arm64):

- All unit tests of the desktop app, `cargo nextest run --locked -p farhelm-gui --lib`, at 41cb5ec4; all 6896 passed, 19
  more are ignored by design (run 09efc331-f530-40ea-885a-ef66ec50043c).
  `cargo clippy --locked --workspace --all-targets --keep-going -- -D warnings` passed there too.
- The tests of the part that starts the desktop app, `cargo nextest run --locked -p farhelm-desktop --lib`, with the
  fixes; all 207 passed (run 20129108-4e4b-43f5-a3bb-6855c301c0f8). That part didn't change after it.
- The two suites that drive the real app, `scripts/test-worker/test-worker.sh gui smoke lifecycle`, at 343f098e. Of 49
  tests in the first, 48 passed, and the one that pastes is always skipped on Linux (run
  6bf73cea-5dab-474a-a4ed-b64f0ece7ecb). Every step of the second passed (run 6e608680-3fb4-4f47-a3e5-7ddc17fcfa11).

On two rented cloud machines (Linux on x86_64):

- All tests except the app's, `cargo nextest run --locked --workspace --exclude farhelm-gui`, at 343f098e; all 8149
  passed, 182 more are ignored by design (run d0b452f9-320a-407d-90ef-1669b71070d9). One of them,
  `the_protocol_survives_a_login_zsh`, passes without checking anything where zsh is not installed, as here.
- After that run the landing's fixes changed two parts outside the app: the startup messages (tested above) and one line
  in how a host connects. The tests of connecting and setting up hosts,
  `cargo nextest run --locked -p farhelm-helm --lib` with a filter for them, ran with the fix; all 776 passed (run
  71e6f911-24ee-43c3-9d10-9ed3369b9168).
- The reference pictures of the app, with the fixes: `scripts/boat/boat-tests.ts goldens`; all 822 match, so none had to
  change (run 850750e1-cdf7-458c-b7f6-6e3f304ab558). The two later fixes change when a message shows, not how anything
  looks.

On the development machine, at 41cb5ec4, these passed: `python3 -B scripts/spec-for check` at each of the round's 24
commits, `cargo fmt --all --check`, `python3 -B scripts/check-gui-lints.py`, `python3 scripts/check-crate-layering.py`,
`python3 scripts/check-agents-md.py`, `python3 releasing/check-changelog.py format`,
`python3 -B scripts/todo-picker.py check`, and `python -B scripts/check-test-sleeps.py` with the isolated interpreter.
`python3 -B scripts/test-gui-agent.py` passed at 343f098e (98 tests of the tool with which agents drive the app, run
195eb194-9061-4f0f-8870-90b283d118aa). At 41cb5ec4 `python3 -B scripts/spec-for check` reports 0 errors and 384
warnings, and `dprint check` (Markdown formatting) passes on the changed files, except three that main already had
unformatted.

Earlier runs that failed, and why:

- The landing's new test for the Undo notice didn't compile at first (runs 85c791aa-fe43-410c-bba5-8bb15b49cdce and
  9625c3ef-de55-42d7-87d8-6386c9c531da, and a `cargo clippy` run on a cloud machine, which has no run id).
- Then it failed, because the name it used was too narrow to need scrolling (runs 21ab679f-04e9-4532-89ca-1227b3f5e4bd
  and c00c6584-a0a9-492b-8481-69ef646ebb6d). The landing corrected the test.

Reused: nothing from the reports. Their runs are from before the rebase.

Skipped:

- A Mac, a real agent and a real cloud sandbox. The tests use stand-ins.
- The project's own on-demand CI. Landing does not require it.
