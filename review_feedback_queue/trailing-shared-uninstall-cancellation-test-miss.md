# Shared Uninstall cancellation test can miss a repeat automatic sign-in admitted by the next scan

Reviewed commit: 2fd65826ddd80b700fc2ae58c1afdd3b4ff301cf

## TLDR

The new test can pass even when the next automatic update has already started another sign-in after the user cancelled.

## Details

Review hosts-17/l6 at 2fd65826ddd80b700fc2ae58c1afdd3b4ff301cf

Static test review. In crates/farhelm-helm/src/provisioning/tests/automatic_sign_in.rs:1186-1205 the outcome and missing
run correctly check quiet cancellation, but scan_after_wake (:387-392) waits only for scan completion.
automatic.rs:69-80,274-285,345 records an admitted check before reporting scan completion. setup_sign_in.rs:483-506
registers the attempt synchronously but spawns its work separately. Only the later Python child writes the receipt
(tests/automatic_sign_in.rs:158-160). A retry can therefore be pending with launches still 1, and a pending question
creates no progress run. The changed Update test at :1099-1104 inherits a single-scan wait from
8026bea2ba3bd3d7280cd37dc504660b23fe0487 that can also observe an earlier scan. Verify by tracing the spawn before the
counter update. Assert the settled incarnation is Attempted instead of PendingSignIn via the explicit scan map pattern
at :1832-1873, or inspect an admission counter after two scans.

Suggested bucket: other, test coverage only. Confidence: confirmed by source. No observed production retry.

Possible coverage: R-6F85B and R-ZEAR5 require no retry. Related opt-out tests inspect the map under a different policy
transition.
