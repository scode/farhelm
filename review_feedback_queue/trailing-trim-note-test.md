# The revised trim-note test accepts the old instruction it was meant to remove

Reviewed commit: e9b79ca5e284d8880dfbdfe1931ed02140f3a76e

## TLDR

The old request to carry obsolete instructions forward could return without breaking the updated test.

## Details

Review report tooling-1/f9 on 713b6e8f4af890352aed7401630f508b433a3873

xtask/src/records/clone.rs:854-856 requires the note to omit the request to rewrite old facts.
xtask/tests/records.rs:1365-1370 checks the pointer to the rules, but the parent version at
713b6e8f^:xtask/src/records/clone.rs:879-885 already includes that exact pointer alongside the removed instruction. The
rest of the test checks size, retained history and recovery copies. Compare the two note strings with those assertions.
Check the actual note separately for absence of the former carry-forward request or assert its complete expected wording
with the known path and commit. Current wording at clone.rs:879-883 satisfies the contract.

Suggested bucket: other, regression coverage for maintainer tooling.

Confidence: confirmed from source comparison. No execution.

Possible cover: none

Proposed drop: none
