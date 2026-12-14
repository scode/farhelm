# Spec manifest: crates/SHARED/agent-credentials.md omits farhelm-helm/src/provisioning

Reviewed commit: 29131c18fa3f459e87945b3f2b86339b620eaeaf

## TLDR

No runtime bug, but the shared `agent-credentials.md` contract omits `farhelm-helm/src/provisioning` from its
participants list, so `scripts/spec-for` misses it during provisioning changes.

## Details

Bucket: `other`. From the trailing review of
`fca597bcf592c2bdb32b49cc7ac4c7c090312381..ed4d8a9e425a8ac22f1a643d9286606d8dddab8b` (run
`201be36a-7d6a-4d2b-a40b-2796a9d28d62`, Antigravity CLI `agy -p`, `gemini-4-neon` at high effort under
`persistent-review`). Source and contract analysis only.

### crates/SHARED/agent-credentials.md omits crates/farhelm-helm/src/provisioning from participants

Reviewer record `spec-citations/f2` (finding, log line 2); location: `crates/SHARED/agent-credentials.md:2`.

Reviewed commit: 29131c18fa3f459e87945b3f2b86339b620eaeaf Suggested bucket: other (manifest/shared-contract routing gap
affecting spec-compliance review coverage rather than direct runtime vulnerability) Confidence: confirmed proposed_drop:
none possible_cover: none Caveats: `crates/farhelm-helm/src/provisioning/credential_delivery.rs` and
`credential_delivery_tests.rs` are claimed by `crates/farhelm-helm/src/credentials`, which IS listed in `participants`;
however, the actual stdin uploader and file-removal backend (`provisioning/backend.rs`) and provisioning setup driver
(`provisioning.rs`) are owned by `crates/farhelm-helm/src/provisioning`, which is not listed. TLDR: Changes to the
helm's provisioning file-upload and removal backend do not route to the agent-credentials shared contract during
spec-compliance reviews, even though that backend implements the mode-0600 atomic stdin upload and unlink required for
credential files on environment hosts. Details: Commit 29131c18fa3f459e87945b3f2b86339b620eaeaf (#5366) updated
`crates/SHARED/agent-credentials.md` line 2 (`participants`) to close credential-delivery routing gaps, but did not
include `"crates/farhelm-helm/src/provisioning"`. The shared contract itself explicitly relies on provisioning commands
on environment hosts (`R-Q5FB2`: "On environment hosts the private stdin uploader ... atomically replaces one mode-0600
`agent-credentials` file"; `R-5XH5Y`; `R-EAJ19`: "through stdin on environment hosts"), and
`crates/farhelm-helm/src/provisioning/backend.rs` (owned by `crates/farhelm-helm/src/provisioning`) implements
`install_bytes_checked` (lines 545, 1381, 1537, 2256: `umask 077; cat > {path}`, `chmod -- {mode:o} ... && mv -f`) and
`remove_owned_file` (lines 412, 1204, 2570). Running
`python3 -B scripts/spec-for crates/farhelm-helm/src/provisioning/backend.rs` does not route
`crates/SHARED/agent-credentials.md`. How to verify: run
`python3 -B scripts/spec-for crates/farhelm-helm/src/provisioning/backend.rs | rg agent-credentials` and observe zero
matches. Fix: add `"crates/farhelm-helm/src/provisioning"` to `participants` in `crates/SHARED/agent-credentials.md` and
run `python3 -B scripts/spec-for check`.

### Provenance

Trailing code review of `fca597bcf592c2bdb32b49cc7ac4c7c090312381..ed4d8a9e425a8ac22f1a643d9286606d8dddab8b` (run
`201be36a-7d6a-4d2b-a40b-2796a9d28d62`), Antigravity CLI `agy -p` (`gemini-4-neon` at high effort) under
`persistent-review`.

- `spec-citations/f2` (finding), group `spec-citations`, findings log line 2
