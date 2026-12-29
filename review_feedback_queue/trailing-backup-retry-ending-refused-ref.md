# A backup retry ending in a refused ref update loses the earlier fetch attempts and even their count

Reviewed commit: 9b0a07a504707ce05dbde48df6494da40ee01b80

## TLDR

When a backup recovers from a server error but cannot update a local branch, the failure report hides the earlier
service failure.

## Details

Review agent-5/l9 at 9b0a07a504707ce05dbde48df6494da40ee01b80

Confirmed the lead by tracing xtask/src/records/git.rs:362-373 and retry.rs:69-80. A transient HTTP 500 followed by a
successful transfer with a rejected branch update leaves two attempts. In backup.rs:124-153 both the history rewrite and
local ref failure branches bypass the history formatter, losing even the retries.note() count printed by the prior
revision. Keep the specific final cause and append remote::history for preceding attempts, excluding the final local
refusal. xtask/tests/records.rs:2660 covers the local refusal alone. Check that the report still names the local failure
after a prior fetch error and includes the earlier request ID.

Suggested bucket: other, backup diagnostics only. Confidence: confirmed by source.

Possible coverage: related to l4 but a separate backup path within one fetch, with no push.
