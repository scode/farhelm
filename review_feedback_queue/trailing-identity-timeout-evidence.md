# Identity tests time out without reporting the state of the hosts they depend on

Reviewed commit: e9b79ca5e284d8880dfbdfe1931ed02140f3a76e

## TLDR

A timeout leaves maintainers unable to distinguish a lost fixture premise from stalled provisioning.

## Details

Review report identity-1/f1 on 6375f55ee296edae4d76d567fd0341072da31d5c

In crates/farhelm-helm/src/provisioning.rs:8200-8254 both new long-ID waits call wait_finished at 1664-1690, which
discards the last view and only reports “provisioning run did not finish”. The expanded frozen Update case at 6536-6550
also keeps a private polling loop that prints neither host state on timeout. Use try_wait_finished and a shared two-host
wait with failure diagnostics while the harness is alive. Report the expected claim and actual holder, both relevant
host states and the last run view where applicable. Verify by following each timeout return to its panic.

Suggested bucket: other. Test diagnostics only, including a pre-existing polling loop in a changed test.

Confidence: confirmed by source.

Possible cover: supplied test authoring checklist

Proposed drop: none
