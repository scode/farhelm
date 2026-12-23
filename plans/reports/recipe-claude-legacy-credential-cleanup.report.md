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

### Landing

#### What else landed

This plan was one of five that landed together, in this order: Escape after switching back to an agent session
(`parked-direct-agent-escape-disarm`, #5992), Delete of a session whose terminal hangs
(`readoption-placeholder-adopted-process`, #5983), recipe work during a configuration import
(`config-import-recipe-build-generation`, #5987), old credentials on recipe hosts
(`recipe-claude-legacy-credential-cleanup`, #5986), and questions and switches that wait until they are on screen
(`act-on-shown-frame`, #5988, #5991 and #5994).

The plan about configuration imports (#5987) landed just before this one and also changes how Farhelm works with recipe
hosts. The two don't affect each other. The rebase had conflicts only in the triage records.

#### The landing's review

One reviewer checked the rebased change against the specs and for bugs. Another reviewer checked how the five plans and
the recent changes on main work together. They found nothing to fix here.

The executor's report still stands, except that its test runs were made before the rebase. The runs under Checks replace
them.

#### Leftover

**If writing Farhelm's own credentials file fails too, the old credentials stay in use until a later write succeeds.**
This is the first open point in the executor's report. I left it for the executor's reason: Farhelm can't replace a file
it can't write, and it tries again on the next connection.

**In that same case, the host's warning no longer names the agent whose settings need repair.** This is the executor's
second open point. The executor left it because the queued plan `clear-withheld-credentials` covers it, and I left it
for the same reason. That plan hasn't started yet.

#### Checks

Checks run now, on Linux, on the round's five plans together. The code that landed is the same as in commit 908f5e10.
The commits on main have other IDs. The builds and tests ran just before the landing's fixes, on commit c1be2194, whose
code is identical: the fixes changed only one rule's short form, one TODO entry and a line break in the triage archive.

- The whole desktop app library suite, `cargo nextest run --locked -p farhelm-gui --lib`, in two halves on two boat
  sandboxes: 4991 passed in all (runs e049850c-5628-4d93-8f7d-091821c12159 and 9e17bf44-257b-4904-a167-011401d67964).
  The 4 other tests in the suite are ignored by design.
- The supervisor and protocol library suites, `cargo nextest run --locked -p farhelm-supervisor -p farhelm-proto --lib`,
  on a boat sandbox: 2567 passed (run b14a1732-2372-45c7-bf3d-48b36a943136). The 13 others are ignored by design.
- The helm library suite, `cargo nextest run --locked -p farhelm-helm --lib`, on a boat sandbox: 2345 passed (run
  4099e507-ce37-44cc-9ae5-ad0607f2be39). The 2 others are ignored by design.
- The end-to-end tests of terminals and of a session's life,
  `cargo nextest run --locked -p farhelm --test e2e -E 'test(/^(host_terminals|session_lifecycle)::/)'`, on a boat
  sandbox: 96 passed (run 329ed5be-02d5-46e3-a600-ecdda472fb9c).
- `cargo clippy --locked --workspace --all-targets -- -D warnings` and
  `cargo clippy --locked -p farhelm --bins -- -D warnings` passed, on a boat sandbox.
- `python3 scripts/check-gui-goldens.py` for every scene of hosts, questions, confirmations, settings and direct
  sessions, which compares each with its reference picture: all match (run e3c9c34f-6c71-4b4a-8dd2-50fef361c2e6).
- `cargo fmt --all --check`, `python -B scripts/check-test-sleeps.py` with the isolated interpreter,
  `python3 releasing/check-changelog.py format`, `python3 scripts/check-agents-md.py` and
  `python3 -B scripts/test-gui-agent.py` passed.

On the landed version: `python3 -B scripts/todo-picker.py check` and `python3 -B scripts/spec-for check` passed.

Not a clean pass: `dprint check` on the changed Markdown files reports only older entries in the archive of triage
decisions. That file's older records are not edited, so they were left alone. This round's entries are clean.

Skipped:

- The reference pictures of other parts of the app, because nothing there is drawn differently.
- The smoke test that drives the real app. The executor ran it for the questions and switches, and nothing that reached
  main since then changes how a question is answered.
- The rest of the end-to-end tests, and the installer and provisioning tests, because nothing they cover changed.
- Real recipe hosts, the Tensorlake service and a Mac. The landing has none of them.
- On-demand CI. Landing does not require it.
