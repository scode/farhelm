# The dictation test echoes a different prompt instead of the accepted steer it claims was picked up

Reviewed commit: e2c74cb5a8012de460df0bde3741bde9638853b7

## TLDR

The test can pass even if adding the waiting message to the chat stops a recording from sending automatically.

## Details

The added case at crates/gui/farhelm-gui/src/direct_agent/tests/accepted.rs:217-245 removes guide and supplies
user_prompt("guide"). list at :16-24 and tests.rs:815-837 give guide ID 1. tests.rs:756-768,685-692 instead give the
echo a theirs- hash. answering at tests.rs:640-680 only substitutes IDs of local in-flight sends, absent here. This
violates the stable ID premise in crates/farhelm-supervisor/src/direct_agent/CONTRACT.md:3776-3786. view.rs:4714-4735
currently ignores identity for an open turn, so the fixture exercises that branch, but would miss a hold specific to the
real matching ID. Use echo("guide", Some("1".into())) after removal and retain the assertion of a send to turn 1. This
corrects the test only.

Suggested bucket: other, test coverage only. Confidence: confirmed by source.

Possible cover: R-P8XKC, R-QEZRK, R-6A50T

Introduced in 4cf12ae12ee356bcf7c638589ddc54613fe2abc1.

Trailing review outbox/l4.
