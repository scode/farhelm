# Farhelm's own setup errors are shown as quoted "host stderr", and an attach timeout hides its cause

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

When an install or update finishes but Farhelm cannot connect in time, the failed step reads: waiting for the
provisioned supervisor: host stderr "timed out". The host said no such thing, and the actual reason the connection
failed is not mentioned. Farhelm's advice about a changed or duplicate host identity, and errors on the user's own
computer, are also shown as if the host had printed them.

## Details

Bucket: `other`. Misleading diagnostics only; no wrong action follows.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer record `helm-provisioning-3/f2`. Source and contract analysis only, unless the text says
otherwise.

Location: `crates/farhelm-helm/src/provisioning/service.rs:4129`

`BackendFailure::new`'s second argument is host stderr, and `rendered()` prints it as ': host stderr {escaped}'
(`crates/farhelm-helm/src/provisioning/backend.rs:382`, 431-447). Helm prose is passed there in `attach_failed` ('timed
out', 'the registered host actor disappeared'; `service.rs:4129-4130`, 4137, 4170), `attach_error` (4110-4112), and
`require_update_trusted`'s `IdentityMismatch` and Duplicate arms (3725-3737), whose detail already contains Debug-quoted
identities and is escaped a second time. Local operating-system errors on the helm's machine go there too in
`remote_put`: 'reading staged payload size', 'opening the staged payload', 'spawning the payload transfer', 'streaming
... to the host' (`backend.rs:1797-1860`). `cleanup_temporary_failure` puts an already rendered failure, with its own
'host stderr', inside the outer one (`backend.rs:1757-1772`). The same file documents the rule being broken: 'the second
half of `BackendFailure` is reserved for host stderr' (`service.rs:3436-3437`) and 'Keep the helm's refusal out of the
host-stderr slot, which would misattribute and quote it' (3501-3502). The attach loop holds the host status each turn,
including `connection_failure`, but reports only 'timed out'. The two planning refusals also become HTTP 502 rather than
409 (`crates/farhelm-helm/src/provisioning/http.rs:361-363`).

Routes: the timeout is reached by any setup or Update whose supervisor does not answer within 30 seconds. The identity
refusals are reached from the host's own menu: `offers()` withholds Update for an entry owned elsewhere, a changing or
stopped environment, a newer or deleted host, but not for an identity mismatch or a duplicate
(`crates/gui/farhelm-gui/src/hosts/offers.rs:572-622`).

Verify: read `rendered()` against these calls.

Fix: put the text in the context argument with an empty stderr, and append the last connection failure to the timeout.

Confidence: confirmed by source.
