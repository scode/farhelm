## What this was about

If you switched models in an Antigravity (ACP) session and restarted it, you got the model you launched with. That was
the original decision for slash commands. You revisited it and chose to keep both the model and effort for that session.
Plain Restart now does that from the UI, in bulk and from `farhelm agent restart`, even after a host reboot.

## Things you should know

- An accepted `/model` or `/effort` command saves both settings. If the new model offers no effort setting, Restart
  leaves effort alone. If the agent acknowledges a switch without reporting its options, Farhelm assumes the other
  setting stayed as last reported.
- Restart with opens on the original launch settings. Submitting it clears both saved choices even if the launch
  settings are identical. A definite launch failure restores the pair. If Farhelm can't tell whether the new agent
  started, the choices stay cleared.
- Replace, Replace with, Clone, `--inherit-agent` and launcher defaults don't pick up mid-session changes. The row and
  details bar still show what you requested at launch. Look under the prompt editor for the live settings.
- `/clear` carries the live settings, using saved choices for any missing controls. If Restart or `/clear` can't apply a
  choice, the transcript warns you. Once setup finishes normally, Farhelm remembers what the agent kept so the same
  unavailable choice doesn't trigger another warning.
- Repeat any switch made before upgrading an already running session. Older checkpoints don't distinguish a switch from
  a launch default. A sudden power loss can also lose a choice before the supervisor saves it. Restart tries to save the
  latest choice before stopping the agent and refuses if that write fails. Recovering from an older checkpoint after
  losing part of the agent's output can't overwrite a newer saved choice.

## Open questions and possible follow-ups

