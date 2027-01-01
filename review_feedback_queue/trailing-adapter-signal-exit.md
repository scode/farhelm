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

### Early exits during home-folder launch

Reviewed commit: e2c74cb5a8012de460df0bde3741bde9638853b7

A failure to launch in the home folder can also show up as a pipe error or a JSON parse error. The test can lose the
diagnostic even on a normal early exit.

In `crates/farhelm-supervisor/src/direct_agent/claude-v3.test.mjs:221–238` the home helper sends open after load without
checking whether the child is alive and parses the next line without checking for EOF. The v2 helper does the same.
Share the send and next guards at v3 lines 135–145, checking for both exit and signal and naming the interrupted
operation on EOF.

Trailing review claude/f5. Introduced in bf578d5cb0f279a3e3246d4529e4fd465cf1b2c1 and copied into
f0acfd7bd74f65c141370fef691a5c2c45a4d585. Confirmed by source. No early exit observed. Other priority for a test
diagnostic. No other cover identified.
