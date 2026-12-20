# Drift tests for Antigravity (ACP)

## What this was about

A user can send a second prompt while Antigravity (ACP) is running a command. Farhelm intentionally shows the first turn
as finished when it forwards the second prompt. That display alone cannot prove Antigravity answered the first request.
Until now the regular tests used a stand-in, so a vendor change that queued the prompt or stranded the command after
cancellation could go unnoticed.

## Things you should know

Both new checks passed against the installed `agy` 1.6.1 on Linux. The startup check saw protocol version 1, a new
conversation with modes and configuration options, and a successful reply. Restart used `session/resume` and the agent
recalled a random label. This live run did not exercise the alternative `session/load` path.

In two fresh YOLO sessions, the first request stayed open with a command running for 15 seconds. After the second prompt
went out, Antigravity answered the first with `end_turn` and the same shell kept updating its heartbeat. In one session
the second turn reported a random code printed at release. In the other, Farhelm sent `session/cancel`, Antigravity
answered `cancelled` and the shell exited before Delete without a release or timeout.

The default run still checks terminal agents only. Selecting all categories now includes both checks and upgrades `agy`
once across both integrations. The ACP checks use the existing login and spend six prompts together. The wire observer
is test-only. No change to how Farhelm runs sessions.

## Open questions and possible follow-ups

No decision needed. The test observes when Farhelm hands the second request to the host and when it receives the first
reply. It cannot tell exactly when the vendor reads the prompt or whether the model is still generating. Future directly
integrated agents need a base case and, if they accept prompts mid-turn, a mid-turn case.

## PRs

- [#5780](https://github.com/scode/farhelm/pull/5780/changes) checks startup, a real turn and recall across Restart.
- [#5781](https://github.com/scode/farhelm/pull/5781/changes) checks command survival and cancellation across prompts.

## Checks run, reused and skipped

- `python3 -B scripts/run-harness-drift.py --no-upgrade --category acp_base --category acp_mid_turn_prompt` passed after
  tightening the hold, runs `ff0308a9-3573-4b82-a6af-53235ea9b254` and `0da539c1-d20e-420f-a60d-f6edeaa7a831`. Earlier
  base and combined passes preceded review fixes and were superseded. No vendor upgrade requested.
- Recorded nextest selection for the supervisor's direct agents, direct-agent e2e fixtures and non-ignored drift tests
  (`test(/^direct_agent[s]?::|^service::core::tests::direct_agents::|^real_agent_capture::drift::/)`) passed 493 tests,
  run `246dcab9-a647-4790-9c77-9dd6f587eb8d`. Reused from `1fd14de5` for this selection because the later Rust changes
  affect only the ignored live case and comments. The login-shell check skipped its zsh path because zsh was
  unavailable.
- `python3 -B scripts/test-run-harness-drift.py` passed 35 tests, run `911e695f-2e79-406a-8558-70bc155475a2`. Clippy
  with warnings denied for both affected packages, cargo fmt, the test-delay checker, agent instructions and spec checks
  passed. The latter two retain existing warnings.
- Repository-wide `dprint check` failed on existing Mac trial paragraphs in the two check inventories, the Mac trial
  guide and the triage archive. The new drift text is formatted. No broader battery or other vendor turns because these
  changes exercise only test tooling and the two ACP cases.

## Review gate

Opus 5.5 high reviewed each PR. The startup viewer now reconnects when history reload disconnects it, failure
diagnostics include protocol metadata, and the mid-turn case observes a sustained hold and rechecks the command before
cancelling. No in-app wording changed, so no wording review was needed. Both independent spec reviewers found the stack
clean at `78eb8205`.

### Landing

#### What else landed

This was the only plan in its round. Since the stack's base, main gained three code changes, landed in the three rounds
just before this one: the Muse model catalog update (#5776, plan `muse-model-catalog`), the placeholder token for Claude
Code API endpoints without a token (#5777, plan `claude-tokenless-endpoint`), and the Settings waiting-alert wording and
search (#5779, plan `notifications-waiting-copy`). The first two also edited the live agent (drift) tests and their
guide. The Muse change removed a Muse-only helper there that this plan never used. The Claude change edited the
credential delivery check, which uses the shared test setup this plan reorganized, in the same way it did before.
Running every category of the live agent tests still runs all the categories from main plus the two new ACP ones. The
guide reads consistently with both sides' edits. The Settings change reads which built-in agents can be detected
waiting, which this plan does not change. The landing monitor and an independent reviewer each compared this plan's
changes with those three and found no interaction. The rebase applied without conflicts, and the stack's diff after it
is the one the executor delivered, apart from surrounding context lines.

#### The landing's spec review

It ran, because main had gained three code changes since the stack's base. A fresh spec review of the rebased stack,
split in two by topic, which also checked what main gained, was clean. It confirmed that the two supervisor hooks the
tests use (the protocol observer and the query for which agents accept a prompt mid-turn) are compiled only into test
builds, so the app you install is unchanged, and that no rule changed. Its optional notes: the Antigravity spec could
name the live mid-turn test as one of the tests that check its rule that a running command carries over into the next
turn, and the ACP test setup names the `agy` program directly, which a second directly integrated agent would have to
generalize.

#### Fixes the landing made

None. Nothing in the executor's report became untrue.

#### Checks

Checks run now, on the stack rebased onto the latest main, which is the tree that landed:
`python3 -B scripts/spec-for check` (0 errors), `cargo fmt -- --check` for the supervisor and the farhelm crate,
`python3 releasing/check-changelog.py format`, `python3 -B scripts/todo-picker.py check`,
`python3 scripts/check-agents-md.py`, `python -B scripts/check-test-sleeps.py` (no unexplained delays),
`python3 -B scripts/test-run-harness-drift.py` (35 passed) and `git diff --check` on the stack's changes all passed.
`dprint check` on the changed Markdown passed for TODO.md and the live agent test guide. It failed on the two check
inventories, `.agents/validation.md` and `.agents/run-all-tests.md`, as the executor's report says: the unformatted
paragraphs are the same ones main already had before this plan, and the plan's own edits there are formatted. After the
merges, the landing confirmed that main matches the tested tree apart from the queue's own files.

These ran on an arm64 Linux test machine against the same tree. Both passed:

- `cargo clippy --all-targets -p farhelm-supervisor -p farhelm -- -D warnings`.
- The recorder run of
  `cargo nextest run -p farhelm-supervisor -p farhelm -E 'test(/^direct_agent[s]?::|^service::core::tests::direct_agents::|^real_agent_capture::drift::/)'`
  (run 8fac069f-b0ea-4895-a08d-fc62a234f34c, 493 passed), the executor's selection: the supervisor's direct-agent tests,
  the end-to-end tests with the stand-in ACP agent, and the live agent tests' offline checks. One test reported that it
  skipped its zsh login-shell path because that machine has no zsh, as in the executor's run.

Reused: the executor's live runs against the installed `agy` 1.6.1 (ff0308a9-3573-4b82-a6af-53235ea9b254 and
0da539c1-d20e-420f-a60d-f6edeaa7a831). The rebase changed nothing in the stack, and what main gained does not touch
direct agents or the ACP test cases, so they still apply. The landing spent no vendor turns.

Skipped: the rest of the end-to-end suite, the rest of the supervisor's tests, and GUI snapshot tests. The supervisor
changes are two test-only hooks: a protocol observer that stays off unless a test installs one, and a query only the new
tests call. Release builds leave both out. The rest is test tooling (the shared live-test setup and a test connection
helper, whose behavior for existing callers is unchanged) and its documentation, and clippy compiled every test target.
