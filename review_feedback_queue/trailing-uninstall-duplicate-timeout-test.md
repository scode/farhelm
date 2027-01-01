# Confirmed Uninstall test loses the duplicate and removal evidence on a completion timeout

Reviewed commit: e9b79ca5e284d8880dfbdfe1931ed02140f3a76e

## TLDR

A timeout in the new confirmation test gives maintainers no way to tell whether the host still reported a conflict or
removal had already started.

## Details

Review report identity-2/f1 on 28be901a6d80ed70d82694ea6382bad807dcb07d

The supplied test authoring checklist (.agents/test-authoring.md:6-7) requires “When a wait times out, report whether
the fixture premise still holds.” The duplicate wait in crates/farhelm-helm/src/provisioning.rs:13063-13067 already gets
last-state diagnostics from rest_harness.rs:1265-1278. The separate completion wait at provisioning.rs:13078 uses lines
1664-1690, discarding the view at five seconds and panicking before the backend-operation check at 13092. Trace that
timeout branch. Use try_wait_finished with a failure report inside the harness lifetime showing the current duplicate
state, expected holder and ID, last run view and recorded operations. This concerns the test evidence for
CONTRACT/hosts-provisioning.md:619-623 (R-RZVT2), not a product failure.

Suggested bucket: other, test diagnostics only.

Confidence: confirmed by source, no execution.

Discovery 2: Verified the shared completion helper at provisioning.rs:1664-1690 covers this call at 13078, Add and
Update at 8238 and 8253, upload at 8407, and provisioning/tests/automatic_sign_in.rs:2170,2236. Retain per-call evidence
for the claim and hosts, upload, held connection and outstanding questions respectively. A helper change alone will not
cover provisioning.rs:6536-6550 (two hosts), 8365-8368 and 8386-8389 (upload), automatic_sign_in.rs:243-258,2162 (lease)
or the separate e2e session_lifecycle.rs:5080-5126,5189-5211 waits in cleanup-1/l9.

Possible cover: identity-1/f1, hosts-2/f1, cleanup-1/l9 share part of the fix. Preserve the separate sites above.

Proposed drop: none
