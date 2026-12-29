# Damaged-record recovery wrongly rules out an outer host reboot for container sessions

Reviewed commit: 03786dece6f715fffaaa2c71efa7b7b0e25bff62

## TLDR

The refusal can leave someone thinking they must delete the whole container when an outer machine reboot could clear the
damaged record.

## Details

Review launch-9/l6 at 03786dece6f715fffaaa2c71efa7b7b0e25bff62

Static source review. crates/farhelm-supervisor/src/service/session_hosts.rs:502-515 says “Rebooting the host clears
this record, except for sessions in containers.” service/sweep/CONTRACT.md:281 R-M9NRD specifies the container shares
the outer machine's boot ID. Only restarting the container itself fails to change it.
service/core.rs:1342-1343,7707-7717 reads the Linux boot ID and derives its tag. service/launch_artifacts.rs:911-930
clears regular records tagged for another boot without any container exclusion. Compare
service/core/host_restart.rs:635-644 which requests this recovery text. Explain that restarting the container alone does
not help and distinguish rebooting its outer machine. The existing service/core/tests/host_terminals.rs:2628 explicitly
requires the erroneous exception. Update it to check both distinctions.

Suggested bucket: other, misleading recovery advice. The explicit environment deletion warning still describes the file
loss. Confidence: confirmed discrepancy against the specified shared boot ID. No container behavior observed.

Possible coverage: none.
