# A repeated lingering warning appears twice when a later Update fails to connect

Reviewed commit: bbf7aa772daef14a0b0147c505b7eefcf0246ab4

## TLDR

If an Update encounters the same logout problem as an earlier successful setup and then fails to connect, Hosts shows
the same advice and administrator command twice.

## Details

Review hosts-7/l10 at bbf7aa772daef14a0b0147c505b7eefcf0246ab4

Static trace. crates/farhelm-helm/src/provisioning/plan.rs:919–932 puts lingering before attach. backend.rs:4788 builds
the warning. service.rs:4558–4573 retains it on the step, with fail_action at 4675–4684 retaining earlier steps and
leaving the old stored list unchanged. crates/gui/farhelm-gui/src/hosts.rs:529–533 opens the failed run and 1139–1160
renders both the persisted warning and the steps. hosts/progress.rs:606–610 suppresses duplicates only for completed
runs. Compare CONTRACT/hosts-provisioning.md:555–557 (R-ADE27). The single-copy assertion in hosts/tests.rs:1591–1636
exercises only completed progress. Check the same assertion with failed progress after identical degraded advice,
preserving the later failure and any differing advice. Deduplicate identical degraded messages against the visible
warning block regardless of run status. Keep step status and do not hide advice with no visible saved copy.

Suggested bucket: other, duplicate instructions on an uncommon failure path. Confidence: confirmed by source.

Possible coverage: R-ADE27 requires one copy, R-R0M7T still requires the degraded status.
