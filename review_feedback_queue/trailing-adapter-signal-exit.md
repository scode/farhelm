# Adapter test fixture treats a child killed by signal as alive before writing

Reviewed commit: e9b79ca5e284d8880dfbdfe1931ed02140f3a76e

## TLDR

If the adapter dies by signal, tests can report a pipe error or timeout instead of identifying the dead peer.

## Details

Review report adapter-1/f2 on 7191f1fa465ff2eb5de95cab42bba9443b5492ae

crates/farhelm-supervisor/src/direct_agent/claude-v1.test.mjs:336-337 and 1004-1005 check exitCode alone. It stays null
for signal termination. Compare teardown at 294, which correctly checks signalCode too. Use a shared assertion checking
both and reporting retained diagnostics, including before stdin.end at 581,962,988. Keep the expected early-close
handling for the oversized command.

Suggested bucket: other, test diagnostics only. Confidence: confirmed by source and child-process exit semantics.

Possible cover: none

Proposed drop: none.

### readiness-2/f1

Tests may report a timeout or pipe failure instead of reporting that the adapter died.

Review report readiness-2/f1 on 7191f1fa465ff2eb5de95cab42bba9443b5492ae (shared helper used by
49723d641ad5845e13820bea7e7291f3da8ce67f)

crates/farhelm-supervisor/src/direct_agent/claude-v1.test.mjs:336-337,384 checks only exitCode before writing. Signal
termination leaves that null. Compare the two checks at :294 and apply both to send with peer diagnostics.

Suggested bucket: other, tests only. Confidence: confirmed by source.

Possible cover: adapter-1/f2

Proposed drop: duplicate of adapter-1/f2, “Adapter test fixture treats a child killed by signal as alive before
writing”. Same helper and fix, retain that record.
