# The self-SSH preflight can hang indefinitely before the recorder starts

Reviewed commit: 74bf91c495fea481527a10317c9e58c1caf79668

## TLDR

A worker whose SSH login stalls after connecting can leave the logout test waiting forever without a recorded verdict.

## Details

Line references are against 9fd2195358b3c2256cf3d5051a9393393a733b61.

Review host-proof/f1 at `scripts/claude-host-proof/run.py:83`.

scripts/claude-host-proof/run.py:78-86 waits synchronously for remote true. ConnectTimeout bounds connection setup, not
completion of the remote command. A login shell waiting in startup after connection can therefore keep the caller
blocked before record at line 91. Neither the 600-second recorder deadline at line 44 nor the Rust SSH phase timeouts
apply to this subprocess. Verify by tracing the probe through the Python call before recorder creation. Add a subprocess
timeout and map TimeoutExpired to the existing unavailable-worker outcome.

Reviewer priority — other, opt-in tooling only. Confidence: confirmed by source.
