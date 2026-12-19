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
