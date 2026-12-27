### What this was about

When a container creation request went unanswered and Farhelm couldn't find the container, Delete said it had retained a
row. Users had no way to tell how long to wait. The request could still succeed after that first lookup.

### Things you should know

Delete and failed launch cleanup now explain why the entry stays in the list and when to try Delete container in Hosts.
The existing 15 minutes start when Farhelm asks to create the container. Preparation time does not count. Trying Delete
leaves the deadline alone. Farhelm can still recover a container it finds during the wait. If it finds none, it waits at
least that long before repeating creation or deleting the entry. Nothing retries automatically when the wait ends.

### Open questions and possible follow-ups

The feedback queue still covers interrupted image builds and pulls and the refusal to repeat creation. The plan limited
the wording fix to Delete. Release curation can decide whether to publish the draft changelog entry, as requested.

### PRs

- [#6984](https://github.com/scode/farhelm/pull/6984/changes) explains when to retry Delete container.

### Checks run, reused and skipped

- On Linux, the recorded `cargo nextest run --locked -p farhelm-helm --lib` selection covered the Podman build module's
  tests and the failed launch cleanup case. All 46 passed before and after the wording review
  (`e1c661f0-83f5-4496-85a2-da74e67b306e`, `8e53a8e2-ff55-480d-91ce-4700fdece8db`). The final run used the same tree as
  the PR. A first filter missed the nested module and ran no tests (`b8f9b649-ca91-4564-a1c3-52706c0ff134`).
- The new test checks the refusal, retained entry and original timestamp at 14 minutes and permission to remove the
  entry at 15 minutes. Formatting, diff, changelog, spec structure and test sleep checks passed. Reused the TODO check
  from `2c1e7eb4` and instruction check from `721d4b08` because their inputs stayed the same.
- Skipped live container and GUI suites because only the message changed at runtime. The tests exercise the real
  provider with simulated commands. No layout or engine operation changed.

### Review gate

Opus high review passed after corrections. Naming the button prevents duplicate retry advice after a failed launch. The
whole-plan spec review was clean at `2c1e7eb4`, then verified locally through `4ed573dd` after one Gemini 4 Neon high
wording fix and its matching test update. The message also fits users who never pressed Delete themselves.
