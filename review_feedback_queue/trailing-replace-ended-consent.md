# R-QT4W7 overstates consent when an agent replaces an ended session with --stop-if-running

Reviewed commit: e2c74cb5a8012de460df0bde3741bde9638853b7

## TLDR

The internal spec says the flag lets a replacement stop whatever runs. The card still promises to cancel if an ended
agent restarts.

## Details

The live guard in crates/farhelm-helm/src/agent_requests.rs:3617-33 uses NothingAlive for an ended agent with no tabs
regardless of the flag, and AgentEnded if tabs remain and the flag was given.
crates/gui/farhelm-gui/src/approvals/model.rs:1136-53 tells the user this. A restart while waiting must therefore
prevent creation under CONTRACT/agent-cli-core.md:89-93 (R-2TJWS), contrary to the blanket wording in
crates/farhelm-helm/src/sessions/INTERNALS.md:25-26. Revise the summary to say that the flag permits stopping only what
the live snapshot's guard covers, preserving the distinction for a potentially running direct Error. The current guard
implements the product rule.

Suggested bucket: other, incorrect internal specification only. No shipped loss shown. Confidence: confirmed by source
and contracts. No runtime observation.

Possible cover: none

Introduced in 225ab31000b74494938d419b7c2ada867d1b1373.

Trailing review helm/l3.
