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

### Landing

This was the only plan in this landing. Since the plan branched off, main gained an operation that will later replace an
agent in place ([#7610](https://github.com/scode/farhelm/pull/7610/changes),
[#7612](https://github.com/scode/farhelm/pull/7612/changes),
[#7613](https://github.com/scode/farhelm/pull/7613/changes),
[#7620](https://github.com/scode/farhelm/pull/7620/changes)), the fix that keeps Restart away from other terminals
([#7633](https://github.com/scode/farhelm/pull/7633/changes)), typing into a terminal tab while it opens
([#7629](https://github.com/scode/farhelm/pull/7629/changes),
[#7632](https://github.com/scode/farhelm/pull/7632/changes)) and updates to the plan queue. The plan applied without
text conflicts.

One thing did clash, in tests only. Two tests of main's in-place Replace use a saved chat that Farhelm can't read, as if
a newer Farhelm had written it. They used saved-chat format 20 for that, and this plan adds format 20. I changed the
number to the highest possible one, so the next format won't break them again.

I also read the code for what happens when a Restart or the new in-place Replace comes in the middle of a `/clear`.
Before the switch, Restart reopens the old conversation. After it, Restart reopens the new one, though for a moment it
can ask you to try again shortly. The in-place Replace always starts a fresh agent. It only notes the old chat's
conversation ID in a notification and keeps messages that were never delivered if the new agent is a chat too. Before
the switch it takes both from the old conversation, after it from the new one. Only tests call it so far. Replace in the
app and `farhelm agent replace` still make a new session and delete the old one.

I had the plan reviewed again in full, because it changes what a Guarded session may do when it can't confirm
permissions. Four fresh reviewers split the specs between them and looked for bugs, and another looked for conflicts
with main. I also read the code, tests and spec changes myself. Nobody found a bug. Two small things came out of it, and
I fixed both before landing and checked them myself:

- A feedback item in the queue was out of date. If the agent lists its effort levels without saying which one is in use,
  Farhelm takes the first as active. If that's the one you chose, Farhelm doesn't send it, so the agent may be using
  another. The item still listed `/clear`, which this plan fixes. It now covers a launch, a Restart, and a clear that an
  older Farhelm had already switched. I left those alone because this plan only changes how a new `/clear` is set up.
  The item is still waiting for triage.
- A test no longer checked that a Restart warns at once when the agent refuses the saved model. The behavior hadn't
  changed, so I put the check back.

One thing to know for later. If the supervisor loses its connection to the agent's host process during a `/clear`, a
message that another agent just sent can be lost. Farhelm warns about it in the old conversation and repeats the warning
in the new one. But if the supervisor reconnects or restarts a second time before the `/clear` finishes, it forgets to
repeat the warning. The warning then disappears with the old transcript, and nothing in the new conversation tells you
that the message has to be sent again. If the `/clear` fails, the warning stays. Main has the same bug and it's already
in the feedback queue (`trailing-second-adoption-during-clear-erase.md`). A `/clear` now stays pending until the model,
effort and permissions are set, so there's a little more time for it to happen. I left it alone because it was there
before this plan and fixing it means saving those warnings across reconnects, which is its own piece of work.

Checks for the landing:

- I ran the slow builds and tests on a rented Linux machine (x86-64), because they're slow here.
- All 3,662 unit tests of the supervisor passed on the rebased plan (`cargo nextest run -p farhelm-supervisor --lib`,
  run `120a135f-2574-4ab1-bdcd-4ebaaf234bc7`). That includes main's new Restart and Replace tests. That run came before
  I restored the Restart check, so I ran the chat driver's tests again with it on the version that landed. All 303
  passed (`-E 'test(/^direct_agent::acp::/)'`, run `41499154-65c9-42cc-bd64-5e19429a7970`).
- The chat end-to-end tests passed, 38 tests with a stand-in for the agent
  (`cargo nextest run -p farhelm --test e2e -E 'test(/^direct_agents::/) | test(/fake_acp/)'`, run
  `5aa06624-374a-4cf7-a257-735badb4bd63`). One of them skipped its zsh part, because zsh isn't installed there.
- The app's chat unit tests passed on the version that landed, 1,609 tests
  (`cargo nextest run -p farhelm-gui --lib -E 'test(/direct_agent/)'`, run `b5a0a152-da63-420f-bd9a-de98045a3a0b`).
- So did the protocol and test agent tests, 552 tests (`cargo nextest run -p farhelm-proto -p farhelm-fixtures`, run
  `599fb223-4c35-4c58-8f11-1509ac6d1c5a`).
- On the version that landed, Clippy passes for the supervisor, the protocol, the test agents, the command line tool and
  the desktop app. So do the formatting, whitespace, changelog, TODO, test delay, instruction and spec checks. The spec
  check gives 380 warnings and no errors, the same as main without the plan.
- I didn't run the real Antigravity again, because the plan rules it out. I skipped the app's screenshot and end-to-end
  checks, since the plan changes only comments, specs and tests there.
