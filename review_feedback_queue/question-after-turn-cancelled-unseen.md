# A question asked after the agent's turn has ended is cancelled unseen

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

An agent starts background work, replies, and its turn ends. A little later that work needs a decision and asks a
question. The user is there but never sees it. The conversation says
`The agent asked a question outside a turn, so it was cancelled.` They don't know what was asked or what the words mean,
and the background work goes on without an answer. Had it asked for permission instead, the request would be on screen.

## Details

`on_elicitation` (`crates/farhelm-supervisor/src/direct_agent/acp.rs:4283-4296`) answers a form with `cancel` when no
turn is open and adds that notice. `on_request` (3907 on) holds a permission request with or without a turn. The test
`a_form_outside_the_conversations_open_turn_is_cancelled` (`acp/tests/questions.rs:1197-1260`) pins the difference. Its
comment says that a form could hold a session waiting for good with no turn whose end could take it back. The same is
true of a permission request, and the user can decline or cancel a form.

A fix would hold a form of the session's own conversation when no turn is open, until it is answered, taken back, or the
agent ends or clears. At the least the notice could say what the user can do, such as asking the agent to put the
question in the chat.

Confidence: confirmed from source and that test. Unverified premise: that Antigravity sends a question with no turn
open. `efforts/direct-agent-experience.md`, "What Google documents about background work", quotes release notes about
permission requests after a turn (1.5.10) and about forwarding questions from subagents (1.5.16), but also that most
background work keeps the turn open (1.5.15).

Suggested bucket: `other`.

Possible cover: the table in R-FW5K0 gives `cancel` and a warning to a form 'with no turn open'. It gives no reason.
FILTER.md's filter on harm without an established route may match, if triage finds that the release notes don't support
the premise.

This comes from the whole-product user-experience review of the reviewed commit. It was read from source and nothing was
run. The code concerned is unchanged on main at `f3cacd97a`.
