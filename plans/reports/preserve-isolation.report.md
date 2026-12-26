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
