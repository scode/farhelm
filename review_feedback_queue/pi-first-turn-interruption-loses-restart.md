# An interruption during the first turn of Pi or OMP loses Restart although the agent has replied

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

A user starts Pi or OMP with a prompt that describes a long piece of work. The agent writes many replies, but Restart
stays grey, although Farhelm says it becomes available after the first reply. If the host reboots or the agent crashes
during that first turn, Farhelm says it never captured the conversation and offers to start over. The conversation is
saved on disk, and the user has to find its file by hand.

## Details

The helper that Farhelm gives Pi reports when the session starts and when the agent's run ends
(`crates/farhelm-supervisor/assets/pi-conversation-v1.ts:33-59`). At the start a new conversation has no file yet, so
that report carries none (`:36`), and Farhelm keeps the conversation as not resumable. The comments there say that the
file appears with the first reply and that the report at the end of the run supplies it. The helper for OMP adds reports
only for switching and branching. In a first turn that lasts an hour, Farhelm therefore has no file for that hour.

The explanation says "after the agent's first reply, once the conversation is saved" (`RestartReadiness::FirstReply` in
`crates/farhelm-proto/src/lib.rs`), which does not match when the first reply appears long before the turn ends.

To verify, start Pi with a prompt that runs several tools, kill the agent after its first visible reply and look at
Restart.

Fix: report again as soon as the file exists, for example at the first message inside the run. Alternatively keep the
expected path from the first report and check it when the user asks for Restart. Failing both, say "after the first turn
finishes".

Suggested bucket: high. An interruption during a long first turn is an ordinary event for this product, and what fails
is the recovery the user relies on. The conversation itself survives and can be entered under Restart with. Confidence:
likely. The reported events and the words are confirmed from source. Not verified: that both agents signal the end only
after the whole run and that they save the file at the first reply.

Possible cover: R-HDRT8 says a report before Pi has saved its file carries no file, and R-C7QWK notes that the first
reply can take as long as the first turn. R-RW2D3 calls tracking for agents other than Claude Code and Codex
intentionally partial and could be read as accepting the gap. None says that losing Restart for a whole first turn is
accepted.

Found by the whole-product user-experience review of the commit above, by reading source and rules; nothing was run.
