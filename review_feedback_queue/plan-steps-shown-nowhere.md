# The agent's plan shows only as a count, never its steps

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

You ask for a larger change and the agent makes a plan of seven steps. Above the prompt you read "Working (4m 10s) · run
cargo test (38s) · plan 3/7". You want to know what the steps are, so that you can stop the agent early if it
misunderstood. Nothing shows them, and the count disappears when the turn ends. If you then ask a short, unrelated
question, the line can show the old plan's count again.

## Details

The host passes on each step's words and state (`crates/farhelm-supervisor/src/direct_agent/acp.rs:4502-4511`). The app
stores them (`crates/gui/farhelm-gui/src/direct_agent/transcript.rs:1196`) and uses them only to count (`plan_progress`,
1616-1624) for the activity line (`view.rs:8285-8288`). A new plan adds no row to the conversation. The host clears a
plan only when a fresh conversation opens, and the app shows whatever plan it holds whenever a turn runs, so a finished
plan's count can stand beside later work.

Verify by searching for uses of `plan_progress`. Fix: show the steps with their states on demand, as a foldable row or
from the count, and leave the count out until the agent reports a plan in the current turn.

Suggested bucket: `other`. The work can still be followed through its steps in the conversation. Confidence: confirmed
that the steps are never shown. Not verified: how often Antigravity sends a plan, and whether it clears a finished one
itself.

Possible cover: R-P2FZ3 specifies plan progress on the activity line and gives no reason for leaving the steps out.
R-TVR0D lists plan entries among the text the surface escapes, as if they were shown.

This came from the whole-product user-experience review of the reviewed commit. It rests on reading source and spec;
nothing was run. The code concerned is unchanged on main at `f3cacd97a`.
