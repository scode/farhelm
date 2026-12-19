## What this was about

When a recipe points Claude Code or Codex at a custom API server, the server needs to receive the right credentials on
the actual model request. The new opt-in Linux check starts each installed CLI with an empty home and a local HTTP
server. It checks the first model request with a synthetic token and again without one, reusing the private home to
catch any leftover token. The server deliberately rejects the request. No model answer or vendor login is needed.

## Things you should know

**Claude Code 2.1.353 cannot start a turn on a clean host with a tokenless endpoint.** With a token it sent the expected
bearer header. With an empty token it asked for login before sending a Messages request, leaving no headers to check
(run `3d31342f-1b8d-411b-bf6c-ab80da751ed0`). Earlier runs reproduced this after a tokenized launch
(`41b9a200-8502-4c73-901a-61b3af757963`) and on a fresh first launch (`1a070fec-42eb-4a97-bc7a-b00a8a17052e`).

The landing monitor decided to deliver the tests with this one known failure. The Claude case and a full drift run will
stay red while this persists. The diagnostic and guide identify the login refusal. Adding a dummy key or treating the
prompt as success would leave tokenless delivery untested.

Codex 0.179.0 sent the bearer header when configured and omitted it when no token was configured (run
`60ff5fef-a5fc-41c3-82d9-f444ae3f7357`). Neither agent sent an extra API key on the requests observed.

## Open questions and possible follow-ups

A product change is still needed for tokenless Claude endpoints. This plan changes no product behavior. The decision is
recorded for review in TODO.md.

