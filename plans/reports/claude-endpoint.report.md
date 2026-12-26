### What this was about

A login script that set only Claude Code's API address could leave the token you selected in Farhelm pointed at a
different server. No request to that server was observed. You chose to set both values together after login shell
startup, warn about other settings and allow launch.

### Things you should know

On updated hosts, Farhelm now restores both values just before it runs the configured Claude Code command. A change
delivered during startup takes effect on the next start or Restart. Host settings and the recipe editor warn that Claude
Code's own settings can still interfere. Delivery doesn't verify which server the agent uses.

Farhelm trusts your shell setup. If it clears the private variables Farhelm needs to restore the pair, Farhelm warns in
the terminal and starts the command without `ANTHROPIC_AUTH_TOKEN`. I chose to drop that variable for this launch
because the remaining token could otherwise go to the wrong server. That can also drop a token the shell supplied. A
wrapper or a command's own Bash startup can still change either value afterwards. Commands typed in terminal tabs keep
their ordinary shell behavior.

### Open questions and possible follow-ups

The Tensorlake docs still describe mixed credentials as entirely unresolved. The next docs refresh can distinguish login
shell overrides from other conflicts. Code plans leave those pages to that flow. Checking Claude Code's own settings or
actual traffic was outside this decision.

### PRs

- [#6907](https://github.com/scode/farhelm/pull/6907/changes) keeps the selected Claude Code address and token together
  through login shell startup.

### Checks run, reused and skipped

All runtime commands ran under `python3 scripts/record-test-run.py`. Redacted selections follow.

- `cargo nextest run --locked -p farhelm-common -p farhelm-supervisor -p farhelm --lib --test e2e -E 'test(/^host_creates::/) | test(/^host_relaunches::/) | test(/core::host_launch::/) | test(/^launch::/) | test(recipe_credentials::) | test(credential_files::) | test(agent_kind::claude)'`
- `cargo nextest run --locked -p farhelm-common -p farhelm-supervisor -p farhelm --lib --test e2e -E 'test(/^command_shell::/) | test(/^host_creates::/) | test(/^host_relaunches::/) | test(/core::host_launch::/) | test(/^launch::/) | test(recipe_credentials::) | test(credential_files::) | test(agent_kind::claude)'`
- `cargo nextest run --locked -p farhelm-gui --lib -E 'test(credential) | test(endpoint) | test(recipe) | test(hosts::settings::) | test(settings::search::)'`
- `cargo nextest run --locked -p farhelm-gui -p farhelm --lib --test e2e -E 'test(claude_endpoint_survives_shell_startup) | test(credential) | test(endpoint) | test(recipe) | test(hosts::settings::) | test(settings::search::)'`
- `python3 scripts/check-gui-goldens.py --jobs 16 --update`

Results and coverage

- Linux, recorded nextest with four slots and no retries. The launch, credential and Restart selection passed 207 tests
  before review (`e939f410-c02c-4d09-b8e6-2c965595692d`). With command shell coverage after corrections, 211 passed on
  `410ef08c` (`baa648de-ffd7-4f1f-bc96-932402443661`). The test used a stand-in agent and synthetic credentials. It
  checked rotation during startup, tokenless and legacy selections, a cleared handoff, removal and absence of the token
  from arguments and the launch description.
- The GUI credential, recipe, host settings and search selection passed 337 tests on both `1c13c732`
  (`9af2ee0d-c5a6-4c93-914a-401659798fc2`) and `6d915e11` (`50bae93f-9ed8-4d6a-9bf1-5efabce410cd`). After the wording
  review, 345 selected GUI and end-to-end tests passed on `e60dc382`, the same tree as the final draft
  (`ff7f5b94-d516-4883-afed-a574c0b8c81e`). No runtime skips. All 822 rendered scenes matched on `300f0d17`
  (`24f77303-1c42-4bbc-8324-f4ecbada0f5d`). None showed the new warning.
- Reused the launch tests and all-target Clippy on the three affected packages at `410ef08c` because later edits changed
  only wording, comments, specs and the archive link. Formatting, diff, instruction, changelog and test-delay checks
  passed. The spec checker reported no errors and 386 warnings, including existing version references for Codex.
- Skipped the full workspace, macOS and CI. The affected paths ran on Linux and no platform-specific code changed. No
  live agent or provider traffic.

### Review gate

Opus High found the legacy empty token case and a launch refusal. Both were corrected and retested. The full spec review
called for clearer rules and comments, including the terminal warning exception. All three follow-up reviews passed. I
applied both wording findings from Gemini 4 Neon High through Antigravity and verified those changes locally.

### Landing

#### What else landed

Nineteen plans landed together in this round, this one thirteenth. The others are `late-action-bell-notifications`,
`ready-checkout-and-cache-follow-ups`, `delete-jobs`, `confirm-trash-row`, `confirm-old-template`,
`confirm-tensorlake-key`, `import-losses`, `confirm-adopt`, `confirm-takeover`, `forget-host`, `uninstall-local-loss`,
`voice-send`, `expired-signin`, `new-tab-focus`, `sandbox-origin`, `linux-survivors`, `checkout-lifetime` and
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

`recipe-reconnect` (#6872) had landed before this plan was started. `linux-survivors`, later in this round, adds a
setting to the same command that starts an agent on Linux. It doesn't touch the values that this plan restores.

#### The landing's review

The executor had already checked this plan against the written rules, because it went a little beyond its text: it drops
the token when the shell's startup files clear Farhelm's values. The landing checked it again after the rebase. Three
reviewers shared the written rules between them, checked this plan against them, and read its code and tests for bugs.
One more read all nineteen plans of the round against each other and against what main gained. They found nothing to fix
and nothing that needs a decision from you. The landing changed nothing after the review.

#### What changed in the report

- The commits and test results in the report are from before the landing's rebase. The results below are from after it.
- The PR is no longer a draft.
- The rest still holds.

#### Leftovers

From the report, left by the executor:

- The website's page on Tensorlake still says that mixed credentials are entirely unresolved. Only a docs refresh may
  edit it, so the plan and the landing left it. No note tracks it.
- Farhelm doesn't check Claude Code's own settings or which server it really uses. That was outside your decision.

From the landing's review:

- If you start `claude` from a command launch without choosing Claude Code as the agent, your shell's values still win.
  The same goes for commands that run after a clone. Your decision was about Claude Code sessions, so the landing left
  it. The warning in the app mentions only terminal tabs. Nothing tracks it.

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
