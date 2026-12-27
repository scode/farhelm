# A stalled cleanup sweep now prevents even attempting removal of the active credential on a recipe host

Reviewed commit: 5ece02f30c63e222fd0371531ec18a09aca98e96

## TLDR

After selecting None, a sandbox or container can keep supplying the previous login to new sessions if checking leftover
files takes too long. Farhelm warns and retries on reconnection.

## Details

Source and contract review through `a0074f6bfa0191327f5153bc9e35a56e26375e58`. Check the location there as well as at
the cited change. The line numbers can differ.

Reviewer record `credentials-1/l16` at `crates/farhelm-helm/src/provisioning/credential_delivery.rs:2018`.

In crates/farhelm-helm/src/provisioning/credential_delivery.rs:1293–1318 the entire connection pass is timed, including
waiting for the lock (budget at 863, backend.rs:22). Lines 2018–2024 now await a separate sweep before issuing the
active file removal, formerly the first operation. backend.rs:2926–2929,1335 gives that sweep a full 30 s starting later
than the pass. When it stalls past the remaining deadline, the outer timeout drops the future before
backend.rs:1504–1510 can run, even if removing the active file would be quick. Unlike a returned sweep error in
credential_delivery_tests.rs:1831–1842, that failure leaves the active file. This requires no late execution by a remote
command. Attempt the active unlink first, still requiring both results for success, or combine them in one command with
the unlink first.

Suggested bucket: highest, continued use of a withdrawn credential by new sessions, limited by the visible failure and
retry. No permanent loss established.

Confidence: confirmed by source for a sweep pending at the pass deadline. Frequency unknown.

Possible cover: R-42X20 specifies best effort and retry. The issue is the new ordering regression relative to the former
single unlink and the stated intent at 2015, not false reporting of success.

Proposed drop: none
