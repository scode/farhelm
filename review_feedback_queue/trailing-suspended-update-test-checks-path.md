# Suspended Update test checks for path changes with an Update plan that keeps both stored paths

Reviewed commit: 36f3a187d1a53ac2f8069f7f596682d825113654

## TLDR

The test can miss Update writing its planned installation paths before it refuses a suspended sandbox.

## Details

Review misc-1/l11 at 36f3a187d1a53ac2f8069f7f596682d825113654

crates/farhelm-helm/src/provisioning.rs:6943–6952 promises this for both setup and Update. sandbox_harness at :6488–6502
stores both absolute paths. The fake at :531–564,780–792 returns Absent for both probes.
provisioning/service.rs:2210–2214,2305–2328 keeps the original row for an absent supervisor and
provisioning/plan.rs:1217–1242 copies its paths into the Update plan. provisioning.rs:6976–6985 checks only that setup
differs. The final path assertions at :7016–7021 therefore cannot detect premature application of the Update plan alone.
The no-probe check is still meaningful. Give Update a matching supervisor identity with newly resolved paths and assert
update.plan differs from the stored row before suspension. Check both values after the refusal.

Suggested bucket: other, test coverage only. Confidence: confirmed by source, no execution.

Possible coverage: provisioning/CONTRACT.md:687–698 cites the test. No acceptance found.

Follow-up confirmation: store.rs:1540–1544 includes Tensorlake in has_remote_install. The row overrides both fixture
defaults (provisioning.rs:1153–1161, provisioning/plan.rs:788–802,1224–1242). The current run checks lifecycle before
probing and registers afterwards (provisioning/service.rs:3876–3891,3995–4012). The probe count would catch moving that
entire sequence ahead of the check. It cannot catch an early write of the already planned paths alone. This limits the
claim to the path assertion in the modified test, not a shipped Update failure.
