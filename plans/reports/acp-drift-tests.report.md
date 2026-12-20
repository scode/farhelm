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
