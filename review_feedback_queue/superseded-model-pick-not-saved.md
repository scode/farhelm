# A model the agent accepted is not remembered when a quick second pick is refused

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

If the user picks one model and then another before the agent has answered the first, and the agent accepts the first
but refuses the second, the session runs the first model but Farhelm does not remember it. The next plain Restart goes
back to whatever was saved before, with no warning.

## Details

Bucket: `other`. A model or effort choice reverts at the next Restart and can be picked again.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer record `sup-direct-acp-1/f3`. Source and contract analysis only, unless the text says
otherwise.

Coverage check when recorded: Possible cover for triage: R-A6JEC says 'superseded replies, RPC errors, changes the agent
did not take and requests retired on lost output (R-2G0T3) save nothing'. It gives no reason and does not address the
two together, and R-QHC43, the product rule, promises that an accepted choice persists.

Location: `crates/farhelm-supervisor/src/direct_agent/acp.rs:3674`.

on_response's SetConfig arm computes accepted = !refused && !setting_superseded (acp.rs:3674; setting_superseded at
acp.rs:2743), so an answer to the first pick is not accepted while a later change of the same option is pending, and
accept_pair is not called. When the second pick then gets an error, accepted is false again and nothing saves the pair.
The live configuration still shows the first model, taken from its answer. /effort behaves the same. The route is the
app's /model and /effort commands, which send SetConfigOption (crates/gui/farhelm-gui/src/direct_agent/view.rs:5093);
run_slash (view.rs:5061) sends a second pick without waiting for the first, and on_input accepts it (acp.rs:4944).

The spec pulls two ways. CONTRACT/direct-agents.md R-QHC43: "An accepted `/model` or `/effort` choice persists for that
session across `/clear` and plain Restart". crates/farhelm-supervisor/src/direct_agent/CONTRACT.md R-A6JEC: "superseded
replies, RPC errors ... save nothing". R-A6JEC does not mention the two together or say the lost choice is accepted. By
R-STXSN the product rule governs. /clear is not affected, since it carries the live choice.

Verify by reading, or from the test only_explicit_accepted_changes_override_the_launch (acp/tests.rs:10396), which plays
this exact order and expects no saved pair. So the driver behaves as its authors meant, and the open question is which
rule wins.

Fix: when the last pending change of an option is refused, save the pair the agent currently reports if an earlier
superseded answer had been accepted.

Suggested bucket: other. A model choice reverts and can be picked again. Confidence: confirmed for the driver by source
reading, not execution.

possible_cover: R-A6JEC, partly.
