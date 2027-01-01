# Interrupted-session rule still promises individual confirmation when a standing grant can waive it

Reviewed commit: e2c74cb5a8012de460df0bde3741bde9638853b7

## TLDR

The reboot rules still say the user chooses each replacement and always confirms. Another agent can replace an
interrupted session without a new question under an existing grant.

## Details

Compare R-W0R12 at lines 346-351 and R-2DFP2 at 332-336 with R-9H18Q in CONTRACT/sessions-restart.md:352-355. The guard
in crates/farhelm-helm/src/agent_requests.rs:3617-3633 admits ended sessions, including Interrupted (11177). Qualify the
summary and detail to distinguish automatic recovery, the interrupted card and separate requests under agent
permissions. Preserve the existing card behavior.

Suggested bucket: other, a conflicting product rule, not an observed automatic respawn or loss. Confidence: confirmed by
source.

Possible cover: R-9H18Q accepts the loss of unsent text. The confirmation promise still conflicts with it.

Introduced in 225ab31000b74494938d419b7c2ada867d1b1373.

Trailing review request/l7.
