# The Clear proof overlooks the literal fourth user prompt in post-Clear model history

Reviewed commit: e2c74cb5a8012de460df0bde3741bde9638853b7

## TLDR

The test can pass if the new conversation still sends the old literal /clear message to the model without its reply.

## Details

crates/farhelm-supervisor/src/direct_agent/runtime/tests.rs:15454-15459 uses proof-four only as an ID and sends /clear
as ordinary text. scripts/claude-host-proof/messages.ts:217 checks that exact latest user block before Clear. Its new
oldHistory predicate at :178 catches the other user prompts and the fourth reply, but misses that user block when it
appears earlier in the list. The summary, continuation and cold restart checks at :183,191,199 and first post-Clear
request at :209 all inherit that omission. README.md:23-24 requires no pre-Clear history. Apply the existing whole user
text block matcher across prior user messages for /clear too, excluding system and command markup. Source analysis of
the test only, no evidence of actual history retention.

Suggested bucket: other, test gap. Confidence: confirmed.

Possible cover: none

Introduced in 554f636f44b8e01f65f745d1cb69110903e833b0.

Trailing review waiting/l10.
