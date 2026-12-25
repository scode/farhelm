# Farhelm asks the user to approve an agent's restart that it already knows is impossible

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

An agent asks to restart a shell session, an agent session started without a way to resume, or one whose conversation
Farhelm has not recorded yet. The user gets a card headed "Restart a session, resuming its conversation", reads it and
presses Allow. The restart is then refused because there is nothing to resume. Only the agent is told, so the user
believes that the session was restarted. The app's own Restart is greyed out for the same session.

## Details

Bucket: `other`. A wasted interruption. Nothing is stopped or lost.

Before the card, the helm checks only `require_restartable_launch`, which refuses old Grok launches and retired agents
(`crates/farhelm-helm/src/agent_requests.rs:741-835`, `crates/farhelm-helm/src/sessions.rs:2468-2492`). The cached
session holds `restart_offer`, but `cached_launch` (`agent_requests.rs:3187-3194`) keeps only its launch. The supervisor
enforces the offer after the Allow with "this session cannot be restarted"
(`crates/farhelm-supervisor/src/service/core.rs:13596-13612`). The offer is anything but Resume for shells, for launches
without a resume command, and before a conversation is known
(`crates/farhelm-supervisor/src/agent_kind/mod.rs:2469-2492`).

A fix refuses before the card when the cached offer is not Resume, with the reason the offer already carries, and keeps
the supervisor's check.

Confidence: confirmed from source.

Coverage: `R-1B2H0` says shells have no Restart, and `R-B9YFG` says that the supervisor checks again when it handles the
request. Neither says that the user should be asked first. `doomed-agent-requests-still-ask` has the same pattern for
other actions.

From the whole-product user-experience review at the commit above. Source and contract reading only; nothing was built
or run. Line numbers are at that commit. Main at `f3cacd97a` still has the problem.
