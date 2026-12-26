### What this was about

An agent following the retry instructions could add `--host` to a request for a sandbox or container. Farhelm could then
start the session directly on that host without saying the isolation was gone. You chose to refuse the request and
explain how to try again.

### Things you should know

The last template that sets a destination still decides. A later host template can replace a sandbox, even if the agent
supplies a different host. If the templates leave a sandbox or container, Farhelm refuses `--host` before approval or
launch. It tells the agent to check for an earlier session if the outcome is uncertain, then omit both `--host` and
`--idempotency-key` to create a new environment. This includes agents that learned the old instructions. An invalid
template stack still gets its own error first, since removing the flags wouldn't repair it.

### Open questions and possible follow-ups

The separate `sandbox-advice` plan owns the misleading advice from `farhelm spawn` and its original feedback report.
Following that advice with a recipe template now leads to a refusal. This plan covered only the create request.

### PRs

- [#6881](https://github.com/scode/farhelm/pull/6881/changes) Refuse a host that would bypass a template's isolation.

### Checks run, reused and skipped

All 211 launch, request and instruction tests passed, including both destination orders, a removed host, both kinds of
isolation and refusals with and without a key. They checked for dispatch, approval and environment creation. All ran
again on the final tree. No earlier test results were reused. Rust formatting, the test delay audit, changelog,
instruction and spec checks passed. The spec checker reported existing warnings. Markdown checks covered the changed
files and only the new section of the archive to leave unrelated formatting alone. Skipped the full suite and live
provisioning because the change decides placement before any provider runs.

The recorded Linux run used four slots with
`cargo nextest run --locked -p farhelm-helm -p farhelm --lib --bins -E 'test(/agent_requests::|agent_launch::|agent_instructions::/)'`.
Final run `6366bc7b-88d6-4825-8958-4f5ea150dff7`. Earlier runs before the test and wording refinements were
`710396a4-7ffb-493f-bc56-8dec6ca37f3f` and `439b8732-36f7-42b7-82ae-db5f5e4204f1`. Static checks used
`cargo fmt --all -- --check`, `dprint check`, `dprint fmt --stdin md`, `git diff --check`,
`python -B scripts/check-test-sleeps.py`, `python3 scripts/check-agents-md.py`, `python3 -B scripts/spec-for check` and
`python3 releasing/check-changelog.py format`.

### Review gate

Spec review deferred to landing (#6855). Opus High found no blocking issue. Its review led to the test pairing a removed
host with an earlier recipe. Gemini 4 Neon High caught two uses of jargon and a plural that didn't fit a single
template. The revised instructions name local and remote hosts and the refusal works for any template count.

### Landing

#### What else landed

Fourteen plans landed together in this round, this one fourth. The others are `session-activity-and-status-follow-ups`,
`close-and-delete-frozen-shell-tabs`, `guarded-advice`, `edit-hidden-command`, `mac-uninstall-list`,
`fresh-template-base`, `grant-reach`, `settings-consent`, `interrupt-jobs`, `suspend-limits`, `restart-jobs`,
`tab-job-lifetime` and `replace-history`.

Since this plan was started, main had also gained these, besides the bookkeeping of the plans:

- `chat-restart-and-helper-cleanup` (its last three PRs: #6836, #6838 and #6849).
- `active-downloads-list` (#6842, #6853 and #6864), `background-file-uploads` (#6875),
  `menu-escape-focus-and-waiting-forms` (#6847, #6856, #6861 and #6868), `chat-malformed-requests-and-transcript`
  (#6845, #6848, #6850 and #6857), `chat-shortened-file-edits` (#6844, #6846 and #6852) and `recipe-reconnect` (#6872).
- Three small plans that only record that you closed a finding: `close-chat-speech` (#6869), `close-dialog-scroll`
  (#6870) and `close-request-length` (#6873).
- A tool that counts what reviews cost (#6876).

None of them changes where an agent's launch ends up. `guarded-advice`, just before this plan, and
`edit-hidden-command`, just after it, change other parts of the same instructions for agents. The three fit together.

#### The landing's review

This plan had left its check against the written rules to the landing, as you allowed (#6855). Two reviewers shared the
written rules between them, checked this plan against them, and read its code and tests for bugs. One more read all
fourteen plans of the round against each other and against what main gained. They found two things to fix and nothing
that needs a decision from you. Neither changes what Farhelm does.

The short form of a written rule left out that the agent should first look for a session from an earlier attempt. It
says so now. A list that decides which rules a reviewer gets to read was missing the ones on sandboxes and containers.
The landing also corrected a comment that this plan had made untrue (#6881). Four more reviewers, who hadn't seen the
first review, read the first two and found nothing wrong with them. The comment came later. Three further reviewers read
it and had no objection.

#### What changed in the report

- The commits and test results in the report are from before the landing's rebase. The results below are from after it.
- The PR is no longer a draft.
- The rest still holds.

#### Leftovers

From the report, left by the executor:

- `farhelm spawn` still advises to name a host when a template puts the session in a sandbox or container. Following
  that advice now leads to this refusal. The queued plan `sandbox-advice` covers it.

From the landing's review:

- The list of templates that an agent can ask for leaves out those that start a sandbox or container. An agent can't see
  there which template causes this refusal. It was so before this plan and outside it, so the landing left it. The open
  report `agent-template-list-hides-recipe-templates` tracks it.

The landing leaves nothing else.

#### Checks

Checks run now, on the fourteen plans of this round together, at commit 5c93be42 unless another is named. The first
reviewers read commit f0865db5, the second group 4705a888 and the third e2c74820. After e2c74820 the landing changed
only one check in one test. While the round was landing, main gained records of the product council's opinions (#6912),
corrections to the written rules (#6914), and TODO entries and wishes from plans you had reviewed (#6915). None of these
changes code. The landing rebased the round onto them as commit f0ea8b72 and kept both sides in two places: a list of
rules that a reviewer gets to read, and two counts in the index of the user experience effort. The code is the same as
in 5c93be42, so the runs there still count. Two more reviewers read the rebased round and found nothing wrong. After
that, main gained two changes to the instructions and tools for reviewing plans (#6917 and #6918), which touch nothing
here. Merging gives the commits new ids.

On the test worker (Linux on arm64):

- The tests of failed starts and failed Restarts that the last change concerns,
  `cargo nextest run --locked -p farhelm-supervisor --lib` with a filter for them; all 29 passed (run
  a296ed23-28ee-44aa-9434-60e9a898edc8). `cargo clippy --locked --workspace --all-targets --keep-going -- -D warnings`
  passed.
- The two suites that drive the real app, `scripts/test-worker/test-worker.sh gui smoke lifecycle`, at e2c74820. Of 49
  tests in the first, 48 passed, and the one that pastes is always skipped on Linux (run
  1151ea4d-a9fc-4d5a-be75-0755a5a94116). Every step of the second passed (run ed0f5f2d-3c72-4c72-8010-9c7e609753ba).

On two rented cloud machines (Linux on x86_64):

- All unit tests of the desktop app, `cargo nextest run --locked -p farhelm-gui --lib`, at e2c74820; 6763 passed, 19 are
  ignored by design (run fda16280-80da-4889-94fa-70e09555f28d).
- All supervisor tests on failed creations and on Antigravity (Farhelm) sessions, at e2c74820; all 165 passed (run
  7e735e75-be41-4e01-bda4-0d1c077d8e6c).
- All tests except the app's, `cargo nextest run --locked --workspace --exclude farhelm-gui`, at 7b854d80; 8057 of 8059
  passed, and the other two still expected old error messages (see below) (run 903fd03b-fdcd-47b1-947f-82b2b3816078).
  180 are ignored by design. One of the tests that passed, `the_protocol_survives_a_login_zsh`, passes without checking
  anything where zsh is not installed, as here. After 7b854d80 the landing changed only those tests, one more test and a
  list that decides which rules a reviewer gets to read.
- The app's reference pictures, `python3 scripts/check-gui-goldens.py --update`, at 4705a888 with two changed comments
  (run 76f25054-b862-490b-8ad7-2423dfd3d176). Four pictures changed on purpose (#6884). The landing looked at them and
  published them. After that nothing changed in what the app draws.

On the development machine, at f0ea8b72, these passed: `python3 -B scripts/spec-for check` (0 errors) at each of the
round's 18 commits, `python3 -B scripts/test-gui-agent.py` (98 tests of the tool with which agents drive the app, run
f0aeb01e-e26f-447e-ba8f-a800f4fce9d8), `cargo fmt --all --check`, `python3 -B scripts/check-gui-lints.py`,
`python3 scripts/check-crate-layering.py`, `python3 scripts/check-agents-md.py`,
`python3 releasing/check-changelog.py format`, `python3 -B scripts/todo-picker.py check`, `dprint check` (Markdown
formatting) on the changed files, and `python -B scripts/check-test-sleeps.py` with the isolated interpreter.

Earlier runs that failed, and why:

- The first build, at 21255c25, didn't compile, because plans of this round meet in the same code (run
  12dfd5e4-afe5-471a-89c3-4e61b150ef23). The landing fixed it.
- At 8233e2a9, one app test failed, because it covered a case that a plan of this round makes impossible (run
  42fe589e-3043-4c5c-b440-9cd0a2d94cd9). The landing took the case out (#6884). Clippy refused two lines there, which
  the landing also fixed. The reference pictures differed only in the four named above.
- Five supervisor tests that main gained while the plans were being built expected error messages that this round
  rewords on purpose. They failed at 8233e2a9 (run f273df35-41b1-4c3c-8569-a53819e1aa1f), three of them again at
  4705a888 (run 2c5577e1-4e20-4369-b9fa-a5cfea4748c4), and the other two at 7b854d80, where the other 2697 supervisor
  unit tests passed (run e359bab9-6d73-417c-a54d-f21f3ba6ac5a). The landing updated them (#6890), and they pass in the
  runs above.

Reused: nothing from the reports. Their runs are from before the rebase.

Skipped:

- A Mac, a real agent, a real screen reader and a real cloud sandbox. The tests use stand-ins.
- The project's own on-demand CI. Landing does not require it.
