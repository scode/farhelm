# The adapter’s blocked-result test emits frames the supervisor rejects before reaching hook handling

Reviewed commit: e2c74cb5a8012de460df0bde3741bde9638853b7

## TLDR

The tests can stay green if the adapter stops forwarding a field required to show a blocked prompt, leaving a protocol
failure instead.

## Details

Under crates/farhelm-supervisor/src/direct_agent, claude-v3.test.mjs:61–68 and 448–472 omit queued_turn_count from all
blocked results and assert only message projection. claude-v3.mjs:751–770 currently forwards it.
claude/turns.rs:160–162,362 requires an unsigned count before classification at 378. The runtime test in claude/mod.rs
supplies zero by hand. Thus no successful blocked frame in the JS test is consumable. Include a realistic count and
assert its projection with the input UUID and other required result fields on the positive case. This is test coverage
only, no claim that real Claude omits it.

Suggested bucket: other, fixture gap. Confidence: confirmed by source.

Possible cover: none

Introduced in f0acfd7bd74f65c141370fef691a5c2c45a4d585.

Trailing review claude/f1.
