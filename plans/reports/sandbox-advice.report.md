### What this was about

When an agent tried to use a sandbox or container template with `farhelm spawn`, Farhelm suggested starting a session
with `--host`. That advice could take the work outside the sandbox. You chose to keep the isolation the template
specified.

### Things you should know

Spawn still runs only on its own host. The refusal names the first template that tries to choose where to run. For the
retry it follows the last template that makes that choice, just as `farhelm agent create` does.

For a sandbox or container, the agent is told to check existing sessions first if an earlier attempt might have worked.
It can then use `farhelm agent create` with the same template flags in order, leaving out both `--host` and
`--idempotency-key`. Checking first matters because a new request without the key can repeat work. An ordinary host
still gets separate advice. The agent manual now says which templates spawn refuses.

### Open questions and possible follow-ups

None.

### PRs

- [#6922](https://github.com/scode/farhelm/pull/6922/changes) keeps the sandbox or container in the retry advice.

### Checks run, reused and skipped

Linux runs through `python3 scripts/record-test-run.py`, four slots, no retries or runtime skips

- `cargo nextest run --locked -p farhelm-helm --lib -E 'test(agent_launch::) | test(agent_requests::)'` passed 201 tests
  before review (`be9919ef-7fc2-4d47-9a88-8b3323ffdfce`) and again on the final tree
  (`c30a3379-44cd-4afc-acd4-4ee69ec3b31a`).
- `cargo nextest run --locked -p farhelm-helm -p farhelm --lib --bins --test agent_cli -E 'test(agent_launch::) | test(agent_requests::) | test(agent_instructions::) | test(instructions_print_every_verb)'`
  covered the manual on `e0f9b1e3` (`4ae2274f-6f48-4da9-ac02-2e94ab6a7e60`).

Source checks included `cargo fmt --all -- --check`, `git diff --check`, `dprint check` on the changed Markdown (only
the added entry for the archive), `python3 scripts/check-agents-md.py`, `python3 releasing/check-changelog.py format`,
`python -B scripts/check-test-sleeps.py` and `python3 -B scripts/spec-for check`.

All 216 selected Linux tests passed after the code review, including checks for both template orders, older sandbox
templates, container placement, confined agents and the local manual. After the wording review, all 201 selected helm
tests passed again. The manual tests from `e0f9b1e3` still apply because only the refusal, its test and the PR link
changed. Formatting, changelog, test delay and instruction checks passed. The spec checker reported 383 warnings and no
errors.

I skipped live launches, the full suite and CI because the change only affects advice and the tests check where the
suggested retry would run. No placement or permission checks changed.

### Review gate

Opus High flagged possible duplicate work on a retry, template order and the manual. I addressed all three. The
Antigravity wording review suggested clarifying how to repeat the template flags. I applied that change and verified it
locally. Spec review deferred to landing (#6855).
