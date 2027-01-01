# Startup failure test no longer exercises result sequence checks

Reviewed commit: e9b79ca5e284d8880dfbdfe1931ed02140f3a76e

## TLDR

A regression replacing the actionable startup error with a lost-output warning would pass the test named for this
distinction.

## Details

Review report adapter-1/l6 on 181c18e1fa24a35425e53e3208daa1de0a754f12

In crates/farhelm-supervisor/src/direct_agent/claude/, the test from 9d189cc6041b9d610a24df721b540fe9cb79dabf still
calls Turns::observe directly. Sequence validation moved to mod.rs:467-481 before :519-521. Dropping the exception for
absent counters in input.rs:148-153 leaves the test green since it starts downstream at turns.rs:349. No other
startup_failure_reason fixture found in the Claude or runtime tests. Feed the event through Query and require the
configuration diagnosis and absence of private details.

Suggested bucket: other, test coverage. Confidence: confirmed by source history.

Possible cover: launch group change to adapter test path

Proposed drop: none.
