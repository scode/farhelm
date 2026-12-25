# While a sandbox or container is being built, the agent that asked can change nothing else

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

A user asks an agent to start three sandboxes, one per task, and allows the first. While it is being built, the agent's
second request is refused after about half a minute, because "an earlier change requested by this session is still in
progress or waiting for the user's approval". The user looks for something to approve and finds nothing. The builds run
one after another, and each needs its own approval when its turn comes, so the user cannot approve them together and
walk away. Renaming or stopping a session is refused too in the meantime.

## Details

A changing request claims the asking session's fence and gives up when another request holds it
(`crates/farhelm-supervisor/src/service/handlers.rs:3690-3725`). The fence is released when the helm answers. For a new
environment the helm answers when the launch ends, or after 30 minutes
(`crates/farhelm-helm/src/agent_requests.rs:4945-4972`). By then the launch has long been a task of the helm's own,
which carries on without the request.

The plan `deletes-finish-or-say-why` (PR 7) ends that wait early only when the user deletes or replaces the asking
session, and says why it does not release the fence at the hand-over. This case therefore remains.

Fix: let further creates pass once the launch has been handed over, weighed against that plan's reason. At the least,
name the build in the refusal and in the manual, which only says to wait for the first change
(`crates/farhelm/src/agent_instructions.rs:286-287`).

Suggested bucket: `other`, because it costs time and causes confusion, and nothing is lost.

Confidence: confirmed from source.

Possible cover: R-4TE2D and R-XMMNT (`crates/SHARED/agent-relay.md`) specify the fence with the wait for an approval in
mind. Neither discusses a build. The plan covers only a user's Delete and a Replace.

This came from the whole-product user-experience review. It was read in the source, not run. The behavior is unchanged
on main at `f3cacd97a`, where some lines have moved.
