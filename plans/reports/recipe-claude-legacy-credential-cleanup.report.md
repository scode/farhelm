### What this was about

Farhelm keeps the credentials it gives to agents on a recipe host (a sandbox or container host set up from a recipe) in
a small private file on that host. Every new session, tab and restart there reads it. Older Farhelm versions also wrote
credentials into the agents' own settings files, and newer versions clean those up on the next connection.

When that cleanup failed, for example because the settings file was malformed, Farhelm could also skip rewriting its own
file. That left old credentials in use in two cases:

- after an update, a retired Claude subscription login kept reaching every new session on the host, although the update
  is meant to remove it;
- after taking a host over from another Farhelm, that Farhelm's agent credentials stayed in use if the cleanup failed
  for both Claude and Codex.

The host showed a cleanup warning in both cases, but nothing said that the old credentials were still being handed out.
At triage this was recorded as a code fix, because the documented behavior already said the old credentials must go.

With this plan, whenever Farhelm does not know what its credentials file holds for an agent, it now rewrites or removes
the file, even if the cleanup of that agent's own settings fails. The agent whose cleanup failed gets no credentials
from Farhelm until the cleanup succeeds, the other agent keeps its own, and the host keeps its warning.

### Things you should know

- While a cleanup keeps failing, Farhelm writes the file again on every connection to that host and every time a
  credential it uses is replaced. Once the cleanup succeeds, an unchanged reconnect does no file work, as before.
- Sessions that were already running keep the credentials they started with.
- An old login inside the agent's own settings file still stays there while the cleanup of that file fails. That is the
  documented behavior and did not change.
- No documented rule changed. The new tests are listed as evidence under two existing credential rules.

### Open questions and possible follow-ups

- If writing Farhelm's own file fails as well, the old credentials stay in use until a later connection or credential
  replacement writes the file successfully. I left this because Farhelm cannot replace the file while writes to it fail.
  It retries on those occasions, and no queued plan changes that.
- In that same case the host's warning shows only the failed write and no longer names the agent whose settings need
  repair. I left this out because the queued plan `clear-withheld-credentials` covers it.

### PRs

- [#5986](https://github.com/scode/farhelm/pull/5986/changes): always rewrite the host's agent credentials file when its
  contents are unknown.

### Checks

- Run: `cargo nextest run --locked -p farhelm-helm --lib -E 'test(credential_delivery)'`, 71 tests, all passing
  (recorder run `c58b571f-ac6e-41e0-ae59-edac618efa88`).
- Run with parts of the fix disabled, to show that the tests catch it: without the whole fix all three tests that cover
  it fail (`c1a089e2-aa8e-42c9-a456-1f76f01bd955`), and without either smaller part one of them fails
  (`f889c3cb-41bf-49c2-9188-40cc27062c74`, `4f224731-bcf8-4157-a713-a5e42af14580`).
- Run, all passing: `cargo clippy --locked -p farhelm-helm --all-targets -- -D warnings`, `cargo fmt --check`,
  `python -B scripts/check-test-sleeps.py`, `python3 releasing/check-changelog.py format`,
  `python3 -B scripts/spec-for check`.
- Reused: none.
- Skipped: the wider test suites, because the change is one condition in credential delivery, and a run against a real
  remote host, because the tests exercise the same delivery code with real files.

### Review gate

- Code review (opus, high effort): no serious findings. Two of its small points, test preconditions and one comment,
  were fixed. A third asked for one more test reference in a product document that is already at its size limit. It was
  not added, because the test is already listed under the more detailed credential rule.
- Spec-compliance review of the whole change: reviewed clean, with no problems to fix. Only the pull request number and
  change id in the triage record were filled in afterwards.
- Size limit: triage set about 100 changed lines. The change has 105, which I judged to be within it.
- User-facing text review: skipped, because no text in the app changed.
