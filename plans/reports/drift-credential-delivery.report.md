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
