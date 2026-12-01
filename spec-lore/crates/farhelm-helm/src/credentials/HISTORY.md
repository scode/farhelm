# History: crates/farhelm-helm/src/credentials

Read before changing or removing a cited rule; nothing here is a current rule.

## Protocol and schema changes

- undated (R-XSVRY, R-ZVWEX): protocol 85 moved Claude recipe credentials from settings-file keys to injection from the
  supervisor's private state file on every spawn, terminal tabs and Restart included; since the hello refuses older
  supervisors, a helm may retire the old settings keys during delivery; source: I0820.3
- undated (R-7H2CQ, R-2SZX8): schema 75 added the strict `credentials` table; source: I0573.1
- undated (R-FZTH7): schema 77 added the nullable `hosts.tensorlake_credential_delivery` column; source: I0576.1