The Antigravity, working in a session and restart docs still describe the old behavior. I left a note for the next docs
refresh. The landing review should check the concurrent test of a late reply during a clear retry
([#5750](https://github.com/scode/farhelm/pull/5750/changes)) against the saved settings after a clear.

## PRs

- [#5752](https://github.com/scode/farhelm/pull/5752/changes) tracks accepted choices and keeps older running sessions
  readable.
- [#5754](https://github.com/scode/farhelm/pull/5754/changes) saves and restores choices for Restart.

## Checks run, reused and skipped

At `0b1ba9a1`, the recorder reported 588 passes for
`cargo nextest run -p farhelm-supervisor --lib -p farhelm --test e2e` filtered to direct agents, the ticker and store
tests (four slots, no retries, run `8e5e1539-5f34-403a-a756-9a9ed73643c6`). One passed test skipped its login-shell
check because zsh was unavailable. The rest covered migration, checkpoint adoption, missing replies, Restart and
rollback, including the CLI and simulated reboot. The fake agent exercised option withdrawal.

Two failures during development prompted test changes. The simulated reboot tried Restart before the host was known to
be gone (`1ed7a84c-af86-4e30-a179-7990cc2bc062`, reproduced in `2cc76d85-6187-44ea-ac07-ba5208b2a6a0`). Waiting for that
condition passed in `5831c191-a417-46d4-bb4d-f07a9a48e496`. The checkpoint comparison caught the new reply position
(`0a8d5bbb-f84d-49df-91b9-94723923d479`, reproduced in `4a763c6c-0830-4644-aa2c-6ae4a9ba73f1`). It now checks the
position explicitly and keeps the original fixture for adoption.

After the wording edits, the same recorded command filtered to supervisor direct agents, direct session service and
store tests passed all 499 selected tests at `228532f4` (run `1472b8c4-a2b7-4008-862d-5b259f00b98a`).

The 499 tests included the updated error assertion. Reused the broader run and `cargo clippy` from `0b1ba9a1` on all
targets of the supervisor, CLI and fixtures since subsequent changes only affect comments, specs, error wording and a
matching test assertion. Rust formatting, `dprint check`, `git diff --check`, `check-test-sleeps.py`,
`check-agents-md.py`, `check-changelog.py format` and `spec-for check --warnings` passed with existing instruction and
spec warnings. Skipped full CI, GUI and installer tests because this changes supervisor behavior with no corresponding
UI or install changes. Live agent tests require a separate opt-in.

## Review gate

Opus 5.5 at high effort reviewed both PRs and their corrections. Independent spec reviews covered both PRs and the whole
stack. The stack review found that a missing reply could let an older checkpoint overwrite a saved choice. The fix
orders choices by the reply that established them. A fresh two-part review verified the change. I then corrected and
verified the descriptions of the host's combined output and how repeated reports are skipped.

Gemini 4 Neon reviewed the in-app text at high effort. I applied 13 wording changes to Restart and recovery errors and
retained two messages that identify exactly which field in a damaged checkpoint caused the failure.

### Landing

#### What else landed

This was the only plan in its round. Since the plan's base, main gained host-connection-diagnostics (#5734, #5735),
which changes how the helm and Hosts report a failed host connection; closed-editor-notice (#5751), which retires the
desktop's returned-prompt note when a direct agent's editor closes; clear-retry-late-reply (#5750), a supervisor test
for a late reply during a `/clear` retry; and documentation, queue and TODO bookkeeping. The rebase applied without
conflicts and left the plan's changes exactly as the executor delivered them.

The landing's cross-plan review found no interaction. As the report asked, it checked the late-reply test against this
plan: the test's session has no saved model or effort, so it still checks what it was written to check (a late reply
releases no prompt held for the retry), now through the new checkpoint format. It doesn't exercise a saved pair across a
clear; this plan's own tests do. The closed-editor change doesn't interact with Restart's new refusal (Restart now
refuses when it can't save the latest choice first), because that refusal happens before anything stops, so the editor
stays open. Neither side bumped the wire protocol.

#### The landing's spec review

The spec review ran because main had gained code since the plan's base. Three reviewers each took part of the rules this
change touches. The rule changes you approved on 2026-12-19 use the approved wording exactly: Restart keeps the
session's model and effort choices, and "Restart with…" opens on the launch settings and clears the saved choices
(R-QHC43, R-RXD4A). The executor's other rule edits follow from those decisions. Nothing main gained changes a rule this
plan relies on.

The review found two short rule summaries the plan rewrote that, read alone, allowed something their own details forbid;
the landing fixed both (next section). The reviewers also noted optional items; none of them blocks the landing:

- The docs pages for Antigravity, working in a session, and stop, restart and resume still say Restart goes back to the
  launch's model and effort. The plan's note for the next docs refresh already names all three.
- The plan's release-note question said no release note was needed, but the changelog entry the plan added describes the
  new Restart behavior for users. Repository rules ask for one on a feature change, so the entry is right; the release
  curation decides its wording.
- Two narrow limits that other rules already state aren't repeated in the main rule for these choices: a switch made
  before an already running session was upgraded isn't remembered, and a sudden power loss can lose a choice made just
  before it. The report covers both.
- The rule for `farhelm agent restart` says it runs only the session's stored launch. Read with the related rules, saved
  choices still apply, but its wording could say so directly.

#### Fixes the landing made

- The summary of the rule on how saved choices apply at Restart (R-A6JEC) said Restart uses the exact saved model and
  effort IDs. It did not say that the saved pair replaces both launch settings, so a setting the pair leaves unset is
  left to the agent instead of reverting to the launch's choice. The summary now says so, as its detail already did.
- The summary of the rule on when the supervisor records reported conversations and choices (R-K32D7) had dropped two
  limits its detail keeps: nothing is recorded from a session the supervisor is still restoring, and each reported
  conversation is tried only once, with retries only after a failed save. Both are back in the summary.

Neither fix changes behavior or code. The landing didn't send them back for another review: each follows from detail the
reviewers had already checked, the spec check still reports no errors and no new warnings, and neither touches a rule
the reviewers hadn't already covered.

Nothing in the executor's report became untrue.

#### Checks

Checks run now, on the plan's stack rebased onto the latest main with the landing's fixes (`57c794ca`), which is the
tree that landed: `python3 -B scripts/spec-for check` (0 errors),
`cargo fmt -p farhelm-supervisor -p farhelm-proto -p farhelm-fixtures -p farhelm -- --check`, `dprint check` on the
changed Markdown, `python3 releasing/check-changelog.py format`, `python3 -B scripts/todo-picker.py check`,
`python3 scripts/check-agents-md.py`, `python -B scripts/check-test-sleeps.py` (no unexplained delays) and
`git diff --check` on the stack's changes. All passed. After the merge, the landing confirmed that main matches the
tested tree apart from the queue's own files.

These ran on an arm64 Linux test machine against the rebased stack at `f0df5b6d`, before the landing's fixes. Those
fixes changed only spec text, so the runs cover the code that landed. All passed:

- `cargo clippy --all-targets -- -D warnings`.
- The recorder run of `cargo nextest run -p farhelm-supervisor --lib` (run 3e0b86d9-3485-4fe3-baac-047b91a15603, 2116
  passed). Twelve tests skipped because they are off by default: fixture writers, child-process helpers and
  measurements.
- The recorder run of the end-to-end direct agent and agent listing tests,
  `cargo nextest run -p farhelm --test e2e -E 'test(/^direct_agents::/) | test(/^agent_listing_real_stack::/)'` (run
  c914b8b1-4c33-4f65-ac03-35bcb2741e34, 40 passed). One passed test reported that it skipped its login-shell check
  because that machine has no zsh, as in the executor's run.

Reused: nothing from the executor's test runs. Main had gained a supervisor test in the code this plan changes since
they ran, so the landing ran the affected suites again.

Skipped: the full workspace suite, the GUI, installer and desktop suites, and live agent tests. The plan changes the
supervisor, its tests and test fixtures, and the supervisor's database version number, none of it GUI, installer or
desktop code; nothing main gained touches the GUI's handling of these choices, and live agent tests need a separate
opt-in.
