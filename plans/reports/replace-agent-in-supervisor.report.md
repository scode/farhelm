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
