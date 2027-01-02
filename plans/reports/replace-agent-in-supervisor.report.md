## What this was about

Today, replacing an agent creates a second session and deletes the first one, including any terminal tabs. This builds
the part the supervisor needs to replace the agent where it is. Only tests call it. Replace in the app and
`farhelm agent replace` still work as before.

## Things you should know

The old agent stops first. A shell running in another tab keeps running. The session keeps its ID, folder, attachments,
credential and notifications. The new agent gets a fresh identity even if you choose the same settings. Its screen and
conversation start fresh unless you name a conversation to open. When Farhelm knows the old conversation ID it saves it
in a notification. The ID alone can't reopen a Codex chat in Farhelm.

If the new agent definitely didn't start and the supervisor can save the undo, the old record comes back. The old agent
stays stopped. Restart can bring it back if it could before. The undo takes another launch number so late reports from
the failed start can't attach to the restored agent. An agent that was unknown stays unknown until the supervisor checks
again at startup. A host the supervisor had to end can't supply its history. In the rare case where it kept a later
terminal but couldn't remove the failed launch's record, restarting the supervisor can also hide the old terminal.
Restart or another Replace can still proceed.

When the start is uncertain or the undo can't be saved, the session stays with the new agent. Between chats, undelivered
messages carry over without being sent. The supervisor can lose them if it stops before a new host has them. A switch to
a terminal drops them once the old chat won't be restored.

In the new operation, a tab that is starting or unreachable does not prevent replacement. A missing or changed managed
checkout does. A session without saved settings needs explicit settings. For an older session without a recorded real
folder, the supervisor keeps the folder lock through the change so the last owner of a managed checkout can't remove it
meanwhile. Other launches and deletions on that host can wait longer in this case. The listed folder stays the same.

A request must still match the launch and agent the caller saw. A repeated request can fail even after an undo. As with
Restart, terminal credentials are read at launch, so a credential failure can come after the stop. A failure saving
confirmation can leave the new agent running. Never retry based on an error alone.

Bulk replacement checks again for a conversation before stopping. An agent asking for a replacement can't take over a
disputed launch. The future app request can recover one with unconditional consent if the supervisor can account for
every agent. Two terminals claiming one launch number prevent replacement even then. Settling an unfinished launch can
end its starter before a later check refuses. A failed check after stopping can leave the old agent stopped with nothing
started.

## Open questions and possible follow-ups

