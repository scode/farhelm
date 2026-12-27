# A bounded pause wait can hang indefinitely and hold up other agents on the host

Reviewed commit: 76b190f41559a798f6f27997409949687dcd7157

## TLDR

A bounded pause wait can hang indefinitely and hold up other agents on the host.

## Details

Source and contract review through `a0074f6bfa0191327f5153bc9e35a56e26375e58`. Check the location there as well as at
the cited change. The line numbers can differ.

Reviewer record `tools-1/l5` at `xtask/src/records/mod.rs:359`.

The CLI promises --max-wait at xtask/src/records/cli.rs:24–25. Trace mod.rs:359–385. It caps sleep only and starts
another read even at expiry. A read takes a blocking clone lock (clone.rs:163) and waits for a Git child with no
deadline (git.rs:319). A stalled fetch can therefore keep the lock and block settings set, including unpause. Pass a
deadline through acquisition, retries and Git execution, returning an error for unknown status on timeout. Cover a
stalled read, not only a quick paused response.

Suggested bucket: other, maintainer tooling only.

Confidence: confirmed by source inspection only.

Possible cover: none

Proposed drop: none
