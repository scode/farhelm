# A replayed withdrawal loses its open drawer when recovery removes the timestamp

Reviewed commit: 66f4bfc9cdba803844c6c5cc1ec92d30e9db4202

## TLDR

A withdrawn question the user opened to read can close by itself when the connection recovers.

## Details

Source and contract review through `a0074f6bfa0191327f5153bc9e35a56e26375e58`. Check the location there as well as at
the cited change. The line numbers can differ.

Reviewer record `questions-4/l19` at `crates/gui/farhelm-gui/src/direct_agent/transcript.rs:1490`.

With a saved pending question, the agent's cancellation publishes a withdrawal
(crates/farhelm-supervisor/src/direct_agent/acp.rs:4462-4473, runtime.rs:3877-3890,4775-4787). If the user opens the row
and recovery replays that output from before its checkpoint, runtime.rs:1109-1114 supplies no observation time, carried
through acp/elicitation.rs:1012-1025. No journal gap or changed request is needed.
crates/gui/farhelm-gui/src/direct_agent/transcript.rs:1488-1494 keys by ID and time. :880-890,919-929 carries over the
old key, but :1995-1997 defaults the new undated key to closed. INTERNALS.md:283-285 R-W4Y0S promises snapshot
retention. Check the same withdrawal live dated and then replayed undated. Rematch unique unchanged resolutions when
only observation time disappears, keeping ambiguous IDs separate.

Suggested bucket: other, rare reading interruption.

Confidence: confirmed from source for recovery before the checkpoint.

Possible cover: proto direct_agent/CONTRACT.md:114 permits unknown time. R-W4Y0S requires the timestamp in fold keys but
provides no reset exception for this case.

Proposed drop: none
