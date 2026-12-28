# Explain what holds up Delete

## What this was about

When Close hid a terminal tab after its shell exited but cleanup failed, Delete could still say the shell might be
running. Farhelm now says the shell exited and it couldn't confirm cleanup finished, when it still has evidence for that
tab. A live shell still takes priority.

## Things you should know

Following the
[council’s confident recommendation](../../product-council/decisions/2026-12-27-frozen-tab-refusals-review.md), Farhelm
distinguishes a helper process that appeared to be running but wouldn't accept connections from the agent or shell it
runs. Naming the helper explains why Farhelm refuses to assume the agent or shell is gone.

Delete still refuses in the same cases and gives the same recovery advice. Close, retries and confirmation requirements
haven't changed. Farhelm keeps no new history. If it loses the exit information, for example after a supervisor restart,
it still says it can't tell whether the shell is running.

## Open questions and possible follow-ups

None.

## PRs

- [#7129](https://github.com/scode/farhelm/pull/7129/changes) Explain why Delete can still fail after a shell exits.

## Checks run, reused and skipped

- The recorder ran
  `cargo nextest run --locked -p farhelm-supervisor --lib -E 'test(session_hosts) | test(host_terminals) | test(a_stopped_earlier_agent_host) | test(hosts::client) | test(a_gone_tab_and_a_frozen_tab)'`
  on x86_64 Linux with four slots and no retries. The tests cover a failed cleanup followed by lost contact with a real
  helper, a competing live tab, lost exit evidence, a different tab answering and the agent and terminal refusal
  messages. All 170 passed initially (`209eeebc-fee9-48ce-8e4f-118cc7df631c`), then all 171 after code review
  (`e053d9eb-1fe7-4d27-a573-61611bcb2e03`) and again after wording review at `9e0b9aacd62d`
  (`b7f7b763-3950-40db-8dd4-77a258d8eaa7`). No runtime skips.
- `rustfmt --check` and `git diff --check` passed. `python3 -B scripts/spec-for check` found no errors. None of its 370
  warnings named the files in the final wording edit.
- I reused passing `dprint check`, `python3 scripts/check-agents-md.py`, `python3 releasing/check-changelog.py format`
  and `python -B scripts/check-test-sleeps.py` from `7c9b5c3c1cc2`. Only a message and its matching test strings changed
  after that. I skipped the full workspace suite because the change affects supervisor messages and leaves the process
  checks and deletion behavior intact.

## Review outcome

Opus caught a missing connection detail for a tab whose shell had exited. I kept it unless a fresh answer superseded it
and separated the wording test from the consent test. Both spec reviewers found the whole stack clean at `7c9b5c3c1cc2`.
The wording reviewer suggested “helper process” to clarify “helper”. I made that correction and verified it locally at
`9e0b9aacd62d`. No rule coverage changed.