Start planning milestone 6 immediately after review. Keep all callers on the old behavior until one PR switches them
together. First audit changes to Create and Replace since December 31, including agent requests. The supervisor can do
the swap, but switching callers now would be unsafe. [#7609](https://github.com/scode/farhelm/pull/7609/changes) landed
meanwhile. It tells agents to delete the old ID only on explicit instructions from Replace. A resumed agent can still
remember the earlier advice. Following it could delete the new agent and all the tabs. A retry after a lost reply could
replace the new agent again and send the first message twice. Decide how to refuse both old commands and how an agent
checks what happened. Test the old instructions against that design before switching callers.

That milestone owns the wire, helm, CLI and app changes. For a user request, deny the old agent's pending approvals and
environment wait before taking its lock and refuse new approvals while waiting. An agent request must try the lock
without cancelling the target's approvals first. In both cases retire the old agent's waiting cards, including link
requests. Invalidate approvals that target the old agent, such as a pending Delete. Refuse requests queued by the old
agent after the swap by checking identity again after a wait. The credential survives. Keep the approved settings,
folder, connection and permissions. Keep the session creation key reserved and distinguish the new agent's requests from
the old one's retries.

A chat can show an error while its agent keeps working. Even when the launch belongs to the right agent, Farhelm may be
unable to tell whether this is still the failure the user saw. The supervisor refuses a request tied to that failure. I
recommend keeping that refusal in the app. It can leave Replace unavailable, but treating a yes to stopping an unknown
agent as permission here could stop work that began after the error. Milestone 6 owns that choice because it sets the
confirmation wording and decides which evidence the app sends.

Tell the viewer to stay on the session, protect text being typed, and unlock the prompt even if the reply was lost. Show
whether the agent stopped, which record remains and whether Restart can help. Point to the notification for the old
conversation ID. Update the CLI's output and advice, the bell and Restart's warning about deleting the session together.

## The PRs

- [#7610](https://github.com/scode/farhelm/pull/7610/changes) separates stopping the old agent from starting the new one
  and shares launch validation.
- [#7612](https://github.com/scode/farhelm/pull/7612/changes) saves or restores the agent and notifications together.
- [#7613](https://github.com/scode/farhelm/pull/7613/changes) replaces an agent in an existing session.
- [#7620](https://github.com/scode/farhelm/pull/7620/changes) handles lost agents, bulk requests and requests from
  agents.

## Checks run, reused and skipped

On Linux, real terminal and chat hosts ran stand-in agents. The tests covered all four pairings, with the previous agent
running or ended, a shell in another tab, repeated replacement, restarting and recovering after a supervisor restart. A
separate test used real systemd scopes to check that an orphaned agent's processes die and the tab's survive.

All four pairings also ran with injected failures. Tests interrupted the supervisor after recording, starting and
publishing and opened the state again. They exercised failed starts, failed undo, uncertain starts and disappearing
rows. These were controlled interruptions. No power loss was involved. Tests constructed conflicting tags, damaged
records, old database state and late reports, and used unresponsive hosts and simulated peers. A database test compared
every session column against Create.

I ran Clippy with warnings denied for the supervisor library and all targets, Rust formatting, dprint, the spec and TODO
checks and the test sleep checker. The spec check reported 378 warnings and no errors. Every one of the 336 test delays
had a reason.

I used the test recorder with nextest, four slots and no retries. Earlier selections covered Create, Restart, Delete,
host handover, chat and storage at each step. A skipped zsh check passed with zsh available
(f0fe92cf-fa64-4597-944e-9f191f205f84). A Claude hook refusal (e6cbac60-3b1d-4d0b-935e-e2db042f2012) and an unconfirmed
shutdown (a3b6e983-8c64-4953-8afb-22e599931bd6) did not recur in isolation (c79de0db-7bbc-4bdd-8321-e2aa33c686b7 and
5429a2d0-fa07-44bc-8ec4-39ef4536495f). Load may have contributed.

At `5135f9a7`, `cargo nextest run -p farhelm-supervisor -p farhelm --lib --tests` including end-to-end tests passed
4,641 of 4,646 selected tests (4f65c674-ea86-42bd-9236-0357c5a27fee). Nextest excluded 135. There were no runtime skips.
I kept the passing results for unchanged paths. Of the five failures,

- A viewer warmup timeout and a silent terminal still visible immediately after shutdown passed alone
  (50b9fc3d-b8d2-4df1-8781-f2dcd327959b and 2148e7a1-9814-4b52-87a8-9e42bdf8f2e5). I couldn't establish the causes.
- A chat fixture lacked evidence the agent was gone. A changed socket could let a replacement proceed after a different
  peer answered. I fixed both and reran 74 focused cases at `f8954316`, including the silent terminal. All passed
  (f299ae65-5c0b-417c-967e-53a5b6ebc3bd).
- The Podman lifecycle test failed at the rootless probe. Isolated runs got past it but timed out connecting to the
  container (e0e21567-3719-42b9-b187-314693f11c5d) and failed to find a file for download
  (92f20eae-6782-4831-b894-48c8a2c7760f). The full lifecycle passed in isolation at `608014c6`
  (21dfacc8-2d37-46c1-a7eb-b9be4ef83119), without runtime skips. The earlier failures occurred at different stages under
  load. Their cause is uncertain.

At `608014c6` all 318 selected supervisor tests passed (fcf9f4c7-fc74-4111-9e3a-a2c32d17f493), including replacement,
direct chat and launch cleanup. No runtime skips. I reused these results and both Clippy runs for `ed51cad3`. Only a
spec reference changed. I reran dprint and the spec checker on that edit. I skipped the desktop, real vendor sessions
and macOS. Only tests call the new operation and this was a Linux host. Actual app disconnects need the next milestone's
handler.

## Review outcome

Opus and GPT 6.3 Astra reviewed each PR independently at high effort. The fixes included protecting other sessions'
connections, keeping a readable chat available for undo and refusing when another peer takes its socket. Whole-stack
spec review caught a case where restarting a chat after an interrupted switch could leave an old Codex profile behind. I
fixed that and clarified consent and recovery rules. A separate review of the changes found one missing reference to the
profile cleanup rule. I corrected and verified that locally. I skipped the in-app wording review because no user-visible
text changed.

### Landing

This was the only plan in this landing. It landed as delivered, apart from one value in a test. While it was being
built, main gained the model and effort shown above the prompt in Claude chats
([#7623](https://github.com/scode/farhelm/pull/7623/changes),
[#7624](https://github.com/scode/farhelm/pull/7624/changes)), new advice to agents about deleting a replaced session
([#7609](https://github.com/scode/farhelm/pull/7609/changes), which the report covers), a test setting for Grok
([#7615](https://github.com/scode/farhelm/pull/7615/changes)) and some TODO and effort notes.

I rebased the plan twice, because the Claude changes came in while I was checking it. Nothing conflicted in the text,
but the effort change affected one of this plan's tests. The effort is saved with the chat's state in a new format,
number 19. The test used 19 to stand for a format from a newer Farhelm that this version can't read, so I changed it to
20. Otherwise the two fit together. The new agent starts with the model and effort in its launch settings and reports
its own. A switch made while the old chat ran doesn't carry over.

I had the plan reviewed again in full after the first rebase, because it changes the rules for when Farhelm may stop an
agent that it lost track of. Four fresh reviewers split the specs between them and looked for bugs, and another looked
for conflicts with main. I also read the code and the spec changes myself. Nobody found a bug or anything that had to
change before landing. After the second rebase I read the Claude changes separately and had the conflict check done
again. I paid most attention to what people use today. Restart, creating and deleting sessions and today's Replace
behave as before.

There's one small addition that can't matter until milestone 6. If a session went from Codex in a terminal to a chat and
the switch was interrupted, restarting the chat removes the profile file that Codex left.

A few things to know for what comes next:

- The Restart bug that went under "Immediate" in the TODO after you reviewed the previous milestone is still there. If
  Farhelm's record of where a terminal agent runs is damaged and points to an open tab, restarting the agent can
  disconnect you from that tab. The check that prevents this is now on main, but only the new operation uses it. The
  plan said to leave Restart alone, and I did too, because the fix has its own plan, `restart-spares-other-terminals`.
  It was waiting for this one and can start now.
- After an older backup is restored, a session can turn out to hold a newer agent than its record shows. The new
  operation then refuses unless the app's request agrees to stop the agent whatever it's doing. The refusal only says
  that Farhelm couldn't replace it, not what to do next. Nobody can see that message yet. I left it for milestone 6,
  which writes the questions and messages people will see. It could ask for that consent, or send an agent's request
  back to the user.
- The brief for this effort (`efforts/replace-agent-in-place.md`) still says that nothing in its design has been built
  and that this milestone takes three PRs. It took four, and the first part was out of date even before. I left the
  brief alone because such briefs are updated when you review a plan.

Checks for the landing:

- I ran the tests and Clippy on a rented Linux machine (x86-64), because these builds are slow here.
- After the first rebase, before the Claude model and effort changes came in, I ran all tests of the supervisor and the
  command line tool, end-to-end tests included (`cargo nextest run -p farhelm-supervisor -p farhelm`). All 4,646 passed
  (run `47ba8ae8-0c40-46c8-8df1-0292389d4e1b`). That covers the failures the report mentions, including the Podman one.
  None came back.
- On the version that landed, with those changes and the fixed test, I ran all supervisor tests and the end-to-end tests
  for chats (`direct_agents`) again. All 3,650 passed (run `193e4403-9814-4fdb-9c1f-3985621d88e9`). I didn't repeat the
  other end-to-end tests, since neither the Claude changes nor the test fix touches what they cover.
- One test skipped itself in both runs because that machine has no zsh. The report has a passing run with zsh.
- Clippy passes on the version that landed.
- Formatting, whitespace, changelog, TODO, test delay, instruction and spec checks pass on it too. The spec check gives
  379 warnings and no errors, one warning more than in the report. The new one comes from main.
- I skipped the desktop app, macOS and real agents. Only tests call the new operation so far. No test replaces a chat
  that uses Farhelm's real Claude code. For that combination I relied on reading the code.
