# An early Codex item releases a second steer before the first RPC answers

Reviewed commit: e2c74cb5a8012de460df0bde3741bde9638853b7

## TLDR

The supervisor can send another message before Codex replies to the previous request. The first message has already
reached the conversation.

## Details

crates/farhelm-supervisor/src/direct_agent/codex/input.rs:865 removes the first pending RPC on a matching live item
(codex.rs:976-978). The driver takes the submission at input.rs:760, then releases another eligible steer at 834-836 and
503-530. The actual reply is ignored at codex.rs:1290-1296. The requirement in direct_agent/CONTRACT.md:3572 is “Send
one prompt request at a time.” CONTRACT/harness-codex.md:282 says to wait for the preceding submission’s answer. The
item-first case at codex/tests.rs:1322-1334 holds a Queue, so it cannot detect a second steer dispatch. Trace the same
branch with a held steer. Echo the first message immediately but keep the second queued. Retain a dispatch barrier
through the RPC reply or explicitly define an exact item receipt as the answer for serialization.

Suggested bucket: other, contract ambiguity without demonstrated message loss or reordering. Confidence: confirmed
dispatch behavior by source, interpretation of answer as RPC reply is the premise

Possible cover: R-ACCKR allows a read before a reply without explicitly waiving serialization

Introduced in 4cf12ae12ee356bcf7c638589ddc54613fe2abc1.

Trailing review codex/l3, waiting/l6.
