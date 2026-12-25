# Inside a sandbox or container, a mistyped template name points to a command that is always refused there

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

An agent in a sandbox session may start another session there from a saved template. If it gets the name slightly wrong,
it is told that `farhelm agent templates` lists the templates. That command is refused in every sandbox and container.
The agent cannot find the name, and may conclude that templates do not work there at all.

## Details

`confine_create` (`crates/farhelm-helm/src/agent_requests.rs:2364-2398`) refuses only a stored template that sets a
place, so an unknown name reaches the ordinary refusal in `resolve_with`
(`crates/farhelm-helm/src/agent_launch.rs:213-228`). The template listing is refused for every caller in such an
environment.

Fix: there, say "ask the user for the exact name" instead of naming the command.

Suggested bucket: `other`, because the user can supply the name.

Confidence: confirmed from source.

Possible cover: R-DFYFM (`CONTRACT/agent-cli-environments.md`) refuses the listing and R-8WQ9G allows creating from
templates there. Neither covers the advice.

This came from the whole-product user-experience review. It was read in the source, not run. The behavior is unchanged
on main at `f3cacd97a`, where some lines have moved.
