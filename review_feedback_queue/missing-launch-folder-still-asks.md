# The user approves an agent's new session before Farhelm checks that its folder exists

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

The user asks an agent to start a helper on another machine, and the agent guesses the folder from its own machine. The
card shows the folder, the user presses Allow, and the launch is refused because there is no such folder. The user sees
the card go and no session appear. The agent corrects the path and a second card arrives. A clone to another host keeps
the source's folder unless told otherwise, so it falls into the same trap.

## Details

Bucket: `other`. The agent is told clearly and nothing is lost. It costs the user a second decision.

Create and clone look up the folder on the target before the card only when the launch carries workspace trust that
follows the folder (`pins_approval_cwd`, `crates/farhelm-helm/src/agent_requests.rs:2266-2273` and `4282-4284`,
`crates/farhelm-helm/src/workspace_trust.rs:57-77`). Every other launch first meets the check in the target supervisor
(`crates/farhelm-supervisor/src/service/core.rs:4438-4443`, "working directory does not exist"). Whether the typo is
caught early therefore depends on a trust setting.

A fix makes the same lookup before the card for every launch into an existing folder, and keeps the later check. An
unanswered lookup should not block the card.

Confidence: confirmed from source.

Coverage: `R-K5YDV` says that a missing folder is the target supervisor's refusal, passed on word for word. It does not
say that the user should be asked first. Related: `doomed-agent-requests-still-ask`.

From the whole-product user-experience review at the commit above. Source and contract reading only; nothing was built
or run. Line numbers are at that commit. Main at `f3cacd97a` still has the problem.
