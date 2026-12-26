## What this was about

If a chat's working folder disappears or points somewhere else, Restart should refuse before disconnecting the running
agent. The terminal test exercises a different path and would miss a regression specific to chat. You asked for the same
protection in the chat tests.

## Things you should know

Both new tests give Restart permission to stop the agent. Each checks that the refusal names the folder and the right
cause, then sends a message through the original viewer and gets a fresh answer from the same agent. Neither case stops
the session or starts another run. This adds coverage without changing how Restart works.

## Open questions and possible follow-ups

None. The two cases cover a missing folder and a link that now points elsewhere. Permission errors were outside the
requested scope.

## PRs

- [#6942](https://github.com/scode/farhelm/pull/6942/changes) tests that a refused Restart leaves chat connected.

## Checks run, reused and skipped

On Ubuntu x86-64 I ran `cargo nextest run --locked -p farhelm-supervisor --lib -E` with these filters.

- `test(folder_refuses_restart_and_keeps_chat_connected)` passed both cases on 03c83c17 (run
  `6b38b434-2016-4a5e-b56e-381d6e3d4764`). I then deliberately closed the connection before checking the folder on a
  temporary revision, c278b85d. Both tests caught the closed connection (run `3f34b077-8677-4ef3-bcde-b4e86391c83f`). I
  removed that change.
- `test(/^service::core::tests::direct_agents::.*(restart.*refus|refus.*restart)/)` passed all 18 cases on f1a6292b,
  including both new cases and existing users of the shared test setup (run `406ce1f8-6696-4ac3-8dbd-f413e2acf0ac`).

Formatting, test delay checks and spec structure passed. The spec checker reported zero errors and warned about the
approved wording on which tests used to restart a plain command. I kept it because it distinguishes those tests from
chat tests that already have a saved conversation. I reused no earlier results and skipped unrelated suites and live
vendor tests. The supervised test agent gives a predictable reply on the real chat connection.

## Review gate

Opus High prompted a stronger check of the initial conversation history and two fixture clarifications. I applied all
three. The wording review did not apply because no in-app text changed. Both parts of the full spec review were clean at
f1a6292b.
