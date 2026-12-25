# Inside a sandbox or container, one sentence answers every restriction, also when it is not the reason

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

In a container session the user asks the agent to make another one like the session beside it, or to start one from a
saved template. Both are refused because agents there "can only act within their own sandbox or container". The first
request stayed inside it, so the sentence is wrong for it. For the second the reason is that the template names a host,
which the agent cannot see and the message does not say. Nobody learns that starting a session with the same choices
given as options would work.

## Details

`ENVIRONMENT_SCOPE_REFUSAL` (`crates/farhelm-helm/src/agent_requests.rs:364-369`) is returned for clone and for the
template and host commands by the check on fleet verbs, and by `confine_create` (2364-2398) for a template that sets a
host or a recipe. The code comment gives a reason for one fixed sentence: "so an agent learns the rule rather than a
per-verb detail it could probe around". The manual says that clone and the template commands are refused there, but not
templates that set a host (`crates/farhelm/src/agent_instructions.rs:295-302`).

The user's own templates are not a secret from a session the user started. Fix: keep the sentence and add the cause
where it is harmless: "use spawn or create instead of clone", and "template NAME sets a host or a recipe; give the
choices as options".

Suggested bucket: `other`, because spawn and create work there and the manual covers most cases.

Confidence: confirmed from source and the pinned test `confined_agents_reach_only_their_own_environment`.

Possible cover: R-S521F (`CONTRACT/agent-cli-environments.md`) fixes the exact sentence "for every refusal of a request
that reaches outside the asking agent's own environment", and R-YJGVF applies it to clone with a reason for refusing
clone. Neither says that the confusion is accepted. The reason for one sentence is only in a code comment.

This came from the whole-product user-experience review. It was read in the source, not run. The behavior is unchanged
on main at `f3cacd97a`, where some lines have moved.
