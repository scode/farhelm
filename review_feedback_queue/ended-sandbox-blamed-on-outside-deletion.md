# A sandbox that Tensorlake ended is reported as deleted by someone

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

The user returns to a sandbox host that has become unreachable. Farhelm says that it 'was deleted outside Farhelm'.
Nobody deleted it: Tensorlake ended it and gave a reason. The user suspects a colleague or an agent, and cannot tell
whether a new sandbox would end in the same way.

## Details

`environment_status` treats an ended sandbox and a 404 alike, and both get the text of `missing`
(`crates/farhelm-helm/src/tensorlake/hosts.rs:110-120`). `termination_reason` never reaches it. During creation the same
fact is shown properly, as 'Tensorlake terminated this sandbox: <reason>' (`:553`). `hosts_tests.rs:69-72` pins the
shared text.

To verify, read `environment_status`. A fix says 'Tensorlake ended this sandbox: <reason>' for an ended one and keeps
the advice to delete the host.

Confidence: confirmed from source for the text and the dropped reason. How often Tensorlake ends a running sandbox by
itself was not established.

Suggested bucket: `other`. The remedy is right and only the cause is wrong.

Possible cover: R-K6QAM says that a missing sandbox includes a terminated one and carries the advice to delete. It does
not address the stated cause.

This came from the whole-product user-experience review. It rests on reading the source; nothing was built or run.