The browser forwarding checks landed separately in [#5768](https://github.com/scode/farhelm/pull/5768/changes) during
this work. Both changes describe which tests start logged out. Both the credential and browser checks use private homes.

## PRs

- [#5764](https://github.com/scode/farhelm/pull/5764/changes) checks recipe credentials on Claude and Codex requests.

## Checks run, reused and skipped

- `python3 -B scripts/run-harness-drift.py --no-upgrade --category credential_delivery --harness claude --harness codex`
  produced the three passing checks and one known failure above. A connection trace showed only loopback IP connections.
  The launch environment limits background traffic but provides no network sandbox.
- `cargo nextest run -p farhelm --test e2e -E 'test(/^real_agent_capture::drift::/)'` passed all 105 ordinary tests of
  the drift harness, including request parsing. These exclude the opt-in tests that launch the installed CLIs (ordinary
  test run `3f35ba86-67ea-456a-9d5e-098e96ce69a9`).
- `cargo clippy -p farhelm --test e2e -- -D warnings`, `cargo fmt -p farhelm -- --check`,
  `python -B scripts/check-test-sleeps.py`, `dprint check` on the changed Markdown and `git diff --check` passed.
  `python3 scripts/check-agents-md.py` and `python3 -B scripts/spec-for check --warnings --diff 96b536b5..5d618352`
  passed with advisory warnings on existing references.
- The runtime checks cover dbcc08d4. Only the spec participant list changed afterwards. The rebase retained the reminder
  in TODO.md and brought in Muse and terminal host changes independent of credential delivery.
- Skipped upgrades, unrelated categories and the full workspace suite. The goal covers installed CLIs and the runner
  already discovers the new cases without changes.

## Review gate

Opus 5.5 at high effort found no blocking issue. The combined spec review found the test crate missing from the shared
credentials file's participant list. Reviewed, then verified via delta review. No in-app wording changed, so the
user-facing text review was skipped.

### Landing

#### What else landed

This was the only plan in its round. Since the PR's base, main gained wrapped terminal link underlining
(wrapped-link-underline, #5767 and #5769), the remote browser forwarding checks for Codex and Claude Code
(drift-browser-opener, #5768), and queue bookkeeping; while it merged, a TODO-only change (#5771) also landed. The
browser forwarding checks edit the same drift test module and drift test guide as this plan.

The rebase met two textual conflicts, both in introductory wording each side had rewritten: the drift test module's
opening description of which cases use the ordinary vendor login, and the guide's "Prerequisites" paragraph. The landing
merged both wordings, so each now names both the browser forwarding and the credential delivery cases as needing no
login. The rest of the plan's changes came through the rebase unchanged.

A separate review of this PR against what main gained found no interaction. The browser forwarding change altered how
each drift case holds the test supervisor, which this plan's code also uses. That does not change what the credential
delivery launch sends, and the plan's code compiles and passes its tests against it. A browser opener configured on the
machine cannot reach these launches under either change.

#### The landing's spec review

The spec review ran on the rebased PR, because main had gained code since the PR's base, and found nothing to fix. It
confirmed that the test follows the decision given when the plan blocked: Claude's check without a token still fails,
says that the login prompt matches Claude Code 2.1.353's known behavior, and is not made to pass with a stand-in key.
Its record-only notes:

- The product still offers an API endpoint without a token for Claude, which Claude Code 2.1.353 answers with a login
  prompt instead of a request. Writing that down as a known limitation in the Claude Code part of the product spec would
  accept a new gap, which is the maintainer's decision. That decision is already in TODO.md's "Plan decisions to
  revisit" entry for this plan's blocked question, which is where to settle it.
- The test expects Farhelm's recipe credentials to win over an API endpoint address already set in the environment the
  supervisor was started from. Farhelm does that today, but the spec does not promise it, so a later change could
  legitimately break it and this check would then report drift. Adding that promise to the spec is optional.

#### Fixes the landing made

The review against what main gained and the spec review both pointed at the same two sentences, and the landing fixed
them. Both fixes are wording only: they pull in no new spec rules, and the spec check still passes.

- The merged module description said the credential delivery cases start "with neither", without saying neither of what.
  It now says that browser forwarding and credential delivery cases start in private homes with no login.
- The guide said a missing login is reported as "could not run", next to a category that deliberately reports Claude's
  login prompt as FAILED. It now names that known failure as the exception.

#### Possible follow-up

The validation inventory has an entry for the browser forwarding drift category but none for credential delivery. A line
there, and in the run-all-tests flow's drift paragraph, would say that this category needs no login, spends no turns,
and that Claude's FAILED result without a token is known and must not be made to pass. Without it, a full drift run in
that flow shows a failure someone might "fix" against the plan's decision. The landing did not edit those instruction
files, and no TODO entry was filed for this.

Nothing in the executor's report became untrue.

#### Checks

Checks run now, on the PR rebased onto the latest main with the landing's wording fixes, which is the tree that landed:
`python3 -B scripts/spec-for check` (0 errors), `cargo fmt -p farhelm -- --check`, `dprint check` on the changed
Markdown, `python3 releasing/check-changelog.py format`, `python3 -B scripts/todo-picker.py check`,
`python3 scripts/check-agents-md.py`, `python -B scripts/check-test-sleeps.py` (no unexplained delays),
`python3 -B scripts/test-run-harness-drift.py` (34 passed) and `git diff --check` on the PR's changes. All passed. After
the merge, main differed from the tested tree only in the TODO list, from the TODO-only change that landed meanwhile.

These ran on an arm64 Linux test machine against the rebased PR before the wording fixes, which change only a doc
comment and the guide. Both passed:

- `cargo clippy --all-targets -- -D warnings` (whole workspace).
- The recorder run of `cargo nextest run -p farhelm --test e2e -E 'test(/^real_agent_capture::drift::/)'` (run
  da2395a1-d9d1-40cd-85e2-e2f333e331ed, 110 passed, five more than the executor's run, from the browser forwarding tests
  main gained). This covers the non-ignored drift tests, including the new category's own unit tests.

Reused: the executor's live run of
`python3 -B scripts/run-harness-drift.py --no-upgrade --category credential_delivery --harness claude --harness codex`,
as its report describes it (three checks passed and Claude's known failure; runs 3d31342f-1b8d-411b-bf6c-ab80da751ed0
for Claude and 60ff5fef-a5fc-41c3-82d9-f444ae3f7357 for Codex). The rebase merged only wording, and nothing main gained
touches the credential delivery launch, so it still describes the code that landed.

Skipped: other live drift categories and agent upgrades, which spend vendor turns and need a separate opt-in, and the
full workspace suite, since the PR adds an opt-in test category and changes no product code.
