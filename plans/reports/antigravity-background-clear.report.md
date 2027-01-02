### What this was about

In a Guarded Antigravity (Farhelm) session, `/clear` used to leave the old conversation as soon as the agent named a new
one. If the agent couldn't confirm that it would ask for permission, the session failed. You had to restart it.

Farhelm now keeps the old conversation until the new one is ready. If setup fails, a warning explains why and you keep
the old transcript and permissions. Escape cancels the clear even during Guarded setup. If the agent refuses the model
or effort, Farhelm warns and switches automatically. The new conversation uses the agent's own choice for that setting
and receives the waiting messages.

### Things you should know

- You wanted a healthy clear to succeed even if the agent sent contradictory updates. Only replies confirm permissions.
  If a later report casts doubt on them, Farhelm asks once more before switching. It sends no prompt to a discarded
  conversation. If the old conversation had stopped asking for permission, it still runs that way after a failed clear.
- There's no timeout. The app holds messages you type until the switch and gives them back if you cancel or setup fails.
  Quitting the app while they wait loses them. Messages from other agents wait on the host and go to whichever
  conversation remains.
- Restart during setup picks the old conversation. An earlier supervisor may already have switched when you update. Only
  then can Guarded setup still fail the session. If the agent stops reading input, you keep the old conversation on
  screen but can't send more prompts.
- Farhelm leaves the unused conversation open in the same agent process. Closing it might interrupt background commands.
  Restart or Stop ends the process.

### Open questions and possible follow-ups

I'd stop the planned work on slash commands and clear here. The failures found here were ordinary setup and recovery
bugs. They didn't require guessing which conversation a message belonged to. The supervisor still needs to remember what
changed until the host confirms the switch, and to handle missing replies and messages taken back. All three
integrations need that. The slash menu rule has grown again, to about 1,600 words of detail before the test references
(R-51AQN). This change leaves it alone. I'd revisit it separately only if new failures point to ambiguity in how Farhelm
interprets a pick.

The new conversation has a 2 MiB limit for saved settings, commands and warnings. A second unusually large menu can put
it over that limit and cancel the clear. Separately, a size estimate suggests the old conversation alone can exceed the
12 MiB checkpoint budget with heavily escaped menu labels, a large partial message and undelivered prompts. I haven't
reproduced that combination, so I don't know whether it would prevent Farhelm from saving or recovering a session. The
plan explicitly leaves the existing budget issue for separate work.

I'd handle one existing Restart bug separately. A plain Restart can miss a saved model if the agent lists it after the
first 64 choices. For example, it can warn and save Flash even when Pro is still available at position 65. The fix here
checks the full list when clearing. Changing the separate launch path would go beyond this plan.

A damaged reply can still leave a clear waiting until Escape if Farhelm mistakes it for an unreadable notification. The
plan explicitly retains that limitation. The feedback about a failed Guarded launch suggesting YOLO also stays open for
launch and older clears that already switched. It can give the impression that YOLO selects a mode such as Plan when it
actually disables permission checks. Those errors fall outside the new setup path. I left a note for the Antigravity
docs refresh because code plans don't edit the published pages.

### PRs

- [#7631](https://github.com/scode/farhelm/pull/7631/changes) separates conversation settings from the running session.
- [#7634](https://github.com/scode/farhelm/pull/7634/changes) switches only after setup succeeds.

### Checks run, reused and skipped

Recorded nextest runs used four slots and no retries on an Ubuntu 24.04 x86-64 boat.

- `cargo nextest run --locked -p farhelm-supervisor --lib -E 'test(/^direct_agent::/)'` passed 1,096 tests before and
  after the refactor (4d160488-755d-4265-af9c-ebecaba9de7c and 38e3469c-0fea-420f-9fc8-c8ceeae41884). An intermediate
  build failed on a moved helper (3e04ea3a-9755-4f7e-9753-4c1854104ed1). Restored the method. The ignored
  `write_golden_fixtures` test generated format 20 examples (e243e7b9-61df-4f11-91b1-46919287f897).
- `cargo nextest run --locked -p farhelm-supervisor --lib -E 'test(/^direct_agent::|service::core::tests::direct_agents::/)'`
  passed 1,337 tests (645eadd4-f2e1-4e5a-b5b6-776c62a5b2d3). The first run (56d81fe9-b7bb-4032-bd69-c30a15b24475) caught
  four stale expectations and a warning that left out the model the agent kept. All five passed separately after repair
  (5803325e-777a-40fa-86da-347b32a2cd2c).
- The duplicate-ID and large-menu tests failed on the previous code (f86f741b-df84-46f1-ba8f-5f88c69b4872 and
  24f76484-5360-4dcf-bbef-51bab6f6d2a3) and passed after repair (95267fbd-1516-4b85-885d-2a9540747fee and
  515f9844-8b35-43e9-9e04-ecfabd443b44). The direct-agent selection passed 1,136 tests including recovery from saved
  conversations (0d0c4249-a43d-4b10-a56b-596d8277ff36). The final wording run passed all 1,136 again on 4dd7c9b1
  (ad298da8-f8e4-43bf-b25e-6718e3df3a0a). Reused the service tests from the 1,342-test combined run at 495cab17
  (adbe2f6f-5f6a-4583-a649-f89096d491e9). The subsequent menu and confirmation fixes are inside the driver. They don't
  change how the service stores a settled choice.
- `cargo nextest run --locked -p farhelm-fixtures -p farhelm --test fake_acp --test e2e -E 'binary(fake_acp) | test(/^direct_agents::/)'`
  on fb2184d6 (f7b3984a-62ad-4492-a7a1-fc0f811f1bae) reported 49 passes including refusal, prompt destination and retry.
  I repeated these checks on 4a8654fa (1feefdb6-feb2-4752-aca9-10709760ac9b), again with 49 passes. Only warning wording
  and its unit assertions changed afterward. No zsh was installed, so the login zsh check inside one test skipped.
- Passed `cargo clippy --locked -p farhelm-supervisor -p farhelm-fixtures --all-targets -- -D warnings`,
  `cargo fmt --all -- --check`, dprint on changed Markdown and JSON, `scripts/check-test-sleeps.py`,
  `scripts/check-agents-md.py`, `scripts/todo-picker.py check`, `releasing/check-changelog.py format` and
  `scripts/spec-for check` for the changed code, fixtures and references. I reused the agent instructions, TODO and
  changelog checks from d1ddd4a7 because those files stayed the same.
- No live agent trials per plan. No GUI battery because the app changes are comments and specs only. The selected suites
  cover the affected supervisor and fake agent paths.

### Review gate

Opus reviewed both PRs. The fixes include preserving a warning about an invalid request ID through the switch and
keeping a confirmed choice when the agent still offers it but omits its current value.

The stack was reviewed against the specs, then verified via delta review. The repairs cover malformed forms, large
menus, shared control IDs and a model that changes when the agent answers an effort request. Where two controls report
different current models, setup now uses the first reported value, the same one the app shows.

The user-facing text review found four warnings to improve. I verified the wording and assertions locally against the
reviewed rules. The warnings now explain when a request was ignored or refused, why tool activity can make permission
requests unsafe, and why the conversation can stay open even when the agent can no longer take prompts.
